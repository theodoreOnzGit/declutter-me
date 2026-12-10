use dun_blur_core::{
    BlockState, CoreError, DayMode, EnergyLevel, FluidBlock, HardAnchor, InMemoryStorage,
    ItemStatus, LifecycleState, MemorySnapshot, NewItemInput, RawDump, Result as CoreResult,
    Storage, StoredItem, TriageState,
};

const IDB_NAME: &str = "dun_blur_vaults";

#[cfg(target_arch = "wasm32")]
mod idb {
    use wasm_bindgen::prelude::*;
    use wasm_bindgen_futures::JsFuture;

    use dun_blur_core::{CoreError, Result as CoreResult};

    #[wasm_bindgen(inline_js = r#"
function openVaultDb(dbName) {
  return new Promise((resolve, reject) => {
    if (!globalThis.indexedDB) {
      resolve(null);
      return;
    }
    const req = globalThis.indexedDB.open(dbName, 1);
    req.onupgradeneeded = () => {
      const db = req.result;
      if (!db.objectStoreNames.contains("snapshots")) {
        db.createObjectStore("snapshots");
      }
    };
    req.onsuccess = () => resolve(req.result);
    req.onerror = () => reject(req.error || new Error("indexedDB open failed"));
  });
}

export async function idb_get(dbName, key) {
  const db = await openVaultDb(dbName);
  if (!db) return null;
  return await new Promise((resolve, reject) => {
    const tx = db.transaction("snapshots", "readonly");
    const req = tx.objectStore("snapshots").get(key);
    let val = null;
    req.onsuccess = () => {
      val = typeof req.result === "string" ? req.result : null;
    };
    tx.oncomplete = () => {
      db.close();
      resolve(val);
    };
    tx.onerror = () => {
      db.close();
      reject(tx.error || req.error || new Error("indexedDB get failed"));
    };
  });
}

export async function idb_put(dbName, key, value) {
  const db = await openVaultDb(dbName);
  if (!db) return;
  await new Promise((resolve, reject) => {
    const tx = db.transaction("snapshots", "readwrite");
    tx.objectStore("snapshots").put(value, key);
    tx.oncomplete = () => {
      db.close();
      resolve();
    };
    tx.onerror = () => {
      db.close();
      reject(tx.error || new Error("indexedDB put failed"));
    };
  });
}
"#)]
    extern "C" {
        #[wasm_bindgen(catch)]
        fn idb_get(db_name: &str, key: &str) -> Result<js_sys::Promise, JsValue>;
        #[wasm_bindgen(catch)]
        fn idb_put(db_name: &str, key: &str, value: &str) -> Result<js_sys::Promise, JsValue>;
    }

    pub async fn get(db_name: &str, key: &str) -> CoreResult<Option<String>> {
        let promise = idb_get(db_name, key)
            .map_err(|e| CoreError::Storage(format!("indexedDB get call failed: {e:?}")))?;
        let val = JsFuture::from(promise)
            .await
            .map_err(|e| CoreError::Storage(format!("indexedDB get failed: {e:?}")))?;
        Ok(val.as_string())
    }

    pub async fn put(db_name: &str, key: &str, value: &str) -> CoreResult<()> {
        let promise = idb_put(db_name, key, value)
            .map_err(|e| CoreError::Storage(format!("indexedDB put call failed: {e:?}")))?;
        JsFuture::from(promise)
            .await
            .map_err(|e| CoreError::Storage(format!("indexedDB put failed: {e:?}")))?;
        Ok(())
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod idb {
    use dun_blur_core::Result as CoreResult;

    pub async fn get(_db_name: &str, _key: &str) -> CoreResult<Option<String>> {
        Ok(None)
    }

    pub async fn put(_db_name: &str, _key: &str, _value: &str) -> CoreResult<()> {
        Ok(())
    }
}

/// Browser-persistent `Storage` adapter for `dun-blur-wasm`.
///
/// Reads are served synchronously from an in-memory `InMemoryStorage` mirror; every mutation
/// flushes the full profile snapshot to IndexedDB (`dun_blur_vaults` / `"snapshots"`).
pub struct IndexedDbStorage {
    profile: String,
    persist_enabled: bool,
    mem: InMemoryStorage,
}

impl IndexedDbStorage {
    pub fn in_memory(profile: &str) -> Self {
        Self {
            profile: profile.to_string(),
            persist_enabled: false,
            mem: InMemoryStorage::new(),
        }
    }

    pub async fn open(profile: &str) -> CoreResult<Self> {
        let mem = InMemoryStorage::new();
        if let Some(raw_json) = idb::get(IDB_NAME, profile).await? {
            if !raw_json.trim().is_empty() {
                let snap: MemorySnapshot = serde_json::from_str(&raw_json).map_err(|e| {
                    CoreError::Storage(format!("corrupt IndexedDB snapshot for {profile}: {e}"))
                })?;
                mem.load_snapshot(snap)?;
            }
        }
        Ok(Self {
            profile: profile.to_string(),
            persist_enabled: true,
            mem,
        })
    }

    async fn persist(&self) -> CoreResult<()> {
        if !self.persist_enabled {
            return Ok(());
        }
        let snap = self.mem.export_snapshot()?;
        let json = serde_json::to_string(&snap)
            .map_err(|e| CoreError::Storage(format!("serialize snapshot: {e}")))?;
        idb::put(IDB_NAME, &self.profile, &json).await
    }

    pub fn export_snapshot(&self) -> CoreResult<MemorySnapshot> {
        self.mem.export_snapshot()
    }

    pub fn load_snapshot(&self, snapshot: MemorySnapshot) -> CoreResult<()> {
        self.mem.load_snapshot(snapshot)
    }
}

#[cfg_attr(target_arch = "wasm32", async_trait::async_trait(?Send))]
#[cfg_attr(not(target_arch = "wasm32"), async_trait::async_trait)]
impl Storage for IndexedDbStorage {
    async fn insert_raw_dump(&self, content: &str, created_at: &str) -> CoreResult<i64> {
        let id = self.mem.insert_raw_dump(content, created_at).await?;
        self.persist().await?;
        Ok(id)
    }

    async fn list_untriaged_dumps(&self) -> CoreResult<Vec<RawDump>> {
        self.mem.list_untriaged_dumps().await
    }

    async fn count_untriaged_dumps(&self) -> CoreResult<u32> {
        self.mem.count_untriaged_dumps().await
    }

    async fn get_raw_dump(&self, dump_id: i64) -> CoreResult<Option<RawDump>> {
        self.mem.get_raw_dump(dump_id).await
    }

    async fn update_raw_dump_triage(
        &self,
        dump_id: i64,
        state: TriageState,
        linked_item: Option<i64>,
    ) -> CoreResult<()> {
        self.mem
            .update_raw_dump_triage(dump_id, state, linked_item)
            .await?;
        self.persist().await
    }

    async fn insert_item_with_lifecycle(
        &self,
        input: &NewItemInput,
        status: ItemStatus,
        lifecycle_state: LifecycleState,
        created_at: &str,
        approved_at: Option<&str>,
        expires_at: Option<&str>,
    ) -> CoreResult<i64> {
        let id = self
            .mem
            .insert_item_with_lifecycle(
                input,
                status,
                lifecycle_state,
                created_at,
                approved_at,
                expires_at,
            )
            .await?;
        self.persist().await?;
        Ok(id)
    }

    async fn count_items(&self) -> CoreResult<i64> {
        self.mem.count_items().await
    }

    async fn get_item(&self, item_id: i64) -> CoreResult<Option<StoredItem>> {
        self.mem.get_item(item_id).await
    }

    async fn list_non_done_items(&self) -> CoreResult<Vec<StoredItem>> {
        self.mem.list_non_done_items().await
    }

    async fn list_all_items(&self) -> CoreResult<Vec<StoredItem>> {
        self.mem.list_all_items().await
    }

    async fn update_item_breadcrumb(
        &self,
        item_id: i64,
        breadcrumb: &str,
        touched_at: &str,
    ) -> CoreResult<bool> {
        let updated = self
            .mem
            .update_item_breadcrumb(item_id, breadcrumb, touched_at)
            .await?;
        if updated {
            self.persist().await?;
        }
        Ok(updated)
    }

    async fn update_item_status(
        &self,
        item_id: i64,
        status: ItemStatus,
        touched_at: &str,
    ) -> CoreResult<bool> {
        let updated = self
            .mem
            .update_item_status(item_id, status, touched_at)
            .await?;
        if updated {
            self.persist().await?;
        }
        Ok(updated)
    }

    async fn update_item_lifecycle(
        &self,
        item_id: i64,
        lifecycle_state: LifecycleState,
        approved_at: Option<&str>,
        expires_at: Option<&str>,
        deleted_at: Option<&str>,
        touched_at: &str,
    ) -> CoreResult<bool> {
        let updated = self
            .mem
            .update_item_lifecycle(
                item_id,
                lifecycle_state,
                approved_at,
                expires_at,
                deleted_at,
                touched_at,
            )
            .await?;
        if updated {
            self.persist().await?;
        }
        Ok(updated)
    }

    async fn update_item_title_and_note(
        &self,
        item_id: i64,
        title: &str,
        note: &str,
        touched_at: &str,
    ) -> CoreResult<bool> {
        let updated = self
            .mem
            .update_item_title_and_note(item_id, title, note, touched_at)
            .await?;
        if updated {
            self.persist().await?;
        }
        Ok(updated)
    }

    async fn update_item_parent(
        &self,
        item_id: i64,
        parent_id: Option<i64>,
        touched_at: &str,
    ) -> CoreResult<bool> {
        let updated = self
            .mem
            .update_item_parent(item_id, parent_id, touched_at)
            .await?;
        if updated {
            self.persist().await?;
        }
        Ok(updated)
    }

    async fn update_item_aliases(
        &self,
        item_id: i64,
        aliases: &[String],
        touched_at: &str,
    ) -> CoreResult<bool> {
        let updated = self
            .mem
            .update_item_aliases(item_id, aliases, touched_at)
            .await?;
        if updated {
            self.persist().await?;
        }
        Ok(updated)
    }

    async fn update_item_pinned(
        &self,
        item_id: i64,
        pinned: bool,
        touched_at: &str,
    ) -> CoreResult<bool> {
        let updated = self
            .mem
            .update_item_pinned(item_id, pinned, touched_at)
            .await?;
        if updated {
            self.persist().await?;
        }
        Ok(updated)
    }

    async fn hard_delete_items(&self, item_ids: &[i64]) -> CoreResult<u64> {
        let deleted = self.mem.hard_delete_items(item_ids).await?;
        if deleted > 0 {
            self.persist().await?;
        }
        Ok(deleted)
    }

    async fn load_daily_state(&self, date: &str) -> CoreResult<(DayMode, EnergyLevel, bool)> {
        self.mem.load_daily_state(date).await
    }

    async fn save_daily_state(
        &self,
        date: &str,
        mode: DayMode,
        energy: EnergyLevel,
        completed: bool,
        updated_at: &str,
    ) -> CoreResult<()> {
        self.mem
            .save_daily_state(date, mode, energy, completed, updated_at)
            .await?;
        self.persist().await
    }

    async fn upsert_hard_anchor(&self, anchor: &HardAnchor, updated_at: &str) -> CoreResult<()> {
        self.mem.upsert_hard_anchor(anchor, updated_at).await?;
        self.persist().await
    }

    async fn list_hard_anchors(&self, date: &str) -> CoreResult<Vec<HardAnchor>> {
        self.mem.list_hard_anchors(date).await
    }

    async fn count_fluid_blocks(&self, date: &str) -> CoreResult<i64> {
        self.mem.count_fluid_blocks(date).await
    }

    async fn delete_draft_fluid_blocks(&self, date: &str) -> CoreResult<()> {
        self.mem.delete_draft_fluid_blocks(date).await?;
        self.persist().await
    }

    async fn list_fluid_blocks(&self, date: &str) -> CoreResult<Vec<FluidBlock>> {
        self.mem.list_fluid_blocks(date).await
    }

    async fn insert_fluid_block(
        &self,
        item_id: i64,
        start_at: &str,
        end_at: &str,
        state: BlockState,
    ) -> CoreResult<i64> {
        let id = self
            .mem
            .insert_fluid_block(item_id, start_at, end_at, state)
            .await?;
        self.persist().await?;
        Ok(id)
    }

    async fn update_fluid_block_state(&self, block_id: i64, state: BlockState) -> CoreResult<bool> {
        let updated = self.mem.update_fluid_block_state(block_id, state).await?;
        if updated {
            self.persist().await?;
        }
        Ok(updated)
    }
}
