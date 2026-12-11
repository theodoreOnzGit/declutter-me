pub mod storage;

#[cfg(target_arch = "wasm32")]
use std::cell::RefCell;
use std::collections::HashMap;

use async_trait::async_trait;
use dun_blur_core::{
    Bucket, ClarificationAnswer, CoreError, DayMode, DecayReviewKind, DomainLens, EnergyLevel,
    Engine, IntakeBundle, Item, ItemStatus, LifecycleState, LlmEngine, LlmRequest, LlmResponse,
    NewItemInput, NodeKind, Result as CoreResult, RetentionChoice, SystemClock, TimelineKind,
    TriageOutcome, TriageState,
};
use js_sys::Function;
#[cfg(target_arch = "wasm32")]
use js_sys::Promise;
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen_futures::JsFuture;

pub use storage::IndexedDbStorage;

/// Browser `LlmEngine` bridge that forwards prompts to a JS WebLLM (WebGPU) callback
/// when registered, or returns `CoreError::Llm` for zero-AI offline mode.
#[cfg(target_arch = "wasm32")]
#[derive(Default)]
pub struct JsLlmEngine {
    callback: RefCell<Option<Function>>,
}

#[cfg(target_arch = "wasm32")]
impl JsLlmEngine {
    pub fn set_callback(&self, cb: Option<Function>) {
        *self.callback.borrow_mut() = cb;
    }
}

#[cfg(target_arch = "wasm32")]
#[async_trait(?Send)]
impl LlmEngine for JsLlmEngine {
    fn is_available(&self) -> bool {
        self.callback.borrow().is_some()
    }

    async fn complete(&self, request: LlmRequest) -> CoreResult<LlmResponse> {
        let cb = self
            .callback
            .borrow()
            .clone()
            .ok_or_else(|| CoreError::Llm("WebLLM callback not registered".into()))?;
        let req_js = serde_wasm_bindgen::to_value(&request)
            .map_err(|e| CoreError::Llm(format!("serialize LlmRequest: {e}")))?;
        let ret = cb
            .call1(&JsValue::NULL, &req_js)
            .map_err(|e| CoreError::Llm(format!("WebLLM callback threw: {e:?}")))?;
        let value = if ret.is_instance_of::<Promise>() {
            JsFuture::from(Promise::from(ret))
                .await
                .map_err(|e| CoreError::Llm(format!("WebLLM promise rejected: {e:?}")))?
        } else {
            ret
        };
        let text = value
            .as_string()
            .ok_or_else(|| CoreError::Llm("WebLLM callback must resolve to a string".into()))?;
        Ok(LlmResponse { text })
    }
}

/// Non-wasm stub so `cargo test -p dun-blur-wasm` can run unit tests on native hosts.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Default)]
pub struct JsLlmEngine;

#[cfg(not(target_arch = "wasm32"))]
impl JsLlmEngine {
    pub fn set_callback(&self, _cb: Option<Function>) {}
}

#[cfg(not(target_arch = "wasm32"))]
#[async_trait]
impl LlmEngine for JsLlmEngine {
    fn is_available(&self) -> bool {
        false
    }

    async fn complete(&self, _request: LlmRequest) -> CoreResult<LlmResponse> {
        Err(CoreError::Llm("WebLLM callback unavailable outside wasm32".into()))
    }
}

fn to_js_err(e: CoreError) -> JsValue {
    JsValue::from_str(&e.to_string())
}

fn to_js_val<T: serde::Serialize>(v: &T) -> Result<JsValue, JsValue> {
    serde_wasm_bindgen::to_value(v).map_err(|e| JsValue::from_str(&e.to_string()))
}

fn byte_to_utf16(text: &str, byte: usize) -> u32 {
    let mut b = byte.min(text.len());
    while b > 0 && !text.is_char_boundary(b) {
        b -= 1;
    }
    text[..b].encode_utf16().count() as u32
}

fn parse_bucket(s: &str) -> CoreResult<Bucket> {
    match s.trim().to_ascii_uppercase().as_str() {
        "FAMILY" => Ok(Bucket::Family),
        "WORK" => Ok(Bucket::Work),
        "PASSION" => Ok(Bucket::Passion),
        "FRIENDS" => Ok(Bucket::Friends),
        other => Err(CoreError::InvalidInput(format!("unknown bucket: {other}"))),
    }
}

fn parse_lens(s: &str) -> CoreResult<DomainLens> {
    match s.trim().to_ascii_uppercase().as_str() {
        "MAKER" => Ok(DomainLens::Maker),
        "MANAGER" => Ok(DomainLens::Manager),
        "BET" => Ok(DomainLens::Bet),
        other => Err(CoreError::InvalidInput(format!("unknown lens: {other}"))),
    }
}

fn parse_energy(s: &str) -> CoreResult<EnergyLevel> {
    match s.trim().to_ascii_uppercase().as_str() {
        "DEEP" => Ok(EnergyLevel::Deep),
        "STEADY" => Ok(EnergyLevel::Steady),
        "LOW" => Ok(EnergyLevel::Low),
        other => Err(CoreError::InvalidInput(format!("unknown energy: {other}"))),
    }
}

fn parse_day_mode(s: &str) -> CoreResult<DayMode> {
    match s.trim().to_ascii_uppercase().as_str() {
        "WORK_DAY" | "WORKDAY" => Ok(DayMode::WorkDay),
        "FAMILY_DAY" | "FAMILYDAY" => Ok(DayMode::FamilyDay),
        "HOLIDAY" => Ok(DayMode::Holiday),
        "REST_DAY" | "RESTDAY" => Ok(DayMode::RestDay),
        other => Err(CoreError::InvalidInput(format!("unknown day_mode: {other}"))),
    }
}

fn parse_triage_state(s: &str) -> CoreResult<TriageState> {
    match s.trim().to_ascii_uppercase().as_str() {
        "UNTRIAGED" => Ok(TriageState::Untriaged),
        "FYI" => Ok(TriageState::Fyi),
        "DECISION" => Ok(TriageState::Decision),
        "ACTION" => Ok(TriageState::Action),
        other => Err(CoreError::InvalidInput(format!(
            "unknown triage_state: {other}"
        ))),
    }
}

fn parse_retention_choice(s: &str) -> CoreResult<RetentionChoice> {
    match s.trim().to_ascii_uppercase().as_str() {
        "DELETE" => Ok(RetentionChoice::Delete),
        "DEFER_60D" | "DEFER60DAYS" => Ok(RetentionChoice::Defer60Days),
        "DEFER_2Y" | "DEFER2YEARS" => Ok(RetentionChoice::Defer2Years),
        "MAKE_PERMANENT" | "MAKEPERMANENT" => Ok(RetentionChoice::MakePermanent),
        other => Err(CoreError::InvalidInput(format!(
            "unknown retention choice: {other}"
        ))),
    }
}

fn bucket_str(v: Bucket) -> &'static str {
    match v {
        Bucket::Family => "FAMILY",
        Bucket::Work => "WORK",
        Bucket::Passion => "PASSION",
        Bucket::Friends => "FRIENDS",
    }
}

fn lens_str(v: DomainLens) -> &'static str {
    match v {
        DomainLens::Maker => "MAKER",
        DomainLens::Manager => "MANAGER",
        DomainLens::Bet => "BET",
    }
}

fn energy_str(v: EnergyLevel) -> &'static str {
    match v {
        EnergyLevel::Deep => "DEEP",
        EnergyLevel::Steady => "STEADY",
        EnergyLevel::Low => "LOW",
    }
}

fn day_mode_str(v: DayMode) -> &'static str {
    match v {
        DayMode::WorkDay => "WORK_DAY",
        DayMode::FamilyDay => "FAMILY_DAY",
        DayMode::Holiday => "HOLIDAY",
        DayMode::RestDay => "REST_DAY",
    }
}

fn timeline_kind_str(v: TimelineKind) -> &'static str {
    match v {
        TimelineKind::HardAnchor => "HARD_ANCHOR",
        TimelineKind::FluidDraft => "FLUID_DRAFT",
        TimelineKind::FluidAccepted => "FLUID_ACCEPTED",
    }
}

fn triage_state_str(v: TriageState) -> &'static str {
    match v {
        TriageState::Untriaged => "UNTRIAGED",
        TriageState::Fyi => "FYI",
        TriageState::Decision => "DECISION",
        TriageState::Action => "ACTION",
    }
}

fn lifecycle_str(v: LifecycleState) -> &'static str {
    v.as_str()
}

#[derive(Serialize)]
struct WasmItemDto {
    id: i64,
    title: String,
    bucket: &'static str,
    domain_lens: &'static str,
    energy_req: &'static str,
    importance: i32,
    waiting_on: Option<String>,
    riskiest_bet: Option<String>,
    breadcrumb: Option<String>,
    workspace_ref: Option<String>,
    est_minutes: i32,
    freshness: f32,
    pinned: bool,
    lifecycle_state: &'static str,
    days_until_expiry: Option<i32>,
    parent_id: Option<i64>,
    aliases: Vec<String>,
}

#[derive(Serialize)]
struct WasmTimelineBlockDto {
    id: String,
    fluid_block_id: Option<i64>,
    title: String,
    start_at: String,
    end_at: String,
    kind: &'static str,
}

#[derive(Serialize)]
struct WasmRawDumpDto {
    id: i64,
    content: String,
    triage_state: &'static str,
}

#[derive(Serialize)]
struct WasmDecayReviewPromptDto {
    item_id: i64,
    title: String,
    is_unreviewed: bool,
    age_days: i64,
}

#[derive(Serialize)]
struct WasmDeskSnapshotDto {
    date: String,
    day_mode: &'static str,
    energy_level: &'static str,
    briefing_completed: bool,
    top_three: Vec<WasmItemDto>,
    timeline: Vec<WasmTimelineBlockDto>,
    vault_items: Vec<WasmItemDto>,
    vault_count: u32,
    pending_decisions: Vec<WasmRawDumpDto>,
    total_raw_dumps: u32,
    due_decay_reviews: Vec<WasmDecayReviewPromptDto>,
    recycle_bin_count: u32,
}

#[derive(Serialize)]
struct WasmPathSegmentDto {
    item_id: i64,
    title: String,
}

#[derive(Serialize)]
struct WasmSymbolSpanDto {
    start_index: u32,
    end_index: u32,
    target_item_id: i64,
    matched_text: String,
}

#[derive(Serialize)]
struct WasmBacklinkRefDto {
    source_item_id: i64,
    source_title: String,
    snippet: String,
}

#[derive(Serialize)]
struct WasmRecycleBinEntryDto {
    item_id: i64,
    title: String,
    days_remaining: i64,
}

#[derive(Serialize)]
struct WasmClarificationQuestionDto {
    id: String,
    prompt: String,
    options: Vec<String>,
    allow_other: bool,
}

#[derive(Serialize)]
#[serde(tag = "kind")]
enum WasmIntakeOutcomeDto {
    NeedsClarification {
        questions: Vec<WasmClarificationQuestionDto>,
    },
    AutoCreated {
        item_id: i64,
        title: String,
    },
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct DateArg {
    date: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct TextArg {
    text: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct DayModeArg {
    date: String,
    mode: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct EnergyArg {
    date: String,
    energy: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct BlockIdArg {
    block_id: i64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct VetoBlockArg {
    date: String,
    block_id: i64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ItemIdArg {
    item_id: i64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct BreadcrumbArg {
    item_id: i64,
    sentence: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct QuickItemArg {
    title: String,
    bucket: String,
    domain_lens: String,
    energy_req: String,
    importance: i32,
    est_minutes: i32,
    workspace_ref: Option<String>,
    waiting_on: Option<String>,
    riskiest_bet: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct TriageDumpArg {
    dump_id: i64,
    new_state: String,
    promote_bucket: Option<String>,
    promote_lens: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct DumpIdArg {
    dump_id: i64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct UpdateTitleAndNoteArg {
    item_id: i64,
    title: String,
    note: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ReparentArg {
    item_id: i64,
    new_parent_id: Option<i64>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct AliasesArg {
    item_id: i64,
    aliases: Vec<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SymbolSpansArg {
    self_item_id: i64,
    text: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct TargetItemIdArg {
    target_item_id: i64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ResolveUnreviewedArg {
    item_id: i64,
    still_important: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ResolveRetentionArg {
    item_id: i64,
    choice: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SubmitIntakeArg {
    text: String,
    scoped_parent_id: Option<i64>,
    vault_profile: String,
    #[serde(default)]
    answers: HashMap<String, String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct KillBetArg {
    item_id: i64,
    reason: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ExportTomlArg {
    vault_name: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ImportTomlArg {
    raw_toml: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ImportIcsArg {
    date: String,
    account_id: String,
    bucket: String,
    ics_text: String,
}

fn decode_args<T: serde::de::DeserializeOwned>(args_json: &str) -> CoreResult<T> {
    let raw = if args_json.trim().is_empty() {
        "{}"
    } else {
        args_json
    };
    serde_json::from_str(raw).map_err(|e| CoreError::InvalidInput(format!("invalid json args: {e}")))
}

fn encode_json<T: Serialize>(v: &T) -> CoreResult<String> {
    serde_json::to_string(v).map_err(|e| CoreError::Storage(format!("serialize response: {e}")))
}

/// WebAssembly facade over `dun-blur-core` designed to run inside a dedicated Web Worker
/// (standard `postMessage`, no COOP/COEP or `SharedArrayBuffer` required).
#[wasm_bindgen]
pub struct WasmEngine {
    inner: Engine<IndexedDbStorage, JsLlmEngine, SystemClock>,
}

impl WasmEngine {
    fn map_item(&self, item: Item) -> WasmItemDto {
        let days_until_expiry = if item.lifecycle_state == LifecycleState::Active {
            item.expires_at
                .as_deref()
                .and_then(|exp| self.inner.days_until(exp))
                .map(|d| d.clamp(i32::MIN as i64, i32::MAX as i64) as i32)
        } else {
            None
        };
        WasmItemDto {
            id: item.id,
            title: item.title,
            bucket: bucket_str(item.bucket),
            domain_lens: lens_str(item.domain_lens),
            energy_req: energy_str(item.energy_req),
            importance: item.importance,
            waiting_on: item.waiting_on,
            riskiest_bet: item.riskiest_bet,
            breadcrumb: item.breadcrumb,
            workspace_ref: item.workspace_ref,
            est_minutes: item.est_minutes,
            freshness: item.freshness,
            pinned: item.pinned,
            lifecycle_state: lifecycle_str(item.lifecycle_state),
            days_until_expiry,
            parent_id: item.parent_id,
            aliases: item.aliases,
        }
    }

    pub async fn dispatch_json_inner(&self, method: &str, args_json: &str) -> CoreResult<String> {
        match method {
            "getDeskSnapshot" => {
                let args: DateArg = decode_args(args_json)?;
                let sweep = self.inner.run_decay_sweep().await?;
                let bin = self.inner.list_recycle_bin().await?;
                let snap = self.inner.get_desk_snapshot(&args.date).await?;
                let dto = WasmDeskSnapshotDto {
                    date: snap.date,
                    day_mode: day_mode_str(snap.day_mode),
                    energy_level: energy_str(snap.energy_level),
                    briefing_completed: snap.briefing_completed,
                    top_three: snap
                        .top_three
                        .into_iter()
                        .map(|i| self.map_item(i))
                        .collect(),
                    timeline: snap
                        .timeline
                        .into_iter()
                        .map(|b| WasmTimelineBlockDto {
                            id: b.id,
                            fluid_block_id: b.fluid_block_id,
                            title: b.title,
                            start_at: b.start_at,
                            end_at: b.end_at,
                            kind: timeline_kind_str(b.kind),
                        })
                        .collect(),
                    vault_items: snap
                        .vault_items
                        .into_iter()
                        .map(|i| self.map_item(i))
                        .collect(),
                    vault_count: snap.vault_count,
                    pending_decisions: snap
                        .pending_decisions
                        .into_iter()
                        .map(|d| WasmRawDumpDto {
                            id: d.id,
                            content: d.content,
                            triage_state: triage_state_str(d.triage_state),
                        })
                        .collect(),
                    total_raw_dumps: snap.total_raw_dumps,
                    due_decay_reviews: sweep
                        .due_reviews
                        .into_iter()
                        .map(|p| WasmDecayReviewPromptDto {
                            item_id: p.item_id,
                            title: p.title,
                            is_unreviewed: p.kind == DecayReviewKind::Unreviewed7Day,
                            age_days: p.age_days,
                        })
                        .collect(),
                    recycle_bin_count: bin.len() as u32,
                };
                encode_json(&dto)
            }
            "captureRaw" => {
                let args: TextArg = decode_args(args_json)?;
                let id = self.inner.capture_raw(&args.text).await?;
                encode_json(&id)
            }
            "seedSampleDay" => {
                let args: DateArg = decode_args(args_json)?;
                let seeded = self.inner.seed_sample_day(&args.date).await?;
                encode_json(&seeded)
            }
            "setDayMode" => {
                let args: DayModeArg = decode_args(args_json)?;
                self.inner
                    .set_day_mode(&args.date, parse_day_mode(&args.mode)?)
                    .await?;
                Ok("null".into())
            }
            "setEnergy" => {
                let args: EnergyArg = decode_args(args_json)?;
                self.inner
                    .set_energy(&args.date, parse_energy(&args.energy)?)
                    .await?;
                Ok("null".into())
            }
            "completeBriefing" => {
                let args: DateArg = decode_args(args_json)?;
                self.inner.complete_briefing(&args.date).await?;
                Ok("null".into())
            }
            "acceptFluidBlock" => {
                let args: BlockIdArg = decode_args(args_json)?;
                self.inner.accept_fluid_block(args.block_id).await?;
                Ok("null".into())
            }
            "vetoFluidBlock" => {
                let args: VetoBlockArg = decode_args(args_json)?;
                self.inner
                    .veto_fluid_block(&args.date, args.block_id)
                    .await?;
                Ok("null".into())
            }
            "unvetoFluidBlock" => {
                let args: BlockIdArg = decode_args(args_json)?;
                self.inner.unveto_fluid_block(args.block_id).await?;
                Ok("null".into())
            }
            "saveBreadcrumb" => {
                let args: BreadcrumbArg = decode_args(args_json)?;
                self.inner
                    .save_breadcrumb(args.item_id, &args.sentence)
                    .await?;
                Ok("null".into())
            }
            "completeItem" => {
                let args: ItemIdArg = decode_args(args_json)?;
                self.inner.complete_item(args.item_id).await?;
                Ok("null".into())
            }
            "restoreItem" => {
                let args: ItemIdArg = decode_args(args_json)?;
                self.inner
                    .set_item_status(args.item_id, ItemStatus::Active)
                    .await?;
                Ok("null".into())
            }
            "addQuickItem" => {
                let args: QuickItemArg = decode_args(args_json)?;
                let id = self
                    .inner
                    .add_item(NewItemInput {
                        title: args.title,
                        bucket: parse_bucket(&args.bucket)?,
                        domain_lens: parse_lens(&args.domain_lens)?,
                        node_kind: NodeKind::Task,
                        energy_req: parse_energy(&args.energy_req)?,
                        importance: args.importance,
                        pinned: false,
                        waiting_on: args.waiting_on,
                        riskiest_bet: args.riskiest_bet,
                        breadcrumb: None,
                        workspace_ref: args.workspace_ref,
                        due_at: None,
                        est_minutes: args.est_minutes,
                    })
                    .await?;
                encode_json(&id)
            }
            "triageRawDump" => {
                let args: TriageDumpArg = decode_args(args_json)?;
                let bucket = args.promote_bucket.as_deref().map(parse_bucket).transpose()?;
                let lens = args.promote_lens.as_deref().map(parse_lens).transpose()?;
                let linked = self
                    .inner
                    .triage_raw_dump(
                        args.dump_id,
                        parse_triage_state(&args.new_state)?,
                        bucket,
                        lens,
                    )
                    .await?;
                encode_json(&linked)
            }
            "undoTriageRawDump" => {
                let args: DumpIdArg = decode_args(args_json)?;
                self.inner.undo_triage_raw_dump(args.dump_id).await?;
                Ok("null".into())
            }
            "onOpenNode" => {
                let args: ItemIdArg = decode_args(args_json)?;
                let changed = self.inner.on_open_node(args.item_id).await?;
                encode_json(&changed)
            }
            "updateItemTitleAndNote" => {
                let args: UpdateTitleAndNoteArg = decode_args(args_json)?;
                self.inner
                    .update_item_title_and_note(args.item_id, &args.title, &args.note)
                    .await?;
                Ok("null".into())
            }
            "reparentItem" => {
                let args: ReparentArg = decode_args(args_json)?;
                self.inner
                    .reparent_item(args.item_id, args.new_parent_id)
                    .await?;
                Ok("null".into())
            }
            "updateItemAliases" => {
                let args: AliasesArg = decode_args(args_json)?;
                self.inner
                    .update_item_aliases(args.item_id, &args.aliases)
                    .await?;
                Ok("null".into())
            }
            "togglePinToDesk" => {
                let args: ItemIdArg = decode_args(args_json)?;
                let pinned = self.inner.toggle_pin_to_desk(args.item_id).await?;
                encode_json(&pinned)
            }
            "getParentPath" => {
                let args: ItemIdArg = decode_args(args_json)?;
                let path: Vec<WasmPathSegmentDto> = self
                    .inner
                    .get_parent_path(args.item_id)
                    .await?
                    .into_iter()
                    .map(|p| WasmPathSegmentDto {
                        item_id: p.item_id,
                        title: p.title,
                    })
                    .collect();
                encode_json(&path)
            }
            "resolveSymbolSpans" => {
                let args: SymbolSpansArg = decode_args(args_json)?;
                let spans: Vec<WasmSymbolSpanDto> = self
                    .inner
                    .resolve_symbol_spans(args.self_item_id, &args.text)
                    .await?
                    .into_iter()
                    .map(|s| WasmSymbolSpanDto {
                        start_index: byte_to_utf16(&args.text, s.start_byte),
                        end_index: byte_to_utf16(&args.text, s.end_byte),
                        target_item_id: s.target_item_id,
                        matched_text: s.matched_text,
                    })
                    .collect();
                encode_json(&spans)
            }
            "findReferences" => {
                let args: TargetItemIdArg = decode_args(args_json)?;
                let refs: Vec<WasmBacklinkRefDto> = self
                    .inner
                    .find_references(args.target_item_id)
                    .await?
                    .into_iter()
                    .map(|r| WasmBacklinkRefDto {
                        source_item_id: r.source_item_id,
                        source_title: r.source_title,
                        snippet: r.snippet,
                    })
                    .collect();
                encode_json(&refs)
            }
            "resolveUnreviewedCheck" => {
                let args: ResolveUnreviewedArg = decode_args(args_json)?;
                self.inner
                    .resolve_unreviewed_check(args.item_id, args.still_important)
                    .await?;
                Ok("null".into())
            }
            "resolveRetentionCheck" => {
                let args: ResolveRetentionArg = decode_args(args_json)?;
                self.inner
                    .resolve_retention_check(args.item_id, parse_retention_choice(&args.choice)?)
                    .await?;
                Ok("null".into())
            }
            "listRecycleBin" => {
                let entries: Vec<WasmRecycleBinEntryDto> = self
                    .inner
                    .list_recycle_bin()
                    .await?
                    .into_iter()
                    .map(|e| WasmRecycleBinEntryDto {
                        item_id: e.item_id,
                        title: e.title,
                        days_remaining: e.days_remaining,
                    })
                    .collect();
                encode_json(&entries)
            }
            "restoreFromRecycleBin" => {
                let args: ItemIdArg = decode_args(args_json)?;
                self.inner.restore_from_recycle_bin(args.item_id).await?;
                Ok("null".into())
            }
            "emptyRecycleBin" => {
                let purged = self.inner.empty_recycle_bin().await?;
                encode_json(&purged)
            }
            "submitIntake" => {
                let args: SubmitIntakeArg = decode_args(args_json)?;
                let bundle = IntakeBundle {
                    text: Some(args.text),
                    attachments: Vec::new(),
                    scoped_parent_id: args.scoped_parent_id,
                    vault_profile: args.vault_profile,
                };
                let answers: Vec<ClarificationAnswer> = args
                    .answers
                    .into_iter()
                    .map(|(question_id, selected)| ClarificationAnswer {
                        question_id,
                        selected,
                    })
                    .collect();
                let outcome = match self.inner.submit_intake(&bundle, &answers).await? {
                    TriageOutcome::NeedsClarification { questions } => {
                        WasmIntakeOutcomeDto::NeedsClarification {
                            questions: questions
                                .into_iter()
                                .map(|q| WasmClarificationQuestionDto {
                                    id: q.id,
                                    prompt: q.prompt,
                                    options: q.options,
                                    allow_other: q.allow_other,
                                })
                                .collect(),
                        }
                    }
                    TriageOutcome::AutoCreated { item_id, title, .. } => {
                        WasmIntakeOutcomeDto::AutoCreated { item_id, title }
                    }
                };
                encode_json(&outcome)
            }
            "killBet" => {
                let args: KillBetArg = decode_args(args_json)?;
                let rec = self.inner.kill_bet(args.item_id, &args.reason).await?;
                encode_json(&rec)
            }
            "exportMindmapToml" => {
                let args: ExportTomlArg = decode_args(args_json)?;
                let toml_text = self.inner.export_mindmap_toml(&args.vault_name).await?;
                encode_json(&toml_text)
            }
            "importMindmapToml" => {
                let args: ImportTomlArg = decode_args(args_json)?;
                let count = self.inner.import_mindmap_toml(&args.raw_toml).await?;
                encode_json(&count)
            }
            "importIcsFeed" => {
                let args: ImportIcsArg = decode_args(args_json)?;
                let anchors = self
                    .inner
                    .import_ics_feed(
                        &args.date,
                        &args.account_id,
                        parse_bucket(&args.bucket)?,
                        &args.ics_text,
                    )
                    .await?;
                encode_json(&anchors)
            }
            "computeOpenGaps" => {
                let args: DateArg = decode_args(args_json)?;
                let gaps = self.inner.compute_open_gaps_for_day(&args.date).await?;
                encode_json(&gaps)
            }
            "detectFireAlarms" => {
                let args: DateArg = decode_args(args_json)?;
                let alarms = self.inner.detect_fire_alarms(&args.date).await?;
                encode_json(&alarms)
            }
            other => Err(CoreError::InvalidInput(format!(
                "unknown dun-blur-wasm method: {other}"
            ))),
        }
    }
}

#[wasm_bindgen]
impl WasmEngine {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        Self {
            inner: Engine::new(
                IndexedDbStorage::in_memory("memory"),
                JsLlmEngine::default(),
                SystemClock,
            ),
        }
    }

    #[wasm_bindgen(js_name = open)]
    pub async fn open(profile: String) -> Result<WasmEngine, JsValue> {
        let storage = IndexedDbStorage::open(&profile).await.map_err(to_js_err)?;
        Ok(Self {
            inner: Engine::new(storage, JsLlmEngine::default(), SystemClock),
        })
    }

    #[wasm_bindgen(js_name = dispatchJson)]
    pub async fn dispatch_json(&self, method: String, args_json: String) -> Result<String, JsValue> {
        self.dispatch_json_inner(&method, &args_json)
            .await
            .map_err(to_js_err)
    }

    /// Attach or clear a JS WebLLM (WebGPU) async function `(request) => Promise<string>`.
    #[wasm_bindgen(js_name = setWebLlmCallback)]
    pub fn set_webllm_callback(&self, cb: Option<Function>) {
        self.inner.llm().set_callback(cb);
    }

    #[wasm_bindgen(js_name = captureRaw)]
    pub async fn capture_raw(&self, text: String) -> Result<f64, JsValue> {
        let id = self.inner.capture_raw(&text).await.map_err(to_js_err)?;
        Ok(id as f64)
    }

    #[wasm_bindgen(js_name = seedSampleDay)]
    pub async fn seed_sample_day(&self, date: String) -> Result<bool, JsValue> {
        self.inner.seed_sample_day(&date).await.map_err(to_js_err)
    }

    #[wasm_bindgen(js_name = getDeskSnapshot)]
    pub async fn get_desk_snapshot(&self, date: String) -> Result<JsValue, JsValue> {
        let snap = self.inner.get_desk_snapshot(&date).await.map_err(to_js_err)?;
        to_js_val(&snap)
    }

    #[wasm_bindgen(js_name = importIcsFeed)]
    pub async fn import_ics_feed(
        &self,
        date: String,
        account_id: String,
        bucket: String,
        ics_text: String,
    ) -> Result<JsValue, JsValue> {
        let anchors = self
            .inner
            .import_ics_feed(&date, &account_id, Bucket::from_db(&bucket), &ics_text)
            .await
            .map_err(to_js_err)?;
        to_js_val(&anchors)
    }

    #[wasm_bindgen(js_name = computeOpenGaps)]
    pub async fn compute_open_gaps(&self, date: String) -> Result<JsValue, JsValue> {
        let gaps = self
            .inner
            .compute_open_gaps_for_day(&date)
            .await
            .map_err(to_js_err)?;
        to_js_val(&gaps)
    }

    #[wasm_bindgen(js_name = detectFireAlarms)]
    pub async fn detect_fire_alarms(&self, date: String) -> Result<JsValue, JsValue> {
        let alarms = self
            .inner
            .detect_fire_alarms(&date)
            .await
            .map_err(to_js_err)?;
        to_js_val(&alarms)
    }

    #[wasm_bindgen(js_name = submitIntake)]
    pub async fn submit_intake(
        &self,
        bundle_js: JsValue,
        answers_js: JsValue,
    ) -> Result<JsValue, JsValue> {
        let bundle: IntakeBundle = serde_wasm_bindgen::from_value(bundle_js)
            .map_err(|e| JsValue::from_str(&e.to_string()))?;
        let answers: Vec<ClarificationAnswer> = if answers_js.is_undefined() || answers_js.is_null()
        {
            Vec::new()
        } else {
            serde_wasm_bindgen::from_value(answers_js)
                .map_err(|e| JsValue::from_str(&e.to_string()))?
        };
        let outcome = self
            .inner
            .submit_intake(&bundle, &answers)
            .await
            .map_err(to_js_err)?;
        to_js_val(&outcome)
    }

    #[wasm_bindgen(js_name = onOpenNode)]
    pub async fn on_open_node(&self, item_id: f64) -> Result<bool, JsValue> {
        self.inner
            .on_open_node(item_id as i64)
            .await
            .map_err(to_js_err)
    }

    #[wasm_bindgen(js_name = runDecaySweep)]
    pub async fn run_decay_sweep(&self) -> Result<JsValue, JsValue> {
        let report = self.inner.run_decay_sweep().await.map_err(to_js_err)?;
        to_js_val(&report)
    }

    #[wasm_bindgen(js_name = fuzzySearch)]
    pub async fn fuzzy_search(&self, query: String, limit: usize) -> Result<JsValue, JsValue> {
        let hits = self
            .inner
            .fuzzy_search(&query, limit)
            .await
            .map_err(to_js_err)?;
        to_js_val(&hits)
    }

    #[wasm_bindgen(js_name = resolveSymbolSpans)]
    pub async fn resolve_symbol_spans(
        &self,
        self_item_id: f64,
        text: String,
    ) -> Result<JsValue, JsValue> {
        let spans = self
            .inner
            .resolve_symbol_spans(self_item_id as i64, &text)
            .await
            .map_err(to_js_err)?;
        to_js_val(&spans)
    }

    #[wasm_bindgen(js_name = findReferences)]
    pub async fn find_references(&self, target_item_id: f64) -> Result<JsValue, JsValue> {
        let refs = self
            .inner
            .find_references(target_item_id as i64)
            .await
            .map_err(to_js_err)?;
        to_js_val(&refs)
    }

    #[wasm_bindgen(js_name = killBet)]
    pub async fn kill_bet(&self, item_id: f64, reason: String) -> Result<JsValue, JsValue> {
        let rec = self
            .inner
            .kill_bet(item_id as i64, &reason)
            .await
            .map_err(to_js_err)?;
        to_js_val(&rec)
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use serde_json::json;

    #[tokio::test]
    async fn wasm_dispatch_json_and_snapshot_round_trip_work() {
        let engine = WasmEngine::new();
        let today = "2026-12-09";

        assert_eq!(
            engine
                .dispatch_json_inner("seedSampleDay", &json!({ "date": today }).to_string())
                .await
                .unwrap(),
            "true"
        );

        let snap_raw = engine
            .dispatch_json_inner("getDeskSnapshot", &json!({ "date": today }).to_string())
            .await
            .unwrap();
        let snap: serde_json::Value = serde_json::from_str(&snap_raw).unwrap();
        assert_eq!(snap["day_mode"], "WORK_DAY");
        assert_eq!(snap["energy_level"], "STEADY");
        let top = snap["top_three"].as_array().unwrap();
        assert!(!top.is_empty());
        let parent_id = top[0]["id"].as_i64().unwrap();

        // Ambiguous intake -> MCQ, then scoped intake -> AutoCreated under parent
        let mcq_raw = engine
            .dispatch_json_inner(
                "submitIntake",
                &json!({
                    "text": "General cleanup",
                    "scopedParentId": null,
                    "vaultProfile": "work",
                    "answers": {}
                })
                .to_string(),
            )
            .await
            .unwrap();
        let mcq: serde_json::Value = serde_json::from_str(&mcq_raw).unwrap();
        assert_eq!(mcq["kind"], "NeedsClarification");

        let target_raw = engine
            .dispatch_json_inner(
                "submitIntake",
                &json!({
                    "text": "Calibrate Beacon",
                    "scopedParentId": null,
                    "vaultProfile": "work",
                    "answers": { "area": "Deep Work", "placement": "Keep on Map" }
                })
                .to_string(),
            )
            .await
            .unwrap();
        let target: serde_json::Value = serde_json::from_str(&target_raw).unwrap();
        assert_eq!(target["kind"], "AutoCreated");
        let target_id = target["item_id"].as_i64().unwrap();

        let child_raw = engine
            .dispatch_json_inner(
                "submitIntake",
                &json!({
                    "text": "Scoped child node",
                    "scopedParentId": parent_id,
                    "vaultProfile": "work",
                    "answers": {}
                })
                .to_string(),
            )
            .await
            .unwrap();
        let child: serde_json::Value = serde_json::from_str(&child_raw).unwrap();
        let child_id = child["item_id"].as_i64().unwrap();

        // Passive approval + Node Card CRUD + aliases + UTF-16 LSP spans + backlinks
        assert_eq!(
            engine
                .dispatch_json_inner("onOpenNode", &json!({ "itemId": target_id }).to_string())
                .await
                .unwrap(),
            "true"
        );
        engine
            .dispatch_json_inner(
                "updateItemTitleAndNote",
                &json!({ "itemId": target_id, "title": "Beacon", "note": "Primary hub" })
                    .to_string(),
            )
            .await
            .unwrap();
        engine
            .dispatch_json_inner(
                "updateItemAliases",
                &json!({ "itemId": target_id, "aliases": ["LightTower"] }).to_string(),
            )
            .await
            .unwrap();

        let emoji_note = "🚀 Check Beacon and LightTower";
        engine
            .dispatch_json_inner(
                "updateItemTitleAndNote",
                &json!({
                    "itemId": child_id,
                    "title": "Scoped child node",
                    "note": emoji_note
                })
                .to_string(),
            )
            .await
            .unwrap();

        let spans_raw = engine
            .dispatch_json_inner(
                "resolveSymbolSpans",
                &json!({ "selfItemId": child_id, "text": emoji_note }).to_string(),
            )
            .await
            .unwrap();
        let spans: serde_json::Value = serde_json::from_str(&spans_raw).unwrap();
        assert_eq!(spans.as_array().unwrap().len(), 2);
        // Emoji is 2 UTF-16 code units + " Check " (7) = 9
        assert_eq!(spans[0]["start_index"], 9);
        assert_eq!(spans[0]["end_index"], 15);

        let refs_raw = engine
            .dispatch_json_inner(
                "findReferences",
                &json!({ "targetItemId": target_id }).to_string(),
            )
            .await
            .unwrap();
        assert_eq!(serde_json::from_str::<serde_json::Value>(&refs_raw).unwrap().as_array().unwrap().len(), 1);

        // Pin toggle + Decay / Recycle bin + killBet + snapshot reload check
        let bet_raw = engine
            .dispatch_json_inner(
                "addQuickItem",
                &json!({
                    "title": "Try audio note",
                    "bucket": "PASSION",
                    "domainLens": "BET",
                    "energyReq": "STEADY",
                    "importance": 2,
                    "estMinutes": 45,
                    "workspaceRef": null,
                    "waitingOn": null,
                    "riskiestBet": "People prefer voice"
                })
                .to_string(),
            )
            .await
            .unwrap();
        let bet_id: i64 = serde_json::from_str(&bet_raw).unwrap();

        let kill_raw = engine
            .dispatch_json_inner(
                "killBet",
                &json!({ "itemId": bet_id, "reason": "Noisy office environment" }).to_string(),
            )
            .await
            .unwrap();
        let kill_val: serde_json::Value = serde_json::from_str(&kill_raw).unwrap();
        assert_eq!(kill_val["item_id"], bet_id);

        let bin_raw = engine.dispatch_json_inner("listRecycleBin", "{}").await.unwrap();
        let bin: serde_json::Value = serde_json::from_str(&bin_raw).unwrap();
        assert_eq!(bin.as_array().unwrap().len(), 1);

        // Snapshot JSON round-trip mirrors IndexedDbStorage persistence
        let snapshot_json = serde_json::to_string(&engine.inner.storage().export_snapshot().unwrap()).unwrap();
        let restored_storage = IndexedDbStorage::in_memory("work");
        let parsed_snap: dun_blur_core::MemorySnapshot = serde_json::from_str(&snapshot_json).unwrap();
        restored_storage.load_snapshot(parsed_snap).unwrap();
        let restored_engine = Engine::new(restored_storage, JsLlmEngine::default(), SystemClock);
        assert_eq!(restored_engine.list_recycle_bin().await.unwrap().len(), 1);

        // Undo triage
        let dump_raw = engine
            .dispatch_json_inner("captureRaw", &json!({ "text": "Undo test" }).to_string())
            .await
            .unwrap();
        let dump_id: i64 = serde_json::from_str(&dump_raw).unwrap();
        engine
            .dispatch_json_inner(
                "triageRawDump",
                &json!({
                    "dumpId": dump_id,
                    "newState": "ACTION",
                    "promoteBucket": "WORK",
                    "promoteLens": "MAKER"
                })
                .to_string(),
            )
            .await
            .unwrap();
        engine
            .dispatch_json_inner("undoTriageRawDump", &json!({ "dumpId": dump_id }).to_string())
            .await
            .unwrap();

        engine
            .dispatch_json_inner("restoreFromRecycleBin", &json!({ "itemId": bet_id }).to_string())
            .await
            .unwrap();
        engine
            .dispatch_json_inner(
                "resolveRetentionCheck",
                &json!({ "itemId": target_id, "choice": "DELETE" }).to_string(),
            )
            .await
            .unwrap();
        let purged_raw = engine.dispatch_json_inner("emptyRecycleBin", "{}").await.unwrap();
        let purged: Vec<i64> = serde_json::from_str(&purged_raw).unwrap();
        assert_eq!(purged, vec![target_id]);
    }
}
