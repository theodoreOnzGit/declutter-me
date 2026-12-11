use std::collections::HashMap;

use jiff::{Span, Timestamp};

use crate::calendar::{TimeGap, find_open_gaps, parse_ics_for_date};
use crate::error::{CoreError, Result};
use crate::intake::{
    AttachmentRef, ClarificationAnswer, ClarificationQuestion, IntakeBundle, NodePlacement,
    TriageOutcome,
};
use crate::lsp::{BacklinkRef, PathSegment, SymbolSpan, SymbolTable};
use crate::model::{
    BlockState, Bucket, DayMode, DeadBetRecord, DecayReviewKind, DecayReviewPrompt, DeskSnapshot,
    DomainLens, EnergyLevel, FireAlarm, HardAnchor, Item, ItemStatus, LifecycleState, NewItemInput,
    NodeKind, RawDump, RecycleBinEntry, RetentionChoice, SweepReport, TimelineBlock, TimelineKind,
    TriageState,
};
use crate::ports::{
    Clock, LlmEngine, LlmMessage, LlmRequest, LlmRole, NoopLlmEngine, Storage, SystemClock,
};
use crate::search::{SearchHit, SearchHitKind, fuzzy_score};

#[cfg(feature = "turso-storage")]
use crate::adapters::TursoStorage;

pub const UNREVIEWED_CHECK_DAYS: i64 = 7;
pub const DEFAULT_RETENTION_DAYS: i64 = 60;
pub const LONG_DEFER_DAYS: i64 = 730;
pub const RECYCLE_BIN_PURGE_DAYS: i64 = 30;

fn add_days(ts: Timestamp, days: i64) -> Timestamp {
    ts.checked_add(Span::new().hours(days * 24)).unwrap_or(ts)
}

fn elapsed_days(now: Timestamp, then_iso: &str) -> Option<i64> {
    let then: Timestamp = then_iso.parse().ok()?;
    let secs = now.as_second().saturating_sub(then.as_second());
    Some(secs / 86_400)
}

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

    /// Whole days (rounded up) from the engine clock until `then_iso`; negative if past.
    pub fn days_until(&self, then_iso: &str) -> Option<i64> {
        let then: Timestamp = then_iso.parse().ok()?;
        let secs = then.as_second() - self.clock.now().as_second();
        Some((secs + 86_399).div_euclid(86_400))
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

    /// Add a user-created structured item into `items` (starts `ACTIVE` with 60d retention,
    /// or `PERMANENT` for `EVIDENCE` nodes).
    pub async fn add_item(&self, input: NewItemInput) -> Result<i64> {
        let trimmed = input.title.trim();
        if trimmed.is_empty() {
            return Err(CoreError::InvalidInput("item title cannot be empty".into()));
        }
        let now_ts = self.clock.now();
        let now = now_ts.to_string();
        let status = if input
            .waiting_on
            .as_deref()
            .is_some_and(|w| !w.trim().is_empty())
        {
            ItemStatus::WaitingOn
        } else {
            ItemStatus::Active
        };
        let (lifecycle_state, expires_at) = if input.node_kind == NodeKind::Evidence {
            (LifecycleState::Permanent, None)
        } else {
            (
                LifecycleState::Active,
                Some(add_days(now_ts, DEFAULT_RETENTION_DAYS).to_string()),
            )
        };
        self.storage
            .insert_item_with_lifecycle(
                &input,
                status,
                lifecycle_state,
                &now,
                Some(&now),
                expires_at.as_deref(),
            )
            .await
    }

    /// Passive Approval Hook: viewing an `UNREVIEWED` node silently transitions it to `ACTIVE`
    /// and starts its 60-day retention timer. Returns `true` if the node was passively approved.
    pub async fn on_open_node(&self, item_id: i64) -> Result<bool> {
        let Some(item) = self.storage.get_item(item_id).await? else {
            return Err(CoreError::NotFound(format!("item {item_id}")));
        };
        if item.lifecycle_state != LifecycleState::Unreviewed {
            return Ok(false);
        }
        let now_ts = self.clock.now();
        let now = now_ts.to_string();
        let expires = add_days(now_ts, DEFAULT_RETENTION_DAYS).to_string();
        self.storage
            .update_item_lifecycle(
                item_id,
                LifecycleState::Active,
                Some(&now),
                Some(&expires),
                None,
                &now,
            )
            .await?;
        Ok(true)
    }

    /// Expiry & Sweep Worker (invoked on app launch / drawer open):
    /// - Queues `UNREVIEWED` nodes older than 7 days for `"Is this still important?"`.
    /// - Queues `ACTIVE` nodes past `expires_at` for 4-way retention check.
    /// - Permanently purges `RECYCLE_BIN` nodes whose `deleted_at` is older than 30 days.
    pub async fn run_decay_sweep(&self) -> Result<SweepReport> {
        let now_ts = self.clock.now();
        let all = self.storage.list_all_items().await?;
        let mut due_reviews = Vec::new();
        let mut to_purge = Vec::new();

        for item in all {
            match item.lifecycle_state {
                LifecycleState::Unreviewed => {
                    if let Some(age) = elapsed_days(now_ts, &item.created_at) {
                        if age >= UNREVIEWED_CHECK_DAYS {
                            due_reviews.push(DecayReviewPrompt {
                                item_id: item.id,
                                title: item.title,
                                kind: DecayReviewKind::Unreviewed7Day,
                                age_days: age,
                            });
                        }
                    }
                }
                LifecycleState::Active => {
                    if item.status == ItemStatus::Done || item.node_kind == NodeKind::Evidence {
                        continue;
                    }
                    if let Some(exp_str) = item.expires_at.as_deref() {
                        if let Ok(exp_ts) = exp_str.parse::<Timestamp>() {
                            if now_ts >= exp_ts {
                                let age = elapsed_days(
                                    now_ts,
                                    item.approved_at.as_deref().unwrap_or(&item.created_at),
                                )
                                .unwrap_or(DEFAULT_RETENTION_DAYS);
                                due_reviews.push(DecayReviewPrompt {
                                    item_id: item.id,
                                    title: item.title,
                                    kind: DecayReviewKind::ActiveExpired,
                                    age_days: age,
                                });
                            }
                        }
                    }
                }
                LifecycleState::Permanent => {}
                LifecycleState::RecycleBin => {
                    if let Some(del_str) = item.deleted_at.as_deref() {
                        if let Some(age) = elapsed_days(now_ts, del_str) {
                            if age >= RECYCLE_BIN_PURGE_DAYS {
                                to_purge.push(item.id);
                            }
                        }
                    }
                }
            }
        }

        if !to_purge.is_empty() {
            self.storage.hard_delete_items(&to_purge).await?;
        }

        Ok(SweepReport {
            due_reviews,
            purged_item_ids: to_purge,
        })
    }

    /// Resolve a 7-day `"Is this still important?"` check on an `UNREVIEWED` node.
    pub async fn resolve_unreviewed_check(&self, item_id: i64, still_important: bool) -> Result<()> {
        let now_ts = self.clock.now();
        let now = now_ts.to_string();
        let updated = if still_important {
            let expires = add_days(now_ts, DEFAULT_RETENTION_DAYS).to_string();
            self.storage
                .update_item_lifecycle(
                    item_id,
                    LifecycleState::Active,
                    Some(&now),
                    Some(&expires),
                    None,
                    &now,
                )
                .await?
        } else {
            self.storage
                .update_item_lifecycle(
                    item_id,
                    LifecycleState::RecycleBin,
                    None,
                    None,
                    Some(&now),
                    &now,
                )
                .await?
        };
        if !updated {
            return Err(CoreError::NotFound(format!("item {item_id}")));
        }
        Ok(())
    }

    /// Resolve a 60-day retention check on an `ACTIVE` node.
    pub async fn resolve_retention_check(&self, item_id: i64, choice: RetentionChoice) -> Result<()> {
        let Some(item) = self.storage.get_item(item_id).await? else {
            return Err(CoreError::NotFound(format!("item {item_id}")));
        };
        let now_ts = self.clock.now();
        let now = now_ts.to_string();
        let approved = item.approved_at.as_deref().unwrap_or(&now);

        match choice {
            RetentionChoice::Delete => {
                self.storage
                    .update_item_lifecycle(
                        item_id,
                        LifecycleState::RecycleBin,
                        item.approved_at.as_deref(),
                        None,
                        Some(&now),
                        &now,
                    )
                    .await?;
            }
            RetentionChoice::Defer60Days => {
                let expires = add_days(now_ts, DEFAULT_RETENTION_DAYS).to_string();
                self.storage
                    .update_item_lifecycle(
                        item_id,
                        LifecycleState::Active,
                        Some(approved),
                        Some(&expires),
                        None,
                        &now,
                    )
                    .await?;
            }
            RetentionChoice::Defer2Years => {
                let expires = add_days(now_ts, LONG_DEFER_DAYS).to_string();
                self.storage
                    .update_item_lifecycle(
                        item_id,
                        LifecycleState::Active,
                        Some(approved),
                        Some(&expires),
                        None,
                        &now,
                    )
                    .await?;
            }
            RetentionChoice::MakePermanent => {
                self.storage
                    .update_item_lifecycle(
                        item_id,
                        LifecycleState::Permanent,
                        Some(approved),
                        None,
                        None,
                        &now,
                    )
                    .await?;
            }
        }
        Ok(())
    }

    /// List soft-deleted items currently in the Recycle Bin with remaining days until purge.
    pub async fn list_recycle_bin(&self) -> Result<Vec<RecycleBinEntry>> {
        let now_ts = self.clock.now();
        let all = self.storage.list_all_items().await?;
        let mut out = Vec::new();
        for item in all {
            if item.lifecycle_state == LifecycleState::RecycleBin {
                let del_at = item.deleted_at.unwrap_or_else(|| item.last_touched_at.clone());
                let elapsed = elapsed_days(now_ts, &del_at).unwrap_or(0);
                let remaining = (RECYCLE_BIN_PURGE_DAYS - elapsed).max(0);
                out.push(RecycleBinEntry {
                    item_id: item.id,
                    title: item.title,
                    deleted_at: del_at,
                    days_remaining: remaining,
                });
            }
        }
        Ok(out)
    }

    /// Restore a soft-deleted node from the Recycle Bin back to `ACTIVE` with a fresh 60d timer.
    pub async fn restore_from_recycle_bin(&self, item_id: i64) -> Result<()> {
        let now_ts = self.clock.now();
        let now = now_ts.to_string();
        let expires = add_days(now_ts, DEFAULT_RETENTION_DAYS).to_string();
        let updated = self
            .storage
            .update_item_lifecycle(
                item_id,
                LifecycleState::Active,
                Some(&now),
                Some(&expires),
                None,
                &now,
            )
            .await?;
        if !updated {
            return Err(CoreError::NotFound(format!("item {item_id}")));
        }
        Ok(())
    }

    /// Permanently purge all items currently in the Recycle Bin. Returns purged item IDs.
    pub async fn empty_recycle_bin(&self) -> Result<Vec<i64>> {
        let all = self.storage.list_all_items().await?;
        let ids: Vec<i64> = all
            .into_iter()
            .filter(|i| i.lifecycle_state == LifecycleState::RecycleBin)
            .map(|i| i.id)
            .collect();
        if !ids.is_empty() {
            self.storage.hard_delete_items(&ids).await?;
        }
        Ok(ids)
    }

    /// UI-agnostic Auto-Create intake pipeline (`IntakeBundle` → optional MCQ → `UNREVIEWED` node).
    ///
    /// Works deterministically with zero LLM (and ready to incorporate `LlmEngine` later).
    pub async fn submit_intake(
        &self,
        bundle: &IntakeBundle,
        answers: &[ClarificationAnswer],
    ) -> Result<TriageOutcome> {
        let raw_text = extract_intake_text(bundle)?;
        let lower = raw_text.to_ascii_lowercase();

        // Check if we already have clear placement context (scoped parent, explicit answer, or strong keyword)
        let answer_map: HashMap<&str, &str> = answers
            .iter()
            .map(|a| (a.question_id.as_str(), a.selected.as_str()))
            .collect();

        let inferred_lens = infer_lens_from_text(&lower);
        let is_ambiguous =
            bundle.scoped_parent_id.is_none() && answers.is_empty() && inferred_lens.is_none();

        if is_ambiguous {
            let default_area = if bundle.vault_profile.eq_ignore_ascii_case("home") {
                vec![
                    "Family".into(),
                    "Personal project".into(),
                    "Friends".into(),
                ]
            } else {
                vec![
                    "Deep Work".into(),
                    "Office / Admin".into(),
                    "Experiment".into(),
                ]
            };
            return Ok(TriageOutcome::NeedsClarification {
                questions: vec![
                    ClarificationQuestion {
                        id: "area".into(),
                        prompt: "Where does this belong?".into(),
                        options: default_area,
                        allow_other: true,
                    },
                    ClarificationQuestion {
                        id: "placement".into(),
                        prompt: "How soon should this surface?".into(),
                        options: vec![
                            "Today's Desk".into(),
                            "Keep on Map".into(),
                            "Park in Vault".into(),
                        ],
                        allow_other: false,
                    },
                ],
            });
        }

        // Resolve bucket (strictly respecting vault_profile boundary)
        let bucket = if bundle.vault_profile.eq_ignore_ascii_case("home") {
            match answer_map.get("area").copied() {
                Some("Friends") => Bucket::Friends,
                Some("Personal project") => Bucket::Passion,
                _ => Bucket::Family,
            }
        } else {
            match answer_map.get("area").copied() {
                Some("Experiment") => Bucket::Passion,
                _ => Bucket::Work,
            }
        };

        let domain_lens = match answer_map.get("area").copied() {
            Some("Deep Work") | Some("Personal project") => DomainLens::Maker,
            Some("Experiment") => DomainLens::Bet,
            Some("Office / Admin") | Some("Family") | Some("Friends") => DomainLens::Manager,
            _ => inferred_lens.unwrap_or(DomainLens::Manager),
        };

        let placement = match answer_map.get("placement").copied() {
            Some("Today's Desk") => NodePlacement::Desk,
            Some("Park in Vault") => NodePlacement::Vault,
            _ => NodePlacement::MapOnly,
        };

        let status = match placement {
            NodePlacement::Vault => ItemStatus::Parked,
            NodePlacement::Desk | NodePlacement::MapOnly => ItemStatus::Active,
        };

        let importance = match placement {
            NodePlacement::Desk => 3,
            NodePlacement::MapOnly => 2,
            NodePlacement::Vault => 1,
        };

        let title = summarize_title(&raw_text);
        let now = self.now_iso();
        let input = NewItemInput {
            title: title.clone(),
            bucket,
            domain_lens,
            node_kind: NodeKind::Task,
            energy_req: match domain_lens {
                DomainLens::Maker => EnergyLevel::Deep,
                DomainLens::Bet => EnergyLevel::Steady,
                DomainLens::Manager => EnergyLevel::Steady,
            },
            importance,
            pinned: placement == NodePlacement::Desk,
            waiting_on: None,
            riskiest_bet: None,
            breadcrumb: None,
            workspace_ref: None,
            due_at: None,
            est_minutes: match domain_lens {
                DomainLens::Maker => 90,
                DomainLens::Bet => 60,
                DomainLens::Manager => 30,
            },
        };

        // Decay by Default: auto-created nodes start in UNREVIEWED (7-day check, passive approval on view).
        let item_id = self
            .storage
            .insert_item_with_lifecycle(
                &input,
                status,
                LifecycleState::Unreviewed,
                &now,
                None,
                None,
            )
            .await?;

        if let Some(parent_id) = bundle.scoped_parent_id {
            self.reparent_item(item_id, Some(parent_id)).await?;
        }

        Ok(TriageOutcome::AutoCreated {
            item_id,
            title,
            bucket,
            domain_lens,
            placement,
            lifecycle_state: LifecycleState::Unreviewed,
        })
    }

    /// Fuzzy-find search across active items, vault items, and untriaged raw notes (capped 3–5 results).
    pub async fn fuzzy_search(&self, query: &str, limit: usize) -> Result<Vec<SearchHit>> {
        let cap = limit.clamp(1, 10);
        let items = self.storage.list_non_done_items().await?;
        let dumps = self.storage.list_untriaged_dumps().await?;
        let mut hits = Vec::new();

        for item in items {
            let best_score = [
                fuzzy_score(query, &item.title),
                item.breadcrumb.as_deref().and_then(|b| fuzzy_score(query, b).map(|s| s - 25)),
                item.workspace_ref.as_deref().and_then(|w| fuzzy_score(query, w).map(|s| s - 15)),
            ]
            .into_iter()
            .flatten()
            .max();

            if let Some(score) = best_score {
                let kind = if item.status == ItemStatus::Active {
                    SearchHitKind::ActiveItem
                } else {
                    SearchHitKind::VaultItem
                };
                hits.push(SearchHit {
                    kind,
                    id: item.id,
                    title: item.title,
                    subtitle: item.breadcrumb,
                    score,
                });
            }
        }

        for dump in dumps {
            if let Some(score) = fuzzy_score(query, &dump.content) {
                hits.push(SearchHit {
                    kind: SearchHitKind::RawNote,
                    id: dump.id,
                    title: dump.content,
                    subtitle: None,
                    score: score - 10,
                });
            }
        }

        hits.sort_by(|a, b| b.score.cmp(&a.score).then_with(|| a.id.cmp(&b.id)));
        hits.truncate(cap);
        Ok(hits)
    }

    /// Inline auto-save for the 3-element Node Card (Title + Note; first line doubles as Desk breadcrumb).
    pub async fn update_item_title_and_note(
        &self,
        item_id: i64,
        title: &str,
        note: &str,
    ) -> Result<()> {
        if title.trim().is_empty() {
            return Err(CoreError::InvalidInput("item title cannot be empty".into()));
        }
        let now = self.now_iso();
        let updated = self
            .storage
            .update_item_title_and_note(item_id, title, note, &now)
            .await?;
        if !updated {
            return Err(CoreError::NotFound(format!("item {item_id}")));
        }
        Ok(())
    }

    /// Re-parent a node in the Project Map hierarchy (rejects self-parenting and cycles).
    pub async fn reparent_item(&self, item_id: i64, new_parent_id: Option<i64>) -> Result<()> {
        if let Some(pid) = new_parent_id {
            if pid == item_id {
                return Err(CoreError::InvalidInput(
                    "a node cannot be its own parent".into(),
                ));
            }
            let all = self.storage.list_all_items().await?;
            let by_id: HashMap<i64, Option<i64>> =
                all.iter().map(|i| (i.id, i.parent_id)).collect();
            if !by_id.contains_key(&pid) {
                return Err(CoreError::NotFound(format!("parent item {pid}")));
            }
            // Walk ancestors of new_parent_id to ensure item_id is not an ancestor (cycle guard).
            let mut cursor = Some(pid);
            let mut depth = 0;
            while let Some(curr) = cursor {
                if curr == item_id {
                    return Err(CoreError::InvalidInput(
                        "reparenting would create a cycle".into(),
                    ));
                }
                depth += 1;
                if depth > 64 {
                    break;
                }
                cursor = by_id.get(&curr).copied().flatten();
            }
        }
        let now = self.now_iso();
        let updated = self
            .storage
            .update_item_parent(item_id, new_parent_id, &now)
            .await?;
        if !updated {
            return Err(CoreError::NotFound(format!("item {item_id}")));
        }
        Ok(())
    }

    /// Toggle "Pin to Desk". Pinning re-activates the item so it competes for the Top 3;
    /// unpinning parks it back in the Vault (mirrors the web demo behaviour).
    /// Returns the new pinned state.
    pub async fn toggle_pin_to_desk(&self, item_id: i64) -> Result<bool> {
        let Some(item) = self.storage.get_item(item_id).await? else {
            return Err(CoreError::NotFound(format!("item {item_id}")));
        };
        let now = self.now_iso();
        let pinned = !item.pinned;
        self.storage.update_item_pinned(item_id, pinned, &now).await?;
        let status = if pinned { ItemStatus::Active } else { ItemStatus::Parked };
        self.storage.update_item_status(item_id, status, &now).await?;
        Ok(pinned)
    }

    /// Undo for a vetoed suggestion: `VETOED` -> `DRAFT`.
    pub async fn unveto_fluid_block(&self, block_id: i64) -> Result<()> {
        let updated = self
            .storage
            .update_fluid_block_state(block_id, BlockState::Draft)
            .await?;
        if !updated {
            return Err(CoreError::NotFound(format!("fluid_block {block_id}")));
        }
        Ok(())
    }

    /// Undo for triage: returns the dump to `UNTRIAGED`. If triage had promoted it to an
    /// item, that freshly created item is removed (the dump text is preserved).
    pub async fn undo_triage_raw_dump(&self, dump_id: i64) -> Result<()> {
        let Some(dump) = self.storage.get_raw_dump(dump_id).await? else {
            return Err(CoreError::NotFound(format!("raw_dump {dump_id}")));
        };
        if let Some(item_id) = dump.linked_item {
            self.storage.hard_delete_items(&[item_id]).await?;
        }
        self.storage
            .update_raw_dump_triage(dump_id, TriageState::Untriaged, None)
            .await?;
        Ok(())
    }

    /// Update a node's LSP aliases/synonyms.
    pub async fn update_item_aliases(&self, item_id: i64, aliases: &[String]) -> Result<()> {
        let now = self.now_iso();
        let updated = self
            .storage
            .update_item_aliases(item_id, aliases, &now)
            .await?;
        if !updated {
            return Err(CoreError::NotFound(format!("item {item_id}")));
        }
        Ok(())
    }

    /// Return ordered ancestor segments (`[Root, ..., Parent]`) for the clickable Parent Path.
    pub async fn get_parent_path(&self, item_id: i64) -> Result<Vec<PathSegment>> {
        let all = self.storage.list_all_items().await?;
        let by_id: HashMap<i64, _> = all.iter().map(|i| (i.id, i)).collect();
        let Some(start) = by_id.get(&item_id) else {
            return Err(CoreError::NotFound(format!("item {item_id}")));
        };
        let mut segments = Vec::new();
        let mut cursor = start.parent_id;
        let mut seen = Vec::new();
        while let Some(pid) = cursor {
            if seen.contains(&pid) || seen.len() > 32 {
                break;
            }
            seen.push(pid);
            let Some(parent) = by_id.get(&pid) else {
                break;
            };
            if parent.lifecycle_state == LifecycleState::RecycleBin {
                break;
            }
            segments.push(PathSegment {
                item_id: parent.id,
                title: parent.title.clone(),
            });
            cursor = parent.parent_id;
        }
        segments.reverse();
        Ok(segments)
    }

    /// Single-pass O(n) LSP auto-linking: find all whole-word symbol spans inside `note_text`.
    pub async fn resolve_symbol_spans(
        &self,
        self_item_id: i64,
        note_text: &str,
    ) -> Result<Vec<SymbolSpan>> {
        let all = self.storage.list_all_items().await?;
        let table = SymbolTable::build(&all);
        Ok(table.find_spans(self_item_id, note_text))
    }

    /// Find References (backlinks): list all non-`RECYCLE_BIN` nodes whose note mentions `target_item_id`.
    pub async fn find_references(&self, target_item_id: i64) -> Result<Vec<BacklinkRef>> {
        let all = self.storage.list_all_items().await?;
        let table = SymbolTable::build(&all);
        let mut refs = Vec::new();
        for item in &all {
            if item.id == target_item_id || item.lifecycle_state == LifecycleState::RecycleBin {
                continue;
            }
            let Some(note) = item.breadcrumb.as_deref() else {
                continue;
            };
            let spans = table.find_spans(item.id, note);
            if spans.iter().any(|s| s.target_item_id == target_item_id) {
                let first_line = note.lines().next().unwrap_or(note).trim().to_string();
                refs.push(BacklinkRef {
                    source_item_id: item.id,
                    source_title: item.title.clone(),
                    snippet: first_line,
                });
            }
        }
        Ok(refs)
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

    /// Export all user-generated mindmap items and untriaged raw notes as human-readable TOML (#40).
    pub async fn export_mindmap_toml(&self, vault_name: &str) -> Result<String> {
        use crate::graph::{GraphNode, LayerOrigin, LifePillar, Placement, TodoNote};

        let items = self.storage.list_all_items().await?;
        let dumps = self.storage.list_untriaged_dumps().await?;

        let iso_to_epoch = |s: &str| -> i64 {
            s.parse::<Timestamp>().map(|t| t.as_second()).unwrap_or(0)
        };

        let nodes: Vec<GraphNode> = items
            .into_iter()
            .map(|stored| {
                let pillar = match stored.bucket {
                    Bucket::Work => LifePillar::Work,
                    Bucket::Family => LifePillar::Family,
                    Bucket::Friends => LifePillar::Relationships,
                    Bucket::Passion => LifePillar::Holidays,
                };
                GraphNode {
                    id: format!("item-{}", stored.id),
                    title: stored.title,
                    note: stored.breadcrumb.unwrap_or_default(),
                    origin: LayerOrigin::UserDefined,
                    pillar,
                    parent_id: stored.parent_id.map(|pid| format!("item-{pid}")),
                    aliases: stored.aliases,
                    child_templates: Vec::new(),
                    centroid: None,
                    sample_count: 0,
                    lifecycle: stored.lifecycle_state,
                    placement: if stored.pinned {
                        Placement::Desk
                    } else {
                        Placement::Vault
                    },
                    created_at_epoch_s: iso_to_epoch(&stored.created_at),
                    approved_at_epoch_s: stored.approved_at.as_deref().map(iso_to_epoch),
                    expires_at_epoch_s: stored.expires_at.as_deref().map(iso_to_epoch),
                    deleted_at_epoch_s: stored.deleted_at.as_deref().map(iso_to_epoch),
                    last_touched_epoch_s: iso_to_epoch(&stored.last_touched_at),
                }
            })
            .collect();

        let todos: Vec<TodoNote> = dumps
            .into_iter()
            .map(|d| TodoNote {
                id: format!("dump-{}", d.id),
                text: d.content,
                created_at_epoch_s: iso_to_epoch(&d.created_at),
            })
            .collect();

        crate::toml_format::export_mindmap_toml(vault_name, &nodes, &todos)
    }

    /// Import user-generated mindmap nodes and raw notes from a human-readable TOML document (#40).
    /// Skips nodes/notes that already exist by case-insensitive title/content to stay idempotent.
    pub async fn import_mindmap_toml(&self, raw_toml: &str) -> Result<u32> {
        use std::collections::{HashMap, HashSet};
        use crate::graph::{LifePillar, Placement};

        let imported = crate::toml_format::import_mindmap_toml(raw_toml)?;
        let existing_items = self.storage.list_all_items().await?;
        let existing_titles: HashSet<String> = existing_items
            .iter()
            .map(|i| i.title.trim().to_lowercase())
            .collect();
        let existing_dumps: HashSet<String> = self
            .storage
            .list_untriaged_dumps()
            .await?
            .into_iter()
            .map(|d| d.content.trim().to_lowercase())
            .collect();

        let mut ext_to_db_id: HashMap<String, i64> = HashMap::new();
        let mut pending_parents: Vec<(i64, String)> = Vec::new();
        let mut imported_count: u32 = 0;

        let epoch_to_iso = |secs: i64| -> String {
            Timestamp::from_second(secs)
                .map(|t| t.to_string())
                .unwrap_or_else(|_| self.now_iso())
        };

        let now = self.now_iso();
        for node in &imported.nodes {
            let clean_title = node.title.trim();
            if clean_title.is_empty() || existing_titles.contains(&clean_title.to_lowercase()) {
                continue;
            }
            let bucket = match node.pillar {
                LifePillar::Work | LifePillar::Finance => Bucket::Work,
                LifePillar::Family | LifePillar::Health | LifePillar::Food => Bucket::Family,
                LifePillar::Relationships => Bucket::Friends,
                LifePillar::Holidays => Bucket::Passion,
            };
            let input = NewItemInput {
                title: clean_title.to_string(),
                bucket,
                domain_lens: infer_lens_from_text(&clean_title.to_lowercase())
                    .unwrap_or(DomainLens::Manager),
                node_kind: NodeKind::Task,
                energy_req: EnergyLevel::Steady,
                importance: 2,
                pinned: node.placement == Placement::Desk,
                est_minutes: 30,
                breadcrumb: if node.note.trim().is_empty() {
                    None
                } else {
                    Some(node.note.clone())
                },
                workspace_ref: None,
                waiting_on: None,
                riskiest_bet: None,
                due_at: None,
            };

            let created_iso = if node.created_at_epoch_s > 0 {
                epoch_to_iso(node.created_at_epoch_s)
            } else {
                now.clone()
            };
            let approved_iso = node.approved_at_epoch_s.map(epoch_to_iso);
            let expires_iso = node.expires_at_epoch_s.map(epoch_to_iso);

            let new_id = self
                .storage
                .insert_item_with_lifecycle(
                    &input,
                    ItemStatus::Active,
                    node.lifecycle,
                    &created_iso,
                    approved_iso.as_deref(),
                    expires_iso.as_deref(),
                )
                .await?;

            if !node.aliases.is_empty() {
                let _ = self
                    .storage
                    .update_item_aliases(new_id, &node.aliases, &now)
                    .await?;
            }

            if node.lifecycle == LifecycleState::RecycleBin {
                let deleted_iso = node
                    .deleted_at_epoch_s
                    .map(epoch_to_iso)
                    .unwrap_or_else(|| now.clone());
                let touched_iso = if node.last_touched_epoch_s > 0 {
                    epoch_to_iso(node.last_touched_epoch_s)
                } else {
                    now.clone()
                };
                self.storage
                    .update_item_lifecycle(
                        new_id,
                        LifecycleState::RecycleBin,
                        approved_iso.as_deref(),
                        None,
                        Some(&deleted_iso),
                        &touched_iso,
                    )
                    .await?;
            }

            ext_to_db_id.insert(node.id.clone(), new_id);
            if let Some(pid) = &node.parent_id {
                pending_parents.push((new_id, pid.clone()));
            }
            imported_count += 1;
        }

        for (child_id, ext_parent) in pending_parents {
            if let Some(&parent_db_id) = ext_to_db_id.get(&ext_parent) {
                let _ = self
                    .storage
                    .update_item_parent(child_id, Some(parent_db_id), &now)
                    .await?;
            }
        }

        for todo in &imported.todos {
            let clean = todo.text.trim();
            if clean.is_empty() || existing_dumps.contains(&clean.to_lowercase()) {
                continue;
            }
            self.capture_raw(clean).await?;
            imported_count += 1;
        }

        Ok(imported_count)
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

        let mut remaining_gaps: Vec<(i32, i32, Option<String>)> =
            compute_open_gaps(9 * 60, 18 * 60, &mut busy_intervals)
                .into_iter()
                .map(|(gs, ge)| (gs, ge, None))
                .collect();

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

            let chosen = match item.domain_lens {
                DomainLens::Maker => {
                    let item_repo = item
                        .workspace_ref
                        .as_deref()
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .map(str::to_ascii_lowercase);
                    let repo_compatible = |gap_repo: &Option<String>| -> bool {
                        match gap_repo {
                            Some(g) => item_repo.as_deref() == Some(g.as_str()),
                            None => true,
                        }
                    };
                    let maker_dur = item.est_minutes.clamp(120, 180);
                    if let Some(idx) = remaining_gaps.iter().position(|(gs, ge, gap_repo)| {
                        ge - gs >= 120 && ge - gs >= maker_dur && repo_compatible(gap_repo)
                    }) {
                        Some((idx, maker_dur, item_repo))
                    } else {
                        let fallback_dur = item.est_minutes.clamp(20, 180);
                        remaining_gaps
                            .iter()
                            .position(|(gs, ge, gap_repo)| {
                                ge - gs >= fallback_dur && repo_compatible(gap_repo)
                            })
                            .map(|idx| (idx, fallback_dur, item_repo))
                    }
                }
                DomainLens::Manager => {
                    let dur = item.est_minutes.clamp(20, 180);
                    // Prefer sub-120m Manager gaps first so admin work never fragments deep Maker blocks.
                    let idx = remaining_gaps
                        .iter()
                        .position(|(gs, ge, _)| ge - gs < 120 && ge - gs >= dur)
                        .or_else(|| {
                            remaining_gaps
                                .iter()
                                .position(|(gs, ge, _)| ge - gs >= dur)
                        });
                    idx.map(|i| (i, dur, None))
                }
                DomainLens::Bet => {
                    let dur = item.est_minutes.clamp(20, 180);
                    remaining_gaps
                        .iter()
                        .position(|(gs, ge, _)| ge - gs >= dur)
                        .map(|i| (i, dur, None))
                }
            };

            if let Some((gap_idx, duration, maker_repo)) = chosen {
                let (gs, ge, existing_repo) = remaining_gaps[gap_idx].clone();
                let block_end = gs + duration;
                let start_str = format_date_minutes(date, gs);
                let end_str = format_date_minutes(date, block_end);
                self.storage
                    .insert_fluid_block(item.id, &start_str, &end_str, BlockState::Draft)
                    .await?;
                let next_start = block_end + 15;
                if next_start < ge {
                    let next_repo = existing_repo.or(maker_repo);
                    remaining_gaps[gap_idx] = (next_start, ge, next_repo);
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

    /// Parse an Outlook / Google `.ics` feed for `date` (including `RRULE` recurrences),
    /// persist expanded `HardAnchor`s, and return the imported anchors.
    pub async fn import_ics_feed(
        &self,
        date: &str,
        account_id: &str,
        bucket: Bucket,
        ics_text: &str,
    ) -> Result<Vec<HardAnchor>> {
        let anchors = parse_ics_for_date(ics_text, account_id, bucket, date);
        let now = self.now_iso();
        for anchor in &anchors {
            self.storage.upsert_hard_anchor(anchor, &now).await?;
        }
        Ok(anchors)
    }

    /// Compute open Maker (>= 2h) and Manager (20m–119m) gaps for `date` from stored hard anchors.
    pub async fn compute_open_gaps_for_day(&self, date: &str) -> Result<Vec<TimeGap>> {
        let anchors = self.storage.list_hard_anchors(date).await?;
        Ok(find_open_gaps(date, &anchors, 9 * 60, 18 * 60))
    }

    /// Detect hard-deadline "fire alarm" whispers due on `date` or within 48 hours.
    /// These gently break through off-duty Day Mode muting without red guilt badges.
    pub async fn detect_fire_alarms(&self, date: &str) -> Result<Vec<FireAlarm>> {
        let (day_mode, _, _) = self.storage.load_daily_state(date).await?;
        let now_ts = self.clock.now();
        let cutoff = add_days(now_ts, 2);
        let items = self.storage.list_all_items().await?;
        let mut alarms = Vec::new();

        for item in items {
            if item.status == ItemStatus::Done
                || item.lifecycle_state == LifecycleState::RecycleBin
            {
                continue;
            }
            let Some(due) = item.due_at.as_deref() else {
                continue;
            };
            let is_imminent = if due.starts_with(date) {
                true
            } else if let Ok(due_ts) = due.parse::<Timestamp>() {
                due_ts <= cutoff
            } else {
                due.get(0..10).is_some_and(|d| d <= date)
            };
            if is_imminent {
                alarms.push(FireAlarm {
                    item_id: item.id,
                    title: item.title,
                    bucket: item.bucket,
                    due_at: due.to_string(),
                    off_duty: !day_mode.is_bucket_on_duty(item.bucket),
                });
            }
        }
        alarms.sort_by(|a, b| a.due_at.cmp(&b.due_at));
        Ok(alarms)
    }

    /// Prune a `BET` item and record why the dead bet was killed (append-only rationale in `raw_dumps`
    /// plus moving the item into `RECYCLE_BIN`).
    pub async fn kill_bet(&self, item_id: i64, kill_reason: &str) -> Result<DeadBetRecord> {
        let reason = kill_reason.trim();
        if reason.is_empty() {
            return Err(CoreError::InvalidInput(
                "kill reason cannot be empty".into(),
            ));
        }
        let Some(item) = self.storage.get_item(item_id).await? else {
            return Err(CoreError::NotFound(format!("item {item_id}")));
        };
        let now = self.now_iso();
        let log_line = format!(
            "[DEAD_BET] {} | bet={} | killed_because={}",
            item.title,
            item.riskiest_bet.as_deref().unwrap_or("n/a"),
            reason
        );
        let dump_id = self.storage.insert_raw_dump(&log_line, &now).await?;
        // Keep append-only rationale persisted in raw_dumps as FYI so it does not clutter untriaged inbox.
        self.storage
            .update_raw_dump_triage(dump_id, TriageState::Fyi, Some(item_id))
            .await?;
        self.storage
            .update_item_lifecycle(
                item_id,
                LifecycleState::RecycleBin,
                item.approved_at.as_deref(),
                None,
                Some(&now),
                &now,
            )
            .await?;
        Ok(DeadBetRecord {
            item_id,
            title: item.title,
            riskiest_bet: item.riskiest_bet,
            kill_reason: reason.to_string(),
            killed_at: now,
        })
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

fn extract_intake_text(bundle: &IntakeBundle) -> Result<String> {
    if let Some(t) = bundle.text.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        return Ok(t.to_string());
    }
    for att in &bundle.attachments {
        match att {
            AttachmentRef::Image { caption, uri, .. } => {
                if let Some(c) = caption.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
                    return Ok(c.to_string());
                }
                if !uri.trim().is_empty() {
                    return Ok(format!("Photo note ({uri})"));
                }
            }
            AttachmentRef::File { name, .. } if !name.trim().is_empty() => {
                return Ok(format!("Review file: {}", name.trim()));
            }
            AttachmentRef::ExternalSource {
                provider,
                snippet,
                uri,
            } => {
                if let Some(s) = snippet.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
                    return Ok(s.to_string());
                }
                return Ok(format!("{provider}: {uri}"));
            }
            _ => {}
        }
    }
    Err(CoreError::InvalidInput(
        "intake bundle must contain text or at least one attachment".into(),
    ))
}

fn infer_lens_from_text(lower: &str) -> Option<DomainLens> {
    if ["refactor", "benchmark", "prototype", "code", "rust", "build", "debug", "repo"]
        .iter()
        .any(|kw| lower.contains(kw))
    {
        return Some(DomainLens::Maker);
    }
    if ["experiment", "hypothesis", "test with", "bet", "validate"]
        .iter()
        .any(|kw| lower.contains(kw))
    {
        return Some(DomainLens::Bet);
    }
    if ["email", "invoice", "budget", "meeting", "reply", "follow up", "schedule"]
        .iter()
        .any(|kw| lower.contains(kw))
    {
        return Some(DomainLens::Manager);
    }
    None
}

fn summarize_title(raw: &str) -> String {
    let first_line = raw.lines().next().unwrap_or(raw).trim();
    let mut chars = first_line.chars();
    let short: String = chars.by_ref().take(72).collect();
    if chars.next().is_some() {
        format!("{short}…")
    } else {
        short
    }
}
