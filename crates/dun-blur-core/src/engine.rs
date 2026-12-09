use std::collections::HashMap;

use jiff::Timestamp;

use crate::error::{CoreError, Result};
use crate::model::{
    BlockState, Bucket, DayMode, DeskSnapshot, DomainLens, EnergyLevel, HardAnchor, Item,
    ItemStatus, NewItemInput, NodeKind, RawDump, TimelineBlock, TimelineKind, TriageState,
};
use crate::ports::{Clock, LlmEngine, LlmMessage, LlmRequest, LlmRole, NoopLlmEngine, Storage, SystemClock};

#[cfg(feature = "turso-storage")]
use crate::adapters::TursoStorage;

/// Pure-Rust, platform-agnostic Personal Assistant engine (Hexagonal Core).
///
/// All persistence, LLM inference, and timekeeping are injected via traits (`Storage`,
/// `LlmEngine`, `Clock`), keeping core logic testable without SQLite, browsers, or emulators.
pub struct Engine<S: Storage, L: LlmEngine = NoopLlmEngine, C: Clock = SystemClock> {
    storage: S,
    llm: L,
    clock: C,
}

#[cfg(feature = "turso-storage")]
pub type TursoEngine = Engine<TursoStorage, NoopLlmEngine, SystemClock>;

#[cfg(feature = "turso-storage")]
impl Engine<TursoStorage, NoopLlmEngine, SystemClock> {
    /// Open or create a local Turso `human.db` database at `path` (or `":memory:"`).
    pub async fn open(path: &str) -> Result<Self> {
        let storage = TursoStorage::open(path).await?;
        Ok(Self::new(storage, NoopLlmEngine, SystemClock))
    }
}

impl<S: Storage> Engine<S, NoopLlmEngine, SystemClock> {
    /// Create an engine backed by any `Storage` adapter with zero-AI fallback and system clock.
    pub fn with_storage(storage: S) -> Self {
        Self::new(storage, NoopLlmEngine, SystemClock)
    }
}

impl<S: Storage, L: LlmEngine, C: Clock> Engine<S, L, C> {
    pub fn new(storage: S, llm: L, clock: C) -> Self {
        Self {
            storage,
            llm,
            clock,
        }
    }

    pub fn storage(&self) -> &S {
        &self.storage
    }

    pub fn llm(&self) -> &L {
        &self.llm
    }

    fn now_iso(&self) -> String {
        self.clock.now().to_string()
    }

    /// Frictionless `<50ms` capture appending raw text directly into `raw_dumps`.
    pub async fn capture_raw(&self, content: &str) -> Result<i64> {
        let trimmed = content.trim();
        if trimmed.is_empty() {
            return Err(CoreError::InvalidInput(
                "capture text cannot be empty".into(),
            ));
        }
        let now = self.now_iso();
        self.storage.insert_raw_dump(trimmed, &now).await
    }

    /// Add a structured item into `items`.
    pub async fn add_item(&self, input: NewItemInput) -> Result<i64> {
        let trimmed = input.title.trim();
        if trimmed.is_empty() {
            return Err(CoreError::InvalidInput("item title cannot be empty".into()));
        }
        let now = self.now_iso();
        let status = if input
            .waiting_on
            .as_deref()
            .is_some_and(|w| !w.trim().is_empty())
        {
            ItemStatus::WaitingOn
        } else {
            ItemStatus::Active
        };
        self.storage.insert_item(&input, status, &now).await
    }

    /// Save a single-sentence breadcrumb when exiting Focus Mode.
    pub async fn save_breadcrumb(&self, item_id: i64, sentence: &str) -> Result<()> {
        let now = self.now_iso();
        let trimmed = sentence.trim();
        let updated = self
            .storage
            .update_item_breadcrumb(item_id, trimmed, &now)
            .await?;
        if !updated {
            return Err(CoreError::NotFound(format!("item {item_id}")));
        }
        Ok(())
    }

    /// Mark an item as completed (`DONE`).
    pub async fn complete_item(&self, item_id: i64) -> Result<()> {
        self.set_item_status(item_id, ItemStatus::Done).await
    }

    /// Update an item's status (`ACTIVE`, `PARKED`, `WAITING_ON`, `DONE`) and refresh `last_touched_at`.
    pub async fn set_item_status(&self, item_id: i64, status: ItemStatus) -> Result<()> {
        let now = self.now_iso();
        let updated = self
            .storage
            .update_item_status(item_id, status, &now)
            .await?;
        if !updated {
            return Err(CoreError::NotFound(format!("item {item_id}")));
        }
        Ok(())
    }

    /// Update Day Mode for `date` (`YYYY-MM-DD`) and regenerate `DRAFT` fluid blocks.
    pub async fn set_day_mode(&self, date: &str, mode: DayMode) -> Result<()> {
        let (_, energy, completed) = self.storage.load_daily_state(date).await?;
        let now = self.now_iso();
        self.storage
            .save_daily_state(date, mode, energy, completed, &now)
            .await?;
        self.regenerate_draft_blocks(date, mode, energy).await?;
        Ok(())
    }

    /// Update Mental Energy for `date` (`YYYY-MM-DD`) and regenerate `DRAFT` fluid blocks.
    pub async fn set_energy(&self, date: &str, energy: EnergyLevel) -> Result<()> {
        let (mode, _, completed) = self.storage.load_daily_state(date).await?;
        let now = self.now_iso();
        self.storage
            .save_daily_state(date, mode, energy, completed, &now)
            .await?;
        self.regenerate_draft_blocks(date, mode, energy).await?;
        Ok(())
    }

    /// Commit the 30-second Morning Briefing ("Start Day").
    pub async fn complete_briefing(&self, date: &str) -> Result<()> {
        let (mode, energy, _) = self.storage.load_daily_state(date).await?;
        let now = self.now_iso();
        self.storage
            .save_daily_state(date, mode, energy, true, &now)
            .await?;
        Ok(())
    }

    /// Propose & Veto: accept a `DRAFT` fluid block (`DRAFT` -> `ACCEPTED`).
    pub async fn accept_fluid_block(&self, block_id: i64) -> Result<()> {
        let updated = self
            .storage
            .update_fluid_block_state(block_id, BlockState::Accepted)
            .await?;
        if !updated {
            return Err(CoreError::NotFound(format!("fluid_block {block_id}")));
        }
        Ok(())
    }

    /// Propose & Veto: veto a `DRAFT` fluid block (`DRAFT` -> `VETOED`) and backfill if possible.
    pub async fn veto_fluid_block(&self, date: &str, block_id: i64) -> Result<()> {
        let updated = self
            .storage
            .update_fluid_block_state(block_id, BlockState::Vetoed)
            .await?;
        if !updated {
            return Err(CoreError::NotFound(format!("fluid_block {block_id}")));
        }
        let (mode, energy, _) = self.storage.load_daily_state(date).await?;
        self.regenerate_draft_blocks(date, mode, energy).await?;
        Ok(())
    }

    /// Triage a raw dump: either promote to an active item (`ACTION`) or mark `FYI` / `DECISION`.
    pub async fn triage_raw_dump(
        &self,
        dump_id: i64,
        new_state: TriageState,
        promote_bucket: Option<Bucket>,
        promote_lens: Option<DomainLens>,
    ) -> Result<Option<i64>> {
        let Some(dump) = self.storage.get_raw_dump(dump_id).await? else {
            return Err(CoreError::NotFound(format!("raw_dump {dump_id}")));
        };

        let linked_item = if new_state == TriageState::Action {
            let item_id = self
                .add_item(NewItemInput {
                    title: dump.content,
                    bucket: promote_bucket.unwrap_or(Bucket::Work),
                    domain_lens: promote_lens.unwrap_or(DomainLens::Manager),
                    node_kind: NodeKind::Task,
                    energy_req: EnergyLevel::Steady,
                    importance: 2,
                    pinned: false,
                    waiting_on: None,
                    riskiest_bet: None,
                    breadcrumb: None,
                    workspace_ref: None,
                    due_at: None,
                    est_minutes: 45,
                })
                .await?;
            Some(item_id)
        } else {
            None
        };

        self.storage
            .update_raw_dump_triage(dump_id, new_state, linked_item)
            .await?;

        Ok(linked_item)
    }

    /// Optional borderline triage helper using the injected `LlmEngine` port.
    ///
    /// Returns `Ok(None)` when no LLM is available (`NoopLlmEngine`), preserving full
    /// zero-AI offline operation.
    pub async fn suggest_triage_category(
        &self,
        dump_id: i64,
        candidate_categories: &[String],
    ) -> Result<Option<String>> {
        if !self.llm.is_available() || candidate_categories.is_empty() {
            return Ok(None);
        }
        let Some(dump) = self.storage.get_raw_dump(dump_id).await? else {
            return Err(CoreError::NotFound(format!("raw_dump {dump_id}")));
        };

        let prompt = format!(
            "Classify the following note into exactly one of these categories: [{}].\n\
             Reply with only the category name.\n\nNote: {}",
            candidate_categories.join(", "),
            dump.content
        );
        let resp = self
            .llm
            .complete(LlmRequest {
                messages: vec![
                    LlmMessage {
                        role: LlmRole::System,
                        content: "You are a concise personal knowledge classifier.".into(),
                    },
                    LlmMessage {
                        role: LlmRole::User,
                        content: prompt,
                    },
                ],
                max_tokens: 32,
                temperature: 0.0,
            })
            .await?;

        let trimmed = resp.text.trim().to_string();
        if trimmed.is_empty() {
            Ok(None)
        } else {
            Ok(Some(trimmed))
        }
    }

    /// Insert a hard calendar anchor (e.g. from Outlook `.ics` or Google Calendar).
    pub async fn upsert_hard_anchor(
        &self,
        id: &str,
        account_id: &str,
        bucket: Bucket,
        title: &str,
        start_at: &str,
        end_at: &str,
    ) -> Result<()> {
        let now = self.now_iso();
        let anchor = HardAnchor {
            id: id.to_string(),
            account_id: account_id.to_string(),
            bucket,
            title: title.to_string(),
            start_at: start_at.to_string(),
            end_at: end_at.to_string(),
        };
        self.storage.upsert_hard_anchor(&anchor, &now).await
    }

    /// Load a realistic sample day (only if the DB has no items yet) so a fresh install can be explored immediately.
    pub async fn seed_sample_day(&self, date: &str) -> Result<bool> {
        if self.storage.count_items().await? > 0 {
            return Ok(false);
        }

        self.upsert_hard_anchor(
            &format!("sample-{date}-standup"),
            "outlook:work",
            Bucket::Work,
            "Team Standup",
            &format!("{date}T10:00:00"),
            &format!("{date}T10:30:00"),
        )
        .await?;
        self.upsert_hard_anchor(
            &format!("sample-{date}-review"),
            "outlook:work",
            Bucket::Work,
            "Architecture Sync",
            &format!("{date}T14:00:00"),
            &format!("{date}T15:00:00"),
        )
        .await?;

        let samples = vec![
            NewItemInput {
                title: "Prototype Turso vector_top_k routing benchmark".into(),
                bucket: Bucket::Work,
                domain_lens: DomainLens::Maker,
                node_kind: NodeKind::Task,
                energy_req: EnergyLevel::Deep,
                importance: 3,
                pinned: true,
                waiting_on: None,
                riskiest_bet: None,
                breadcrumb: Some(
                    "Finished embedding fixture setup; next step is measuring p95 query latency under 20ms.".into(),
                ),
                workspace_ref: Some("declutter-me@develop".into()),
                due_at: None,
                est_minutes: 120,
            },
            NewItemInput {
                title: "Confirm Q3 hardware budget sign-off with Priya".into(),
                bucket: Bucket::Work,
                domain_lens: DomainLens::Manager,
                node_kind: NodeKind::Task,
                energy_req: EnergyLevel::Steady,
                importance: 2,
                pinned: false,
                waiting_on: None,
                riskiest_bet: None,
                breadcrumb: Some(
                    "Sent revised cost table yesterday; need 15m to verify final SKU lead times.".into(),
                ),
                workspace_ref: None,
                due_at: Some(format!("{date}T17:00:00")),
                est_minutes: 30,
            },
            NewItemInput {
                title: "Test local-only Android capture widget with 3 friends".into(),
                bucket: Bucket::Passion,
                domain_lens: DomainLens::Bet,
                node_kind: NodeKind::Task,
                energy_req: EnergyLevel::Steady,
                importance: 3,
                pinned: false,
                waiting_on: None,
                riskiest_bet: Some(
                    "People will actually use a zero-metadata 1-tap sink instead of WhatsApp self-chat.".into(),
                ),
                breadcrumb: Some(
                    "APK sideloads cleanly; need to observe if 3-item desk feels calm or restrictive.".into(),
                ),
                workspace_ref: None,
                due_at: None,
                est_minutes: 60,
            },
            NewItemInput {
                title: "Waiting on vendor security questionnaire".into(),
                bucket: Bucket::Work,
                domain_lens: DomainLens::Manager,
                node_kind: NodeKind::Task,
                energy_req: EnergyLevel::Low,
                importance: 2,
                pinned: false,
                waiting_on: Some("Alex (Security)".into()),
                riskiest_bet: None,
                breadcrumb: Some("Follow up Thursday if no reply.".into()),
                workspace_ref: None,
                due_at: None,
                est_minutes: 20,
            },
            NewItemInput {
                title: "Plan weekend dinner with family".into(),
                bucket: Bucket::Family,
                domain_lens: DomainLens::Manager,
                node_kind: NodeKind::Task,
                energy_req: EnergyLevel::Low,
                importance: 3,
                pinned: false,
                waiting_on: None,
                riskiest_bet: None,
                breadcrumb: Some("Check if Saturday 6pm works for everyone.".into()),
                workspace_ref: None,
                due_at: None,
                est_minutes: 30,
            },
        ];

        for item in samples {
            self.add_item(item).await?;
        }

        self.regenerate_draft_blocks(date, DayMode::WorkDay, EnergyLevel::Steady)
            .await?;
        Ok(true)
    }

    /// Build the immutable, pre-sorted `DeskSnapshot` for a stateless UI shell.
    pub async fn get_desk_snapshot(&self, date: &str) -> Result<DeskSnapshot> {
        let (day_mode, energy_level, briefing_completed) =
            self.storage.load_daily_state(date).await?;

        self.ensure_initial_draft_blocks(date, day_mode, energy_level)
            .await?;

        let all_items = self.load_items_with_freshness(day_mode).await?;

        let mut active_candidates: Vec<Item> = Vec::new();
        let mut vault_items: Vec<Item> = Vec::new();

        for item in all_items.iter().cloned() {
            let has_hard_deadline = item.due_at.as_deref().is_some_and(|d| d.starts_with(date));
            let on_duty = day_mode.is_bucket_on_duty(item.bucket);
            if item.status == ItemStatus::Active && (on_duty || has_hard_deadline) {
                active_candidates.push(item);
            } else {
                vault_items.push(item);
            }
        }

        active_candidates.sort_by(|a, b| compare_rank(a, b, energy_level, date));

        // Hard Cap of 3 for the Tiny Viewport
        let mut top_three = Vec::with_capacity(3);
        for (idx, item) in active_candidates.into_iter().enumerate() {
            if idx < 3 {
                top_three.push(item);
            } else {
                vault_items.push(item);
            }
        }

        let timeline = self.build_timeline(date, &all_items).await?;
        let untriaged = self.storage.list_untriaged_dumps().await?;
        let total_raw_dumps = self.storage.count_untriaged_dumps().await?;

        // Decision Needed stays completely hidden until 3+ untriaged dumps cluster.
        let pending_decisions = if untriaged.len() >= 3 {
            untriaged
        } else {
            Vec::new()
        };

        let vault_count = vault_items.len() as u32;

        Ok(DeskSnapshot {
            date: date.to_string(),
            day_mode,
            energy_level,
            briefing_completed,
            top_three,
            timeline,
            vault_items,
            vault_count,
            pending_decisions,
            total_raw_dumps,
        })
    }

    pub async fn list_untriaged_dumps(&self) -> Result<Vec<RawDump>> {
        self.storage.list_untriaged_dumps().await
    }

    async fn load_items_with_freshness(&self, day_mode: DayMode) -> Result<Vec<Item>> {
        let now = self.clock.now();
        let stored = self.storage.list_non_done_items().await?;
        Ok(stored
            .into_iter()
            .map(|row| {
                let freshness = compute_freshness(
                    now,
                    &row.last_touched_at,
                    row.domain_lens,
                    row.node_kind,
                    row.pinned,
                    row.due_at.is_some(),
                    day_mode.is_bucket_on_duty(row.bucket),
                );
                row.with_freshness(freshness)
            })
            .collect())
    }

    async fn ensure_initial_draft_blocks(
        &self,
        date: &str,
        mode: DayMode,
        energy: EnergyLevel,
    ) -> Result<()> {
        if self.storage.count_fluid_blocks(date).await? > 0 {
            return Ok(());
        }
        self.regenerate_draft_blocks(date, mode, energy).await
    }

    async fn regenerate_draft_blocks(
        &self,
        date: &str,
        mode: DayMode,
        energy: EnergyLevel,
    ) -> Result<()> {
        self.storage.delete_draft_fluid_blocks(date).await?;

        let existing_blocks = self.storage.list_fluid_blocks(date).await?;
        let mut used_ids = Vec::new();
        let mut busy_intervals: Vec<(i32, i32)> = Vec::new();

        for b in existing_blocks {
            used_ids.push(b.item_id);
            if b.state == BlockState::Accepted {
                if let (Some(s), Some(e)) =
                    (parse_hhmm_minutes(&b.start_at), parse_hhmm_minutes(&b.end_at))
                {
                    busy_intervals.push((s, e));
                }
            }
        }

        for anchor in self.storage.list_hard_anchors(date).await? {
            if let (Some(s), Some(e)) = (
                parse_hhmm_minutes(&anchor.start_at),
                parse_hhmm_minutes(&anchor.end_at),
            ) {
                busy_intervals.push((s, e));
            }
        }

        let mut remaining_gaps = compute_open_gaps(9 * 60, 18 * 60, &mut busy_intervals);

        let mut candidates: Vec<Item> = self
            .load_items_with_freshness(mode)
            .await?
            .into_iter()
            .filter(|i| {
                i.status == ItemStatus::Active
                    && !used_ids.contains(&i.id)
                    && (mode.is_bucket_on_duty(i.bucket)
                        || i.due_at.as_deref().is_some_and(|d| d.starts_with(date)))
            })
            .collect();
        candidates.sort_by(|a, b| compare_rank(a, b, energy, date));

        let mut drafted = 0;
        for item in candidates {
            if drafted >= 3 {
                break;
            }
            let duration = item.est_minutes.clamp(20, 180);
            if let Some(gap_idx) = remaining_gaps
                .iter()
                .position(|(gs, ge)| ge - gs >= duration)
            {
                let (gs, ge) = remaining_gaps[gap_idx];
                let block_end = gs + duration;
                let start_str = format_date_minutes(date, gs);
                let end_str = format_date_minutes(date, block_end);
                self.storage
                    .insert_fluid_block(item.id, &start_str, &end_str, BlockState::Draft)
                    .await?;
                let next_start = block_end + 15;
                if next_start < ge {
                    remaining_gaps[gap_idx] = (next_start, ge);
                } else {
                    remaining_gaps.remove(gap_idx);
                }
                drafted += 1;
            }
        }

        Ok(())
    }

    async fn build_timeline(&self, date: &str, all_items: &[Item]) -> Result<Vec<TimelineBlock>> {
        let mut blocks = Vec::new();
        let item_map: HashMap<i64, &Item> = all_items.iter().map(|i| (i.id, i)).collect();

        for anchor in self.storage.list_hard_anchors(date).await? {
            blocks.push(TimelineBlock {
                id: anchor.id,
                fluid_block_id: None,
                item_id: None,
                bucket: anchor.bucket,
                title: anchor.title,
                domain_lens: None,
                start_at: anchor.start_at,
                end_at: anchor.end_at,
                kind: TimelineKind::HardAnchor,
            });
        }

        for fb in self.storage.list_fluid_blocks(date).await? {
            if fb.state == BlockState::Vetoed {
                continue;
            }
            let Some(item) = item_map.get(&fb.item_id) else {
                continue;
            };
            let kind = match fb.state {
                BlockState::Accepted => TimelineKind::FluidAccepted,
                _ => TimelineKind::FluidDraft,
            };
            blocks.push(TimelineBlock {
                id: format!("fluid-{}", fb.id),
                fluid_block_id: Some(fb.id),
                item_id: Some(fb.item_id),
                start_at: fb.start_at,
                end_at: fb.end_at,
                title: item.title.clone(),
                bucket: item.bucket,
                domain_lens: Some(item.domain_lens),
                kind,
            });
        }

        blocks.sort_by(|a, b| a.start_at.cmp(&b.start_at));
        Ok(blocks)
    }
}

/// Natural Neglect Decay visual contrast factor:
/// - `EVIDENCE` nodes and `pinned` items never decay (1.0).
/// - Off-duty buckets freeze decay (1.0).
/// - `BET` lens decays faster (7-day fade) than `MAKER`/`MANAGER` (14-day fade).
pub fn compute_freshness(
    now: Timestamp,
    last_touched_at: &str,
    lens: DomainLens,
    node_kind: NodeKind,
    pinned: bool,
    has_deadline: bool,
    on_duty: bool,
) -> f32 {
    if node_kind == NodeKind::Evidence || pinned || has_deadline || !on_duty {
        return 1.0;
    }
    let Ok(touched) = last_touched_at.parse::<Timestamp>() else {
        return 1.0;
    };
    let elapsed_secs = now.as_second().saturating_sub(touched.as_second()).max(0);
    let elapsed_days = (elapsed_secs as f32) / 86_400.0;
    let decay_window_days = match lens {
        DomainLens::Bet => 7.0,
        DomainLens::Maker | DomainLens::Manager => 14.0,
    };
    let ratio = (elapsed_days / decay_window_days).clamp(0.0, 1.0);
    1.0 - (ratio * 0.65)
}

fn compare_rank(a: &Item, b: &Item, current_energy: EnergyLevel, today: &str) -> std::cmp::Ordering {
    let score = |item: &Item| -> (i32, i32, i32, i32) {
        let diff = item.energy_req.rank_value() - current_energy.rank_value();
        let energy_score = if diff == 0 {
            3
        } else if diff < 0 {
            2
        } else {
            0
        };
        let urgency_score = match item.due_at.as_deref() {
            Some(d) if d.starts_with(today) => 2,
            Some(_) => 1,
            None => 0,
        };
        let pinned_score = if item.pinned { 1 } else { 0 };
        (energy_score, item.importance, urgency_score, pinned_score)
    };
    score(b).cmp(&score(a)).then_with(|| a.id.cmp(&b.id))
}

fn parse_hhmm_minutes(iso: &str) -> Option<i32> {
    let time_part = iso.split('T').nth(1)?;
    let mut parts = time_part.split(':');
    let h: i32 = parts.next()?.parse().ok()?;
    let m: i32 = parts.next()?.parse().ok()?;
    Some(h * 60 + m)
}

fn format_date_minutes(date: &str, total_minutes: i32) -> String {
    let h = (total_minutes / 60).clamp(0, 23);
    let m = (total_minutes % 60).clamp(0, 59);
    format!("{date}T{h:02}:{m:02}:00")
}

fn compute_open_gaps(day_start: i32, day_end: i32, busy: &mut Vec<(i32, i32)>) -> Vec<(i32, i32)> {
    busy.sort_by_key(|&(s, _)| s);
    let mut gaps = Vec::new();
    let mut cursor = day_start;
    for (s, e) in busy.iter().copied() {
        let clamped_s = s.clamp(day_start, day_end);
        let clamped_e = e.clamp(day_start, day_end);
        if clamped_s > cursor {
            gaps.push((cursor, clamped_s));
        }
        if clamped_e > cursor {
            cursor = clamped_e;
        }
    }
    if cursor < day_end {
        gaps.push((cursor, day_end));
    }
    gaps
}
