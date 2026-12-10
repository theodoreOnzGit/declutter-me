//! Hexagonal architecture ports (platform-agnostic async traits).
//!
//! `dun-blur-core` depends only on these traits—never directly on SQLite, IndexedDB,
//! WebLLM, llama.cpp, or OS APIs—so it compiles cleanly to native ARM64, x86_64, and `wasm32`.

use jiff::Timestamp;
use serde::{Deserialize, Serialize};

use crate::error::Result;
use crate::model::{
    BlockState, DayMode, EnergyLevel, FluidBlock, HardAnchor, ItemStatus, LifecycleState,
    NewItemInput, RawDump, StoredItem, TriageState,
};

/// Persistence port for `human.db` state.
///
/// - Mobile / CLI adapter: `TursoStorage` (native SQLite/Turso).
/// - Web adapter (`dun-blur-wasm`): IndexedDB or SQLite-on-Wasm (OPFS).
/// - Test adapter: `InMemoryStorage`.
#[cfg_attr(target_arch = "wasm32", async_trait::async_trait(?Send))]
#[cfg_attr(not(target_arch = "wasm32"), async_trait::async_trait)]
pub trait Storage: Send + Sync {
    async fn insert_raw_dump(&self, content: &str, created_at: &str) -> Result<i64>;
    async fn list_untriaged_dumps(&self) -> Result<Vec<RawDump>>;
    async fn count_untriaged_dumps(&self) -> Result<u32>;
    async fn get_raw_dump(&self, dump_id: i64) -> Result<Option<RawDump>>;
    async fn update_raw_dump_triage(
        &self,
        dump_id: i64,
        state: TriageState,
        linked_item: Option<i64>,
    ) -> Result<()>;

    #[allow(clippy::too_many_arguments)]
    async fn insert_item_with_lifecycle(
        &self,
        input: &NewItemInput,
        status: ItemStatus,
        lifecycle_state: LifecycleState,
        created_at: &str,
        approved_at: Option<&str>,
        expires_at: Option<&str>,
    ) -> Result<i64>;
    async fn count_items(&self) -> Result<i64>;
    async fn get_item(&self, item_id: i64) -> Result<Option<StoredItem>>;
    async fn list_non_done_items(&self) -> Result<Vec<StoredItem>>;
    async fn list_all_items(&self) -> Result<Vec<StoredItem>>;
    async fn update_item_breadcrumb(
        &self,
        item_id: i64,
        breadcrumb: &str,
        touched_at: &str,
    ) -> Result<bool>;
    async fn update_item_status(
        &self,
        item_id: i64,
        status: ItemStatus,
        touched_at: &str,
    ) -> Result<bool>;
    async fn update_item_lifecycle(
        &self,
        item_id: i64,
        lifecycle_state: LifecycleState,
        approved_at: Option<&str>,
        expires_at: Option<&str>,
        deleted_at: Option<&str>,
        touched_at: &str,
    ) -> Result<bool>;
    async fn update_item_title_and_note(
        &self,
        item_id: i64,
        title: &str,
        note: &str,
        touched_at: &str,
    ) -> Result<bool>;
    async fn update_item_parent(
        &self,
        item_id: i64,
        parent_id: Option<i64>,
        touched_at: &str,
    ) -> Result<bool>;
    async fn update_item_aliases(
        &self,
        item_id: i64,
        aliases: &[String],
        touched_at: &str,
    ) -> Result<bool>;
    async fn update_item_pinned(
        &self,
        item_id: i64,
        pinned: bool,
        touched_at: &str,
    ) -> Result<bool>;
    async fn hard_delete_items(&self, item_ids: &[i64]) -> Result<u64>;

    async fn load_daily_state(&self, date: &str) -> Result<(DayMode, EnergyLevel, bool)>;
    async fn save_daily_state(
        &self,
        date: &str,
        mode: DayMode,
        energy: EnergyLevel,
        completed: bool,
        updated_at: &str,
    ) -> Result<()>;

    async fn upsert_hard_anchor(&self, anchor: &HardAnchor, updated_at: &str) -> Result<()>;
    async fn list_hard_anchors(&self, date: &str) -> Result<Vec<HardAnchor>>;

    async fn count_fluid_blocks(&self, date: &str) -> Result<i64>;
    async fn delete_draft_fluid_blocks(&self, date: &str) -> Result<()>;
    async fn list_fluid_blocks(&self, date: &str) -> Result<Vec<FluidBlock>>;
    async fn insert_fluid_block(
        &self,
        item_id: i64,
        start_at: &str,
        end_at: &str,
        state: BlockState,
    ) -> Result<i64>;
    async fn update_fluid_block_state(&self, block_id: i64, state: BlockState) -> Result<bool>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LlmRole {
    System,
    User,
    Assistant,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LlmMessage {
    pub role: LlmRole,
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LlmRequest {
    pub messages: Vec<LlmMessage>,
    pub max_tokens: u32,
    pub temperature: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LlmResponse {
    pub text: String,
}

/// Optional local LLM inference port (0.8B–3B class models).
///
/// Core PA functionality never depends on AI; `NoopLlmEngine` is the default fallback.
/// - Web adapter (`dun-blur-wasm`): bridges out to JS WebLLM (WebGPU).
/// - Mobile adapter (`dun-blur-ffi`): native ARM64 Rust (`llama.cpp`, `candle`, or `burn`).
/// - CLI / Test adapter: `MockLlmEngine` or local Ollama / `llama.cpp` HTTP client.
#[cfg(not(target_arch = "wasm32"))]
pub trait MaybeSendSync: Send + Sync {}
#[cfg(not(target_arch = "wasm32"))]
impl<T: Send + Sync> MaybeSendSync for T {}

#[cfg(target_arch = "wasm32")]
pub trait MaybeSendSync {}
#[cfg(target_arch = "wasm32")]
impl<T> MaybeSendSync for T {}

#[cfg_attr(target_arch = "wasm32", async_trait::async_trait(?Send))]
#[cfg_attr(not(target_arch = "wasm32"), async_trait::async_trait)]
pub trait LlmEngine: MaybeSendSync {
    /// Returns `false` when no local model is configured/loaded.
    fn is_available(&self) -> bool;

    async fn complete(&self, request: LlmRequest) -> Result<LlmResponse>;
}

/// Default zero-AI engine: guarantees core functionality works with no LLM.
#[derive(Debug, Default, Clone, Copy)]
pub struct NoopLlmEngine;

#[cfg_attr(target_arch = "wasm32", async_trait::async_trait(?Send))]
#[cfg_attr(not(target_arch = "wasm32"), async_trait::async_trait)]
impl LlmEngine for NoopLlmEngine {
    fn is_available(&self) -> bool {
        false
    }

    async fn complete(&self, _request: LlmRequest) -> Result<LlmResponse> {
        Ok(LlmResponse {
            text: String::new(),
        })
    }
}

/// Deterministic mock LLM engine for unit tests and CLI smoke tests.
#[derive(Debug, Clone)]
pub struct MockLlmEngine {
    pub canned_reply: String,
}

impl MockLlmEngine {
    pub fn new(reply: impl Into<String>) -> Self {
        Self {
            canned_reply: reply.into(),
        }
    }
}

#[cfg_attr(target_arch = "wasm32", async_trait::async_trait(?Send))]
#[cfg_attr(not(target_arch = "wasm32"), async_trait::async_trait)]
impl LlmEngine for MockLlmEngine {
    fn is_available(&self) -> bool {
        true
    }

    async fn complete(&self, _request: LlmRequest) -> Result<LlmResponse> {
        Ok(LlmResponse {
            text: self.canned_reply.clone(),
        })
    }
}

/// Clock port for deterministic testing of Natural Neglect Decay and timestamps.
pub trait Clock: Send + Sync {
    fn now(&self) -> Timestamp;
}

#[derive(Debug, Default, Clone, Copy)]
pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> Timestamp {
        #[cfg(target_arch = "wasm32")]
        {
            // On wasm32 without js feature, callers can inject a JS-backed Clock.
            Timestamp::UNIX_EPOCH
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            Timestamp::now()
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct FixedClock(pub Timestamp);

impl Clock for FixedClock {
    fn now(&self) -> Timestamp {
        self.0
    }
}
