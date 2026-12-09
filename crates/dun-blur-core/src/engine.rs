use jiff::Timestamp;
use thiserror::Error;
use turso::{Builder, Connection, Database, Value};

use crate::model::{
    BlockState, Bucket, DayMode, DeskSnapshot, DomainLens, EnergyLevel, Item, ItemStatus,
    NewItemInput, NodeKind, RawDump, TimelineBlock, TimelineKind, TriageState,
};
use crate::schema::SCHEMA_SQL;

#[derive(Debug, Error)]
pub enum CoreError {
    #[error("database error: {0}")]
    Db(#[from] turso::Error),
    #[error("invalid input: {0}")]
    InvalidInput(String),
    #[error("item not found: {0}")]
    NotFound(String),
}

pub type Result<T> = std::result::Result<T, CoreError>;

pub struct Engine {
    _db: Database,
    conn: Connection,
}

impl Engine {
    /// Open or create a `human.db` Turso database at `path` (or `":memory:"` for tests).
    pub async fn open(path: &str) -> Result<Self> {
        let db = Builder::new_local(path).build().await?;
        let conn = db.connect()?;
        conn.execute_batch(SCHEMA_SQL).await?;
        Ok(Self { _db: db, conn })
    }

    fn now_iso() -> String {
        Timestamp::now().to_string()
    }

    /// Frictionless `<50ms` capture appending raw text directly into `raw_dumps`.
    pub async fn capture_raw(&self, content: &str) -> Result<i64> {
        let trimmed = content.trim();
        if trimmed.is_empty() {
            return Err(CoreError::InvalidInput(
                "capture text cannot be empty".into(),
            ));
        }
        let now = Self::now_iso();
        self.conn
            .execute(
                "INSERT INTO raw_dumps (content, triage_state, created_at) VALUES (?1, 'UNTRIAGED', ?2)",
                (trimmed, now.as_str()),
            )
            .await?;
        let id = self.conn.last_insert_rowid();
        Ok(id)
    }

    /// Add a structured item into `items`.
    pub async fn add_item(&self, input: NewItemInput) -> Result<i64> {
        let trimmed = input.title.trim();
        if trimmed.is_empty() {
            return Err(CoreError::InvalidInput("item title cannot be empty".into()));
        }
        let now = Self::now_iso();
        let importance = input.importance.clamp(1, 3);
        let est_minutes = input.est_minutes.clamp(10, 480);
        let pinned_int: i64 = if input.pinned { 1 } else { 0 };
        let status = if input.waiting_on.as_deref().is_some_and(|w| !w.trim().is_empty()) {
            ItemStatus::WaitingOn
        } else {
            ItemStatus::Active
        };

        self.conn
            .execute(
                "INSERT INTO items (
                    title, bucket, domain_lens, node_kind, energy_req, importance,
                    pinned, status, waiting_on, riskiest_bet, breadcrumb, workspace_ref,
                    due_at, est_minutes, last_touched_at
                ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15)",
                vec![
                    Value::Text(trimmed.to_string()),
                    Value::Text(input.bucket.as_str().to_string()),
                    Value::Text(input.domain_lens.as_str().to_string()),
                    Value::Text(input.node_kind.as_str().to_string()),
                    Value::Text(input.energy_req.as_str().to_string()),
                    Value::Integer(importance as i64),
                    Value::Integer(pinned_int),
                    Value::Text(status.as_str().to_string()),
                    opt_text(input.waiting_on),
                    opt_text(input.riskiest_bet),
                    opt_text(input.breadcrumb),
                    opt_text(input.workspace_ref),
                    opt_text(input.due_at),
                    Value::Integer(est_minutes as i64),
                    Value::Text(now),
                ],
            )
            .await?;

        Ok(self.conn.last_insert_rowid())
    }

    /// Save a single-sentence breadcrumb when exiting Focus Mode.
    pub async fn save_breadcrumb(&self, item_id: i64, sentence: &str) -> Result<()> {
        let now = Self::now_iso();
        let trimmed = sentence.trim();
        let updated = self
            .conn
            .execute(
                "UPDATE items SET breadcrumb = ?1, last_touched_at = ?2 WHERE id = ?3",
                (trimmed, now.as_str(), item_id),
            )
            .await?;
        if updated == 0 {
            return Err(CoreError::NotFound(format!("item {item_id}")));
        }
        Ok(())
    }

    /// Mark an item as completed (`DONE`).
    pub async fn complete_item(&self, item_id: i64) -> Result<()> {
        let now = Self::now_iso();
        let updated = self
            .conn
            .execute(
                "UPDATE items SET status = 'DONE', last_touched_at = ?1 WHERE id = ?2",
                (now.as_str(), item_id),
            )
            .await?;
        if updated == 0 {
            return Err(CoreError::NotFound(format!("item {item_id}")));
        }
        Ok(())
    }

    /// Update an item's status (`ACTIVE`, `PARKED`, `WAITING_ON`, `DONE`) and refresh `last_touched_at`.
    pub async fn set_item_status(&self, item_id: i64, status: ItemStatus) -> Result<()> {
        let now = Self::now_iso();
        let updated = self
            .conn
            .execute(
                "UPDATE items SET status = ?1, last_touched_at = ?2 WHERE id = ?3",
                (status.as_str(), now.as_str(), item_id),
            )
            .await?;
        if updated == 0 {
            return Err(CoreError::NotFound(format!("item {item_id}")));
        }
        Ok(())
    }

    /// Update Day Mode for `date` (`YYYY-MM-DD`) and regenerate `DRAFT` fluid blocks.
    pub async fn set_day_mode(&self, date: &str, mode: DayMode) -> Result<()> {
        let (_, energy, completed) = self.load_daily_state(date).await?;
        self.save_daily_state(date, mode, energy, completed).await?;
        self.regenerate_draft_blocks(date, mode, energy).await?;
        Ok(())
    }

    /// Update Mental Energy for `date` (`YYYY-MM-DD`) and regenerate `DRAFT` fluid blocks.
    pub async fn set_energy(&self, date: &str, energy: EnergyLevel) -> Result<()> {
        let (mode, _, completed) = self.load_daily_state(date).await?;
        self.save_daily_state(date, mode, energy, completed).await?;
        self.regenerate_draft_blocks(date, mode, energy).await?;
        Ok(())
    }

    /// Commit the 30-second Morning Briefing ("Start Day").
    pub async fn complete_briefing(&self, date: &str) -> Result<()> {
        let (mode, energy, _) = self.load_daily_state(date).await?;
        self.save_daily_state(date, mode, energy, true).await?;
        Ok(())
    }

    /// Propose & Veto: accept a `DRAFT` fluid block (`DRAFT` -> `ACCEPTED`).
    pub async fn accept_fluid_block(&self, block_id: i64) -> Result<()> {
        let updated = self
            .conn
            .execute(
                "UPDATE fluid_blocks SET state = 'ACCEPTED' WHERE id = ?1",
                [block_id],
            )
            .await?;
        if updated == 0 {
            return Err(CoreError::NotFound(format!("fluid_block {block_id}")));
        }
        Ok(())
    }

    /// Propose & Veto: veto a `DRAFT` fluid block (`DRAFT` -> `VETOED`) and backfill if possible.
    pub async fn veto_fluid_block(&self, date: &str, block_id: i64) -> Result<()> {
        let updated = self
            .conn
            .execute(
                "UPDATE fluid_blocks SET state = 'VETOED' WHERE id = ?1",
                [block_id],
            )
            .await?;
        if updated == 0 {
            return Err(CoreError::NotFound(format!("fluid_block {block_id}")));
        }
        let (mode, energy, _) = self.load_daily_state(date).await?;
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
        let mut rows = self
            .conn
            .query("SELECT content FROM raw_dumps WHERE id = ?1", [dump_id])
            .await?;
        let Some(row) = rows.next().await? else {
            return Err(CoreError::NotFound(format!("raw_dump {dump_id}")));
        };
        let content: String = row.get(0)?;

        let linked_item = if new_state == TriageState::Action {
            let item_id = self
                .add_item(NewItemInput {
                    title: content,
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

        self.conn
            .execute(
                "UPDATE raw_dumps SET triage_state = ?1, linked_item = ?2 WHERE id = ?3",
                vec![
                    Value::Text(new_state.as_str().to_string()),
                    match linked_item {
                        Some(id) => Value::Integer(id),
                        None => Value::Null,
                    },
                    Value::Integer(dump_id),
                ],
            )
            .await?;

        Ok(linked_item)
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
        let now = Self::now_iso();
        self.conn
            .execute(
                "INSERT OR IGNORE INTO accounts (id, provider, label, default_bucket, enabled, updated_at)
                 VALUES (?1, 'OUTLOOK_ICS', ?1, ?2, 1, ?3)",
                (account_id, bucket.as_str(), now.as_str()),
            )
            .await?;
        self.conn
            .execute(
                "INSERT OR REPLACE INTO hard_anchors (id, account_id, bucket, title, start_at, end_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                (id, account_id, bucket.as_str(), title, start_at, end_at),
            )
            .await?;
        Ok(())
    }

    /// Load a realistic sample day (only if the DB has no items yet) so a fresh install can be explored immediately.
    pub async fn seed_sample_day(&self, date: &str) -> Result<bool> {
        let mut rows = self.conn.query("SELECT COUNT(*) FROM items", ()).await?;
        if let Some(row) = rows.next().await? {
            let count: i64 = row.get(0)?;
            if count > 0 {
                return Ok(false);
            }
        }

        // Two realistic calendar hard anchors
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

        // Representative MAKER, MANAGER, BET, and FAMILY items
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
        let (day_mode, energy_level, briefing_completed) = self.load_daily_state(date).await?;

        // Ensure proposed DRAFT fluid blocks exist for the date if we have active items and no blocks yet.
        self.ensure_initial_draft_blocks(date, day_mode, energy_level)
            .await?;

        let all_items = self.list_non_done_items(day_mode).await?;

        // Partition into on-duty active candidates vs vault/waiting/off-duty.
        let mut active_candidates: Vec<Item> = Vec::new();
        let mut vault_items: Vec<Item> = Vec::new();

        for item in all_items {
            let has_hard_deadline = item.due_at.as_deref().is_some_and(|d| d.starts_with(date));
            let on_duty = day_mode.is_bucket_on_duty(item.bucket);
            if item.status == ItemStatus::Active && (on_duty || has_hard_deadline) {
                active_candidates.push(item);
            } else {
                vault_items.push(item);
            }
        }

        // Rank by: Mental Energy match -> Long-Term Importance (3..1) -> Urgency (due_at) -> Pinned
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

        let timeline = self.load_timeline(date).await?;
        let untriaged = self.list_untriaged_dumps().await?;
        let total_raw_dumps = self.count_raw_dumps().await?;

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

    /// List all raw dumps (for Vault inspection or testing).
    pub async fn list_untriaged_dumps(&self) -> Result<Vec<RawDump>> {
        let mut rows = self
            .conn
            .query(
                "SELECT id, content, triage_state, linked_item, created_at
                 FROM raw_dumps
                 WHERE triage_state = 'UNTRIAGED'
                 ORDER BY id DESC",
                (),
            )
            .await?;
        let mut out = Vec::new();
        while let Some(row) = rows.next().await? {
            out.push(RawDump {
                id: row.get(0)?,
                content: row.get(1)?,
                triage_state: TriageState::from_db(&row.get::<String>(2)?),
                linked_item: row.get(3)?,
                created_at: row.get(4)?,
            });
        }
        Ok(out)
    }

    async fn count_raw_dumps(&self) -> Result<u32> {
        let mut rows = self
            .conn
            .query("SELECT COUNT(*) FROM raw_dumps WHERE triage_state = 'UNTRIAGED'", ())
            .await?;
        if let Some(row) = rows.next().await? {
            let count: i64 = row.get(0)?;
            return Ok(count.max(0) as u32);
        }
        Ok(0)
    }

    async fn load_daily_state(&self, date: &str) -> Result<(DayMode, EnergyLevel, bool)> {
        let mut rows = self
            .conn
            .query(
                "SELECT day_mode, energy_level, briefing_completed FROM daily_state WHERE date = ?1",
                [date],
            )
            .await?;
        if let Some(row) = rows.next().await? {
            let mode = DayMode::from_db(&row.get::<String>(0)?);
            let energy = EnergyLevel::from_db(&row.get::<String>(1)?);
            let completed: i64 = row.get(2)?;
            return Ok((mode, energy, completed != 0));
        }
        Ok((DayMode::WorkDay, EnergyLevel::Steady, false))
    }

    async fn save_daily_state(
        &self,
        date: &str,
        mode: DayMode,
        energy: EnergyLevel,
        completed: bool,
    ) -> Result<()> {
        let now = Self::now_iso();
        self.conn
            .execute(
                "INSERT OR REPLACE INTO daily_state (date, day_mode, energy_level, briefing_completed, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                (
                    date,
                    mode.as_str(),
                    energy.as_str(),
                    if completed { 1_i64 } else { 0_i64 },
                    now.as_str(),
                ),
            )
            .await?;
        Ok(())
    }

    async fn list_non_done_items(&self, day_mode: DayMode) -> Result<Vec<Item>> {
        let now = Timestamp::now();
        let mut rows = self
            .conn
            .query(
                "SELECT id, title, bucket, domain_lens, node_kind, energy_req, importance,
                        pinned, status, waiting_on, riskiest_bet, breadcrumb, workspace_ref,
                        due_at, est_minutes, last_touched_at
                 FROM items
                 WHERE status != 'DONE'
                 ORDER BY id ASC",
                (),
            )
            .await?;
        let mut out = Vec::new();
        while let Some(row) = rows.next().await? {
            let bucket = Bucket::from_db(&row.get::<String>(2)?);
            let domain_lens = DomainLens::from_db(&row.get::<String>(3)?);
            let node_kind = NodeKind::from_db(&row.get::<String>(4)?);
            let pinned = row.get::<i64>(7)? != 0;
            let status = ItemStatus::from_db(&row.get::<String>(8)?);
            let due_at: Option<String> = row.get(13)?;
            let last_touched_at: String = row.get(15)?;

            let freshness = compute_freshness(
                now,
                &last_touched_at,
                domain_lens,
                node_kind,
                pinned,
                due_at.is_some(),
                day_mode.is_bucket_on_duty(bucket),
            );

            out.push(Item {
                id: row.get(0)?,
                title: row.get(1)?,
                bucket,
                domain_lens,
                node_kind,
                energy_req: EnergyLevel::from_db(&row.get::<String>(5)?),
                importance: row.get::<i64>(6)? as i32,
                pinned,
                status,
                waiting_on: row.get(9)?,
                riskiest_bet: row.get(10)?,
                breadcrumb: row.get(11)?,
                workspace_ref: row.get(12)?,
                due_at,
                est_minutes: row.get::<i64>(14)? as i32,
                last_touched_at,
                freshness,
            });
        }
        Ok(out)
    }

    async fn ensure_initial_draft_blocks(
        &self,
        date: &str,
        mode: DayMode,
        energy: EnergyLevel,
    ) -> Result<()> {
        let prefix = format!("{date}T%");
        let mut rows = self
            .conn
            .query(
                "SELECT COUNT(*) FROM fluid_blocks WHERE start_at LIKE ?1",
                [prefix.as_str()],
            )
            .await?;
        if let Some(row) = rows.next().await? {
            let count: i64 = row.get(0)?;
            if count > 0 {
                return Ok(());
            }
        }
        self.regenerate_draft_blocks(date, mode, energy).await
    }

    /// Clear remaining `DRAFT` blocks for `date`, find open gaps around `hard_anchors` & `ACCEPTED` blocks,
    /// and pour up to 3 top-ranked non-vetoed items into gaps as `DRAFT` `fluid_blocks`.
    async fn regenerate_draft_blocks(
        &self,
        date: &str,
        mode: DayMode,
        energy: EnergyLevel,
    ) -> Result<()> {
        let prefix = format!("{date}T%");
        self.conn
            .execute(
                "DELETE FROM fluid_blocks WHERE start_at LIKE ?1 AND state = 'DRAFT'",
                [prefix.as_str()],
            )
            .await?;

        // Collect already-scheduled or vetoed item IDs for today
        let mut used_ids = Vec::new();
        let mut busy_intervals: Vec<(i32, i32)> = Vec::new();
        let mut rows = self
            .conn
            .query(
                "SELECT item_id, start_at, end_at, state FROM fluid_blocks WHERE start_at LIKE ?1",
                [prefix.as_str()],
            )
            .await?;
        while let Some(row) = rows.next().await? {
            let item_id: i64 = row.get(0)?;
            let start_at: String = row.get(1)?;
            let end_at: String = row.get(2)?;
            let state = BlockState::from_db(&row.get::<String>(3)?);
            used_ids.push(item_id);
            if state == BlockState::Accepted {
                if let (Some(s), Some(e)) = (parse_hhmm_minutes(&start_at), parse_hhmm_minutes(&end_at)) {
                    busy_intervals.push((s, e));
                }
            }
        }

        // Add hard_anchors as busy intervals
        let mut anchor_rows = self
            .conn
            .query(
                "SELECT start_at, end_at FROM hard_anchors WHERE start_at LIKE ?1",
                [prefix.as_str()],
            )
            .await?;
        while let Some(row) = anchor_rows.next().await? {
            let start_at: String = row.get(0)?;
            let end_at: String = row.get(1)?;
            if let (Some(s), Some(e)) = (parse_hhmm_minutes(&start_at), parse_hhmm_minutes(&end_at)) {
                busy_intervals.push((s, e));
            }
        }

        let gaps = compute_open_gaps(9 * 60, 18 * 60, &mut busy_intervals);

        let mut candidates: Vec<Item> = self
            .list_non_done_items(mode)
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

        let mut remaining_gaps = gaps;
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
                self.conn
                    .execute(
                        "INSERT INTO fluid_blocks (item_id, start_at, end_at, state)
                         VALUES (?1, ?2, ?3, 'DRAFT')",
                        (item.id, start_str.as_str(), end_str.as_str()),
                    )
                    .await?;
                // Leave a 15-minute breathing buffer after a fluid block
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

    async fn load_timeline(&self, date: &str) -> Result<Vec<TimelineBlock>> {
        let prefix = format!("{date}T%");
        let mut blocks = Vec::new();

        let mut anchors = self
            .conn
            .query(
                "SELECT id, bucket, title, start_at, end_at
                 FROM hard_anchors
                 WHERE start_at LIKE ?1
                 ORDER BY start_at ASC",
                [prefix.as_str()],
            )
            .await?;
        while let Some(row) = anchors.next().await? {
            blocks.push(TimelineBlock {
                id: row.get(0)?,
                fluid_block_id: None,
                item_id: None,
                bucket: Bucket::from_db(&row.get::<String>(1)?),
                title: row.get(2)?,
                domain_lens: None,
                start_at: row.get(3)?,
                end_at: row.get(4)?,
                kind: TimelineKind::HardAnchor,
            });
        }

        let mut fluids = self
            .conn
            .query(
                "SELECT fb.id, fb.item_id, fb.start_at, fb.end_at, fb.state,
                        i.title, i.bucket, i.domain_lens
                 FROM fluid_blocks fb
                 JOIN items i ON i.id = fb.item_id
                 WHERE fb.start_at LIKE ?1 AND fb.state != 'VETOED'
                 ORDER BY fb.start_at ASC",
                [prefix.as_str()],
            )
            .await?;
        while let Some(row) = fluids.next().await? {
            let fb_id: i64 = row.get(0)?;
            let item_id: i64 = row.get(1)?;
            let state = BlockState::from_db(&row.get::<String>(4)?);
            let kind = match state {
                BlockState::Accepted => TimelineKind::FluidAccepted,
                _ => TimelineKind::FluidDraft,
            };
            blocks.push(TimelineBlock {
                id: format!("fluid-{fb_id}"),
                fluid_block_id: Some(fb_id),
                item_id: Some(item_id),
                start_at: row.get(2)?,
                end_at: row.get(3)?,
                title: row.get(5)?,
                bucket: Bucket::from_db(&row.get::<String>(6)?),
                domain_lens: Some(DomainLens::from_db(&row.get::<String>(7)?)),
                kind,
            });
        }

        blocks.sort_by(|a, b| a.start_at.cmp(&b.start_at));
        Ok(blocks)
    }
}

fn opt_text(v: Option<String>) -> Value {
    match v.map(|s| s.trim().to_string()).filter(|s| !s.is_empty()) {
        Some(s) => Value::Text(s),
        None => Value::Null,
    }
}

/// Natural Neglect Decay visual contrast factor:
/// - `EVIDENCE` nodes and `pinned` items never decay (1.0).
/// - Off-duty buckets freeze decay (1.0).
/// - `BET` lens decays faster (7-day half-fade) than `MAKER`/`MANAGER` (14-day fade).
fn compute_freshness(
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

/// Ranking hierarchy:
/// 1. Mental Energy compatibility (exact match best, lower req okay, higher req penalized)
/// 2. Long-Term Importance (3 -> 2 -> 1)
/// 3. Urgency (has due_at today/soonest)
/// 4. Pinned tie-breaker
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
