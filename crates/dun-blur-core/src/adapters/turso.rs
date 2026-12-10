use turso::{Builder, Connection, Database, Value};

use crate::error::{CoreError, Result};
use crate::model::{
    BlockState, Bucket, DayMode, DomainLens, EnergyLevel, FluidBlock, HardAnchor, ItemStatus,
    LifecycleState, NewItemInput, NodeKind, RawDump, StoredItem, TriageState,
};
use crate::ports::Storage;
use crate::schema::{LIFECYCLE_MIGRATIONS, SCHEMA_SQL};

fn map_err(e: turso::Error) -> CoreError {
    CoreError::Storage(e.to_string())
}

/// Native Turso / SQLite `Storage` adapter for Linux, Android, and iOS.
pub struct TursoStorage {
    _db: Database,
    conn: Connection,
}

impl TursoStorage {
    pub async fn open(path: &str) -> Result<Self> {
        let db = Builder::new_local(path).build().await.map_err(map_err)?;
        let conn = db.connect().map_err(map_err)?;
        conn.execute_batch(SCHEMA_SQL).await.map_err(map_err)?;
        // Apply additive lifecycle column migrations idempotently for pre-existing DBs.
        for sql in LIFECYCLE_MIGRATIONS {
            let _ = conn.execute(sql, ()).await;
        }
        Ok(Self { _db: db, conn })
    }
}

fn row_to_stored_item(row: &turso::Row) -> Result<StoredItem> {
    let last_touched: String = row.get(15).map_err(map_err)?;
    let created_raw: String = row.get(17).map_err(map_err)?;
    let created_at = if created_raw.is_empty() {
        last_touched.clone()
    } else {
        created_raw
    };
    Ok(StoredItem {
        id: row.get(0).map_err(map_err)?,
        title: row.get(1).map_err(map_err)?,
        bucket: Bucket::from_db(&row.get::<String>(2).map_err(map_err)?),
        domain_lens: DomainLens::from_db(&row.get::<String>(3).map_err(map_err)?),
        node_kind: NodeKind::from_db(&row.get::<String>(4).map_err(map_err)?),
        energy_req: EnergyLevel::from_db(&row.get::<String>(5).map_err(map_err)?),
        importance: row.get::<i64>(6).map_err(map_err)? as i32,
        pinned: row.get::<i64>(7).map_err(map_err)? != 0,
        status: ItemStatus::from_db(&row.get::<String>(8).map_err(map_err)?),
        waiting_on: row.get(9).map_err(map_err)?,
        riskiest_bet: row.get(10).map_err(map_err)?,
        breadcrumb: row.get(11).map_err(map_err)?,
        workspace_ref: row.get(12).map_err(map_err)?,
        due_at: row.get(13).map_err(map_err)?,
        est_minutes: row.get::<i64>(14).map_err(map_err)? as i32,
        last_touched_at: last_touched,
        lifecycle_state: LifecycleState::from_db(&row.get::<String>(16).map_err(map_err)?),
        created_at,
        approved_at: row.get(18).map_err(map_err)?,
        expires_at: row.get(19).map_err(map_err)?,
        deleted_at: row.get(20).map_err(map_err)?,
        parent_id: row.get(21).map_err(map_err)?,
        aliases: parse_aliases(&row.get::<String>(22).unwrap_or_default()),
    })
}

const ITEM_SELECT_COLS: &str = "id, title, bucket, domain_lens, node_kind, energy_req, importance,
    pinned, status, waiting_on, riskiest_bet, breadcrumb, workspace_ref,
    due_at, est_minutes, last_touched_at, lifecycle_state, created_at,
    approved_at, expires_at, deleted_at, parent_id, aliases";

#[async_trait::async_trait]
impl Storage for TursoStorage {
    async fn insert_raw_dump(&self, content: &str, created_at: &str) -> Result<i64> {
        self.conn
            .execute(
                "INSERT INTO raw_dumps (content, triage_state, created_at) VALUES (?1, 'UNTRIAGED', ?2)",
                (content, created_at),
            )
            .await
            .map_err(map_err)?;
        Ok(self.conn.last_insert_rowid())
    }

    async fn list_untriaged_dumps(&self) -> Result<Vec<RawDump>> {
        let mut rows = self
            .conn
            .query(
                "SELECT id, content, triage_state, linked_item, created_at
                 FROM raw_dumps
                 WHERE triage_state = 'UNTRIAGED'
                 ORDER BY id DESC",
                (),
            )
            .await
            .map_err(map_err)?;
        let mut out = Vec::new();
        while let Some(row) = rows.next().await.map_err(map_err)? {
            out.push(RawDump {
                id: row.get(0).map_err(map_err)?,
                content: row.get(1).map_err(map_err)?,
                triage_state: TriageState::from_db(&row.get::<String>(2).map_err(map_err)?),
                linked_item: row.get(3).map_err(map_err)?,
                created_at: row.get(4).map_err(map_err)?,
            });
        }
        Ok(out)
    }

    async fn count_untriaged_dumps(&self) -> Result<u32> {
        let mut rows = self
            .conn
            .query(
                "SELECT COUNT(*) FROM raw_dumps WHERE triage_state = 'UNTRIAGED'",
                (),
            )
            .await
            .map_err(map_err)?;
        if let Some(row) = rows.next().await.map_err(map_err)? {
            let count: i64 = row.get(0).map_err(map_err)?;
            return Ok(count.max(0) as u32);
        }
        Ok(0)
    }

    async fn get_raw_dump(&self, dump_id: i64) -> Result<Option<RawDump>> {
        let mut rows = self
            .conn
            .query(
                "SELECT id, content, triage_state, linked_item, created_at FROM raw_dumps WHERE id = ?1",
                [dump_id],
            )
            .await
            .map_err(map_err)?;
        let Some(row) = rows.next().await.map_err(map_err)? else {
            return Ok(None);
        };
        Ok(Some(RawDump {
            id: row.get(0).map_err(map_err)?,
            content: row.get(1).map_err(map_err)?,
            triage_state: TriageState::from_db(&row.get::<String>(2).map_err(map_err)?),
            linked_item: row.get(3).map_err(map_err)?,
            created_at: row.get(4).map_err(map_err)?,
        }))
    }

    async fn update_raw_dump_triage(
        &self,
        dump_id: i64,
        state: TriageState,
        linked_item: Option<i64>,
    ) -> Result<()> {
        self.conn
            .execute(
                "UPDATE raw_dumps SET triage_state = ?1, linked_item = ?2 WHERE id = ?3",
                vec![
                    Value::Text(state.as_str().to_string()),
                    match linked_item {
                        Some(id) => Value::Integer(id),
                        None => Value::Null,
                    },
                    Value::Integer(dump_id),
                ],
            )
            .await
            .map_err(map_err)?;
        Ok(())
    }

    async fn insert_item_with_lifecycle(
        &self,
        input: &NewItemInput,
        status: ItemStatus,
        lifecycle_state: LifecycleState,
        created_at: &str,
        approved_at: Option<&str>,
        expires_at: Option<&str>,
    ) -> Result<i64> {
        let importance = input.importance.clamp(1, 3);
        let est_minutes = input.est_minutes.clamp(10, 480);
        let pinned_int: i64 = if input.pinned { 1 } else { 0 };
        self.conn
            .execute(
                "INSERT INTO items (
                    title, bucket, domain_lens, node_kind, energy_req, importance,
                    pinned, status, waiting_on, riskiest_bet, breadcrumb, workspace_ref,
                    due_at, est_minutes, last_touched_at, lifecycle_state, created_at,
                    approved_at, expires_at, deleted_at
                ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19, NULL)",
                vec![
                    Value::Text(input.title.trim().to_string()),
                    Value::Text(input.bucket.as_str().to_string()),
                    Value::Text(input.domain_lens.as_str().to_string()),
                    Value::Text(input.node_kind.as_str().to_string()),
                    Value::Text(input.energy_req.as_str().to_string()),
                    Value::Integer(importance as i64),
                    Value::Integer(pinned_int),
                    Value::Text(status.as_str().to_string()),
                    opt_text(&input.waiting_on),
                    opt_text(&input.riskiest_bet),
                    opt_text(&input.breadcrumb),
                    opt_text(&input.workspace_ref),
                    opt_text(&input.due_at),
                    Value::Integer(est_minutes as i64),
                    Value::Text(created_at.to_string()),
                    Value::Text(lifecycle_state.as_str().to_string()),
                    Value::Text(created_at.to_string()),
                    opt_str(approved_at),
                    opt_str(expires_at),
                ],
            )
            .await
            .map_err(map_err)?;
        Ok(self.conn.last_insert_rowid())
    }

    async fn count_items(&self) -> Result<i64> {
        let mut rows = self
            .conn
            .query(
                "SELECT COUNT(*) FROM items WHERE lifecycle_state != 'RECYCLE_BIN'",
                (),
            )
            .await
            .map_err(map_err)?;
        if let Some(row) = rows.next().await.map_err(map_err)? {
            return row.get(0).map_err(map_err);
        }
        Ok(0)
    }

    async fn get_item(&self, item_id: i64) -> Result<Option<StoredItem>> {
        let sql = format!("SELECT {ITEM_SELECT_COLS} FROM items WHERE id = ?1");
        let mut rows = self.conn.query(&sql, [item_id]).await.map_err(map_err)?;
        let Some(row) = rows.next().await.map_err(map_err)? else {
            return Ok(None);
        };
        Ok(Some(row_to_stored_item(&row)?))
    }

    async fn list_non_done_items(&self) -> Result<Vec<StoredItem>> {
        let sql = format!(
            "SELECT {ITEM_SELECT_COLS} FROM items WHERE status != 'DONE' AND lifecycle_state != 'RECYCLE_BIN' ORDER BY id ASC"
        );
        let mut rows = self.conn.query(&sql, ()).await.map_err(map_err)?;
        let mut out = Vec::new();
        while let Some(row) = rows.next().await.map_err(map_err)? {
            out.push(row_to_stored_item(&row)?);
        }
        Ok(out)
    }

    async fn list_all_items(&self) -> Result<Vec<StoredItem>> {
        let sql = format!("SELECT {ITEM_SELECT_COLS} FROM items ORDER BY id ASC");
        let mut rows = self.conn.query(&sql, ()).await.map_err(map_err)?;
        let mut out = Vec::new();
        while let Some(row) = rows.next().await.map_err(map_err)? {
            out.push(row_to_stored_item(&row)?);
        }
        Ok(out)
    }

    async fn update_item_breadcrumb(
        &self,
        item_id: i64,
        breadcrumb: &str,
        touched_at: &str,
    ) -> Result<bool> {
        let updated = self
            .conn
            .execute(
                "UPDATE items SET breadcrumb = ?1, last_touched_at = ?2 WHERE id = ?3",
                (breadcrumb, touched_at, item_id),
            )
            .await
            .map_err(map_err)?;
        Ok(updated > 0)
    }

    async fn update_item_status(
        &self,
        item_id: i64,
        status: ItemStatus,
        touched_at: &str,
    ) -> Result<bool> {
        let updated = self
            .conn
            .execute(
                "UPDATE items SET status = ?1, last_touched_at = ?2 WHERE id = ?3",
                (status.as_str(), touched_at, item_id),
            )
            .await
            .map_err(map_err)?;
        Ok(updated > 0)
    }

    async fn update_item_lifecycle(
        &self,
        item_id: i64,
        lifecycle_state: LifecycleState,
        approved_at: Option<&str>,
        expires_at: Option<&str>,
        deleted_at: Option<&str>,
        touched_at: &str,
    ) -> Result<bool> {
        let updated = self
            .conn
            .execute(
                "UPDATE items
                 SET lifecycle_state = ?1, approved_at = ?2, expires_at = ?3, deleted_at = ?4, last_touched_at = ?5
                 WHERE id = ?6",
                vec![
                    Value::Text(lifecycle_state.as_str().to_string()),
                    opt_str(approved_at),
                    opt_str(expires_at),
                    opt_str(deleted_at),
                    Value::Text(touched_at.to_string()),
                    Value::Integer(item_id),
                ],
            )
            .await
            .map_err(map_err)?;
        Ok(updated > 0)
    }

    async fn update_item_title_and_note(
        &self,
        item_id: i64,
        title: &str,
        note: &str,
        touched_at: &str,
    ) -> Result<bool> {
        let note_val = if note.trim().is_empty() {
            Value::Null
        } else {
            Value::Text(note.to_string())
        };
        let updated = self
            .conn
            .execute(
                "UPDATE items SET title = ?1, breadcrumb = ?2, last_touched_at = ?3 WHERE id = ?4",
                vec![
                    Value::Text(title.trim().to_string()),
                    note_val,
                    Value::Text(touched_at.to_string()),
                    Value::Integer(item_id),
                ],
            )
            .await
            .map_err(map_err)?;
        Ok(updated > 0)
    }

    async fn update_item_parent(
        &self,
        item_id: i64,
        parent_id: Option<i64>,
        touched_at: &str,
    ) -> Result<bool> {
        let updated = self
            .conn
            .execute(
                "UPDATE items SET parent_id = ?1, last_touched_at = ?2 WHERE id = ?3",
                vec![
                    match parent_id {
                        Some(pid) => Value::Integer(pid),
                        None => Value::Null,
                    },
                    Value::Text(touched_at.to_string()),
                    Value::Integer(item_id),
                ],
            )
            .await
            .map_err(map_err)?;
        Ok(updated > 0)
    }

    async fn update_item_aliases(
        &self,
        item_id: i64,
        aliases: &[String],
        touched_at: &str,
    ) -> Result<bool> {
        let encoded = encode_aliases(aliases);
        let updated = self
            .conn
            .execute(
                "UPDATE items SET aliases = ?1, last_touched_at = ?2 WHERE id = ?3",
                (encoded.as_str(), touched_at, item_id),
            )
            .await
            .map_err(map_err)?;
        Ok(updated > 0)
    }

    async fn update_item_pinned(
        &self,
        item_id: i64,
        pinned: bool,
        touched_at: &str,
    ) -> Result<bool> {
        let pinned_int: i64 = if pinned { 1 } else { 0 };
        let updated = self
            .conn
            .execute(
                "UPDATE items SET pinned = ?1, last_touched_at = ?2 WHERE id = ?3",
                (pinned_int, touched_at, item_id),
            )
            .await
            .map_err(map_err)?;
        Ok(updated > 0)
    }

    async fn hard_delete_items(&self, item_ids: &[i64]) -> Result<u64> {
        let mut deleted = 0u64;
        for &id in item_ids {
            self.conn
                .execute("UPDATE items SET parent_id = NULL WHERE parent_id = ?1", [id])
                .await
                .map_err(map_err)?;
            self.conn
                .execute("DELETE FROM fluid_blocks WHERE item_id = ?1", [id])
                .await
                .map_err(map_err)?;
            self.conn
                .execute("UPDATE raw_dumps SET linked_item = NULL WHERE linked_item = ?1", [id])
                .await
                .map_err(map_err)?;
            deleted += self
                .conn
                .execute("DELETE FROM items WHERE id = ?1", [id])
                .await
                .map_err(map_err)?;
        }
        Ok(deleted)
    }

    async fn load_daily_state(&self, date: &str) -> Result<(DayMode, EnergyLevel, bool)> {
        let mut rows = self
            .conn
            .query(
                "SELECT day_mode, energy_level, briefing_completed FROM daily_state WHERE date = ?1",
                [date],
            )
            .await
            .map_err(map_err)?;
        if let Some(row) = rows.next().await.map_err(map_err)? {
            let mode = DayMode::from_db(&row.get::<String>(0).map_err(map_err)?);
            let energy = EnergyLevel::from_db(&row.get::<String>(1).map_err(map_err)?);
            let completed: i64 = row.get(2).map_err(map_err)?;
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
        updated_at: &str,
    ) -> Result<()> {
        self.conn
            .execute(
                "INSERT OR REPLACE INTO daily_state (date, day_mode, energy_level, briefing_completed, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                (
                    date,
                    mode.as_str(),
                    energy.as_str(),
                    if completed { 1_i64 } else { 0_i64 },
                    updated_at,
                ),
            )
            .await
            .map_err(map_err)?;
        Ok(())
    }

    async fn upsert_hard_anchor(&self, anchor: &HardAnchor, updated_at: &str) -> Result<()> {
        self.conn
            .execute(
                "INSERT OR IGNORE INTO accounts (id, provider, label, default_bucket, enabled, updated_at)
                 VALUES (?1, 'OUTLOOK_ICS', ?1, ?2, 1, ?3)",
                (
                    anchor.account_id.as_str(),
                    anchor.bucket.as_str(),
                    updated_at,
                ),
            )
            .await
            .map_err(map_err)?;
        self.conn
            .execute(
                "INSERT OR REPLACE INTO hard_anchors (id, account_id, bucket, title, start_at, end_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                (
                    anchor.id.as_str(),
                    anchor.account_id.as_str(),
                    anchor.bucket.as_str(),
                    anchor.title.as_str(),
                    anchor.start_at.as_str(),
                    anchor.end_at.as_str(),
                ),
            )
            .await
            .map_err(map_err)?;
        Ok(())
    }

    async fn list_hard_anchors(&self, date: &str) -> Result<Vec<HardAnchor>> {
        let prefix = format!("{date}T%");
        let mut rows = self
            .conn
            .query(
                "SELECT id, account_id, bucket, title, start_at, end_at
                 FROM hard_anchors
                 WHERE start_at LIKE ?1
                 ORDER BY start_at ASC",
                [prefix.as_str()],
            )
            .await
            .map_err(map_err)?;
        let mut out = Vec::new();
        while let Some(row) = rows.next().await.map_err(map_err)? {
            out.push(HardAnchor {
                id: row.get(0).map_err(map_err)?,
                account_id: row.get(1).map_err(map_err)?,
                bucket: Bucket::from_db(&row.get::<String>(2).map_err(map_err)?),
                title: row.get(3).map_err(map_err)?,
                start_at: row.get(4).map_err(map_err)?,
                end_at: row.get(5).map_err(map_err)?,
            });
        }
        Ok(out)
    }

    async fn count_fluid_blocks(&self, date: &str) -> Result<i64> {
        let prefix = format!("{date}T%");
        let mut rows = self
            .conn
            .query(
                "SELECT COUNT(*) FROM fluid_blocks WHERE start_at LIKE ?1",
                [prefix.as_str()],
            )
            .await
            .map_err(map_err)?;
        if let Some(row) = rows.next().await.map_err(map_err)? {
            return row.get(0).map_err(map_err);
        }
        Ok(0)
    }

    async fn delete_draft_fluid_blocks(&self, date: &str) -> Result<()> {
        let prefix = format!("{date}T%");
        self.conn
            .execute(
                "DELETE FROM fluid_blocks WHERE start_at LIKE ?1 AND state = 'DRAFT'",
                [prefix.as_str()],
            )
            .await
            .map_err(map_err)?;
        Ok(())
    }

    async fn list_fluid_blocks(&self, date: &str) -> Result<Vec<FluidBlock>> {
        let prefix = format!("{date}T%");
        let mut rows = self
            .conn
            .query(
                "SELECT id, item_id, start_at, end_at, state
                 FROM fluid_blocks
                 WHERE start_at LIKE ?1
                 ORDER BY start_at ASC",
                [prefix.as_str()],
            )
            .await
            .map_err(map_err)?;
        let mut out = Vec::new();
        while let Some(row) = rows.next().await.map_err(map_err)? {
            out.push(FluidBlock {
                id: row.get(0).map_err(map_err)?,
                item_id: row.get(1).map_err(map_err)?,
                start_at: row.get(2).map_err(map_err)?,
                end_at: row.get(3).map_err(map_err)?,
                state: BlockState::from_db(&row.get::<String>(4).map_err(map_err)?),
            });
        }
        Ok(out)
    }

    async fn insert_fluid_block(
        &self,
        item_id: i64,
        start_at: &str,
        end_at: &str,
        state: BlockState,
    ) -> Result<i64> {
        self.conn
            .execute(
                "INSERT INTO fluid_blocks (item_id, start_at, end_at, state)
                 VALUES (?1, ?2, ?3, ?4)",
                (item_id, start_at, end_at, state.as_str()),
            )
            .await
            .map_err(map_err)?;
        Ok(self.conn.last_insert_rowid())
    }

    async fn update_fluid_block_state(&self, block_id: i64, state: BlockState) -> Result<bool> {
        let updated = self
            .conn
            .execute(
                "UPDATE fluid_blocks SET state = ?1 WHERE id = ?2",
                (state.as_str(), block_id),
            )
            .await
            .map_err(map_err)?;
        Ok(updated > 0)
    }
}

fn opt_text(v: &Option<String>) -> Value {
    match v
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned)
    {
        Some(s) => Value::Text(s),
        None => Value::Null,
    }
}

fn opt_str(v: Option<&str>) -> Value {
    match v.map(str::trim).filter(|s| !s.is_empty()) {
        Some(s) => Value::Text(s.to_string()),
        None => Value::Null,
    }
}

fn parse_aliases(raw: &str) -> Vec<String> {
    raw.lines()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned)
        .collect()
}

fn encode_aliases(aliases: &[String]) -> String {
    aliases
        .iter()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}
