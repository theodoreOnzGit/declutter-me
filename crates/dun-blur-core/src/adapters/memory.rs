use std::collections::HashMap;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};

use crate::error::{CoreError, Result};
use crate::model::{
    BlockState, DayMode, EnergyLevel, FluidBlock, HardAnchor, ItemStatus, LifecycleState,
    NewItemInput, RawDump, StoredItem, TriageState,
};
use crate::ports::Storage;

/// Serializable snapshot of `InMemoryStorage` used for Web IndexedDB persistence (`dun-blur-wasm`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MemorySnapshot {
    pub next_dump_id: i64,
    pub next_item_id: i64,
    pub next_block_id: i64,
    pub raw_dumps: Vec<RawDump>,
    pub items: Vec<StoredItem>,
    pub daily_states: HashMap<String, (DayMode, EnergyLevel, bool)>,
    pub hard_anchors: HashMap<String, HardAnchor>,
    pub fluid_blocks: Vec<FluidBlock>,
}

/// Platform-agnostic in-memory `Storage` adapter for unit tests, CLI mocks, and Wasm persistence.
#[derive(Default)]
pub struct InMemoryStorage {
    state: Mutex<MemorySnapshot>,
}

impl InMemoryStorage {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn export_snapshot(&self) -> Result<MemorySnapshot> {
        Ok(self.lock()?.clone())
    }

    pub fn load_snapshot(&self, snapshot: MemorySnapshot) -> Result<()> {
        *self.lock()? = snapshot;
        Ok(())
    }

    fn lock(&self) -> Result<std::sync::MutexGuard<'_, MemorySnapshot>> {
        self.state
            .lock()
            .map_err(|_| CoreError::Storage("in-memory storage lock poisoned".into()))
    }
}

#[cfg_attr(target_arch = "wasm32", async_trait::async_trait(?Send))]
#[cfg_attr(not(target_arch = "wasm32"), async_trait::async_trait)]
impl Storage for InMemoryStorage {
    async fn insert_raw_dump(&self, content: &str, created_at: &str) -> Result<i64> {
        let mut s = self.lock()?;
        s.next_dump_id += 1;
        let id = s.next_dump_id;
        s.raw_dumps.push(RawDump {
            id,
            content: content.to_string(),
            triage_state: TriageState::Untriaged,
            linked_item: None,
            created_at: created_at.to_string(),
        });
        Ok(id)
    }

    async fn list_untriaged_dumps(&self) -> Result<Vec<RawDump>> {
        let s = self.lock()?;
        let mut out: Vec<RawDump> = s
            .raw_dumps
            .iter()
            .filter(|d| d.triage_state == TriageState::Untriaged)
            .cloned()
            .collect();
        out.sort_by(|a, b| b.id.cmp(&a.id));
        Ok(out)
    }

    async fn count_untriaged_dumps(&self) -> Result<u32> {
        let s = self.lock()?;
        let count = s
            .raw_dumps
            .iter()
            .filter(|d| d.triage_state == TriageState::Untriaged)
            .count();
        Ok(count as u32)
    }

    async fn get_raw_dump(&self, dump_id: i64) -> Result<Option<RawDump>> {
        let s = self.lock()?;
        Ok(s.raw_dumps.iter().find(|d| d.id == dump_id).cloned())
    }

    async fn update_raw_dump_triage(
        &self,
        dump_id: i64,
        state: TriageState,
        linked_item: Option<i64>,
    ) -> Result<()> {
        let mut s = self.lock()?;
        if let Some(dump) = s.raw_dumps.iter_mut().find(|d| d.id == dump_id) {
            dump.triage_state = state;
            dump.linked_item = linked_item;
        }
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
        let mut s = self.lock()?;
        s.next_item_id += 1;
        let id = s.next_item_id;
        s.items.push(StoredItem {
            id,
            title: input.title.trim().to_string(),
            bucket: input.bucket,
            domain_lens: input.domain_lens,
            node_kind: input.node_kind,
            energy_req: input.energy_req,
            importance: input.importance.clamp(1, 3),
            pinned: input.pinned,
            status,
            waiting_on: clean_opt(&input.waiting_on),
            riskiest_bet: clean_opt(&input.riskiest_bet),
            breadcrumb: clean_opt(&input.breadcrumb),
            workspace_ref: clean_opt(&input.workspace_ref),
            due_at: clean_opt(&input.due_at),
            est_minutes: input.est_minutes.clamp(10, 480),
            last_touched_at: created_at.to_string(),
            lifecycle_state,
            created_at: created_at.to_string(),
            approved_at: approved_at.map(ToOwned::to_owned),
            expires_at: expires_at.map(ToOwned::to_owned),
            deleted_at: None,
            parent_id: None,
            aliases: Vec::new(),
        });
        Ok(id)
    }

    async fn count_items(&self) -> Result<i64> {
        let s = self.lock()?;
        Ok(s.items
            .iter()
            .filter(|i| i.lifecycle_state != LifecycleState::RecycleBin)
            .count() as i64)
    }

    async fn get_item(&self, item_id: i64) -> Result<Option<StoredItem>> {
        let s = self.lock()?;
        Ok(s.items.iter().find(|i| i.id == item_id).cloned())
    }

    async fn list_non_done_items(&self) -> Result<Vec<StoredItem>> {
        let s = self.lock()?;
        Ok(s.items
            .iter()
            .filter(|i| i.status != ItemStatus::Done && i.lifecycle_state != LifecycleState::RecycleBin)
            .cloned()
            .collect())
    }

    async fn list_all_items(&self) -> Result<Vec<StoredItem>> {
        let s = self.lock()?;
        Ok(s.items.clone())
    }

    async fn update_item_breadcrumb(
        &self,
        item_id: i64,
        breadcrumb: &str,
        touched_at: &str,
    ) -> Result<bool> {
        let mut s = self.lock()?;
        if let Some(item) = s.items.iter_mut().find(|i| i.id == item_id) {
            item.breadcrumb = Some(breadcrumb.to_string());
            item.last_touched_at = touched_at.to_string();
            return Ok(true);
        }
        Ok(false)
    }

    async fn update_item_status(
        &self,
        item_id: i64,
        status: ItemStatus,
        touched_at: &str,
    ) -> Result<bool> {
        let mut s = self.lock()?;
        if let Some(item) = s.items.iter_mut().find(|i| i.id == item_id) {
            item.status = status;
            item.last_touched_at = touched_at.to_string();
            return Ok(true);
        }
        Ok(false)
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
        let mut s = self.lock()?;
        if let Some(item) = s.items.iter_mut().find(|i| i.id == item_id) {
            item.lifecycle_state = lifecycle_state;
            item.approved_at = approved_at.map(ToOwned::to_owned);
            item.expires_at = expires_at.map(ToOwned::to_owned);
            item.deleted_at = deleted_at.map(ToOwned::to_owned);
            item.last_touched_at = touched_at.to_string();
            return Ok(true);
        }
        Ok(false)
    }

    async fn update_item_title_and_note(
        &self,
        item_id: i64,
        title: &str,
        note: &str,
        touched_at: &str,
    ) -> Result<bool> {
        let mut s = self.lock()?;
        if let Some(item) = s.items.iter_mut().find(|i| i.id == item_id) {
            item.title = title.trim().to_string();
            item.breadcrumb = if note.trim().is_empty() {
                None
            } else {
                Some(note.to_string())
            };
            item.last_touched_at = touched_at.to_string();
            return Ok(true);
        }
        Ok(false)
    }

    async fn update_item_parent(
        &self,
        item_id: i64,
        parent_id: Option<i64>,
        touched_at: &str,
    ) -> Result<bool> {
        let mut s = self.lock()?;
        if let Some(item) = s.items.iter_mut().find(|i| i.id == item_id) {
            item.parent_id = parent_id;
            item.last_touched_at = touched_at.to_string();
            return Ok(true);
        }
        Ok(false)
    }

    async fn update_item_aliases(
        &self,
        item_id: i64,
        aliases: &[String],
        touched_at: &str,
    ) -> Result<bool> {
        let mut s = self.lock()?;
        if let Some(item) = s.items.iter_mut().find(|i| i.id == item_id) {
            item.aliases = aliases
                .iter()
                .map(|a| a.trim().to_string())
                .filter(|a| !a.is_empty())
                .collect();
            item.last_touched_at = touched_at.to_string();
            return Ok(true);
        }
        Ok(false)
    }

    async fn update_item_pinned(
        &self,
        item_id: i64,
        pinned: bool,
        touched_at: &str,
    ) -> Result<bool> {
        let mut s = self.lock()?;
        if let Some(item) = s.items.iter_mut().find(|i| i.id == item_id) {
            item.pinned = pinned;
            item.last_touched_at = touched_at.to_string();
            return Ok(true);
        }
        Ok(false)
    }

    async fn hard_delete_items(&self, item_ids: &[i64]) -> Result<u64> {
        if item_ids.is_empty() {
            return Ok(0);
        }
        let mut s = self.lock()?;
        let before = s.items.len();
        s.items.retain(|i| !item_ids.contains(&i.id));
        for item in &mut s.items {
            if item.parent_id.is_some_and(|pid| item_ids.contains(&pid)) {
                item.parent_id = None;
            }
        }
        s.fluid_blocks.retain(|b| !item_ids.contains(&b.item_id));
        Ok((before - s.items.len()) as u64)
    }

    async fn load_daily_state(&self, date: &str) -> Result<(DayMode, EnergyLevel, bool)> {
        let s = self.lock()?;
        Ok(s.daily_states
            .get(date)
            .copied()
            .unwrap_or((DayMode::WorkDay, EnergyLevel::Steady, false)))
    }

    async fn save_daily_state(
        &self,
        date: &str,
        mode: DayMode,
        energy: EnergyLevel,
        completed: bool,
        _updated_at: &str,
    ) -> Result<()> {
        let mut s = self.lock()?;
        s.daily_states
            .insert(date.to_string(), (mode, energy, completed));
        Ok(())
    }

    async fn upsert_hard_anchor(&self, anchor: &HardAnchor, _updated_at: &str) -> Result<()> {
        let mut s = self.lock()?;
        s.hard_anchors.insert(anchor.id.clone(), anchor.clone());
        Ok(())
    }

    async fn list_hard_anchors(&self, date: &str) -> Result<Vec<HardAnchor>> {
        let s = self.lock()?;
        let prefix = format!("{date}T");
        let mut out: Vec<HardAnchor> = s
            .hard_anchors
            .values()
            .filter(|a| a.start_at.starts_with(&prefix))
            .cloned()
            .collect();
        out.sort_by(|a, b| a.start_at.cmp(&b.start_at));
        Ok(out)
    }

    async fn count_fluid_blocks(&self, date: &str) -> Result<i64> {
        let s = self.lock()?;
        let prefix = format!("{date}T");
        Ok(s.fluid_blocks
            .iter()
            .filter(|b| b.start_at.starts_with(&prefix))
            .count() as i64)
    }

    async fn delete_draft_fluid_blocks(&self, date: &str) -> Result<()> {
        let mut s = self.lock()?;
        let prefix = format!("{date}T");
        s.fluid_blocks
            .retain(|b| !(b.start_at.starts_with(&prefix) && b.state == BlockState::Draft));
        Ok(())
    }

    async fn list_fluid_blocks(&self, date: &str) -> Result<Vec<FluidBlock>> {
        let s = self.lock()?;
        let prefix = format!("{date}T");
        let mut out: Vec<FluidBlock> = s
            .fluid_blocks
            .iter()
            .filter(|b| b.start_at.starts_with(&prefix))
            .cloned()
            .collect();
        out.sort_by(|a, b| a.start_at.cmp(&b.start_at));
        Ok(out)
    }

    async fn insert_fluid_block(
        &self,
        item_id: i64,
        start_at: &str,
        end_at: &str,
        state: BlockState,
    ) -> Result<i64> {
        let mut s = self.lock()?;
        s.next_block_id += 1;
        let id = s.next_block_id;
        s.fluid_blocks.push(FluidBlock {
            id,
            item_id,
            start_at: start_at.to_string(),
            end_at: end_at.to_string(),
            state,
        });
        Ok(id)
    }

    async fn update_fluid_block_state(&self, block_id: i64, state: BlockState) -> Result<bool> {
        let mut s = self.lock()?;
        if let Some(block) = s.fluid_blocks.iter_mut().find(|b| b.id == block_id) {
            block.state = state;
            return Ok(true);
        }
        Ok(false)
    }
}

fn clean_opt(v: &Option<String>) -> Option<String> {
    v.as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned)
}
