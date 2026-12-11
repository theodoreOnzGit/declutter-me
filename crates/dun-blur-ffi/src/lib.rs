use std::collections::HashMap;
use std::sync::Arc;

use dun_blur_core::{
    BacklinkRef, Bucket, ClarificationAnswer, CoreError, DayMode, DeadBetRecord, DecayReviewKind,
    DecayReviewPrompt, DeskSnapshot, DomainLens, EnergyLevel, IntakeBundle, Item, ItemStatus,
    LifecycleState, NewItemInput, NodeKind, PathSegment, RawDump, RecycleBinEntry, RetentionChoice,
    TimelineBlock, TimelineKind, TriageOutcome, TriageState, TursoEngine,
};
use thiserror::Error;
use tokio::runtime::Runtime;

uniffi::setup_scaffolding!();

#[derive(Debug, Error, uniffi::Error)]
pub enum FfiError {
    #[error("Storage error: {detail}")]
    Storage { detail: String },
    #[error("Invalid input: {detail}")]
    InvalidInput { detail: String },
    #[error("Not found: {detail}")]
    NotFound { detail: String },
}

impl From<CoreError> for FfiError {
    fn from(err: CoreError) -> Self {
        match err {
            CoreError::Storage(detail) | CoreError::Llm(detail) => FfiError::Storage { detail },
            CoreError::InvalidInput(detail) => FfiError::InvalidInput { detail },
            CoreError::NotFound(detail) => FfiError::NotFound { detail },
        }
    }
}

#[derive(Debug, Clone, Copy, uniffi::Enum)]
pub enum FfiBucket {
    Family,
    Work,
    Passion,
    Friends,
}

impl From<Bucket> for FfiBucket {
    fn from(v: Bucket) -> Self {
        match v {
            Bucket::Family => FfiBucket::Family,
            Bucket::Work => FfiBucket::Work,
            Bucket::Passion => FfiBucket::Passion,
            Bucket::Friends => FfiBucket::Friends,
        }
    }
}

impl From<FfiBucket> for Bucket {
    fn from(v: FfiBucket) -> Self {
        match v {
            FfiBucket::Family => Bucket::Family,
            FfiBucket::Work => Bucket::Work,
            FfiBucket::Passion => Bucket::Passion,
            FfiBucket::Friends => Bucket::Friends,
        }
    }
}

#[derive(Debug, Clone, Copy, uniffi::Enum)]
pub enum FfiDomainLens {
    Maker,
    Manager,
    Bet,
}

impl From<DomainLens> for FfiDomainLens {
    fn from(v: DomainLens) -> Self {
        match v {
            DomainLens::Maker => FfiDomainLens::Maker,
            DomainLens::Manager => FfiDomainLens::Manager,
            DomainLens::Bet => FfiDomainLens::Bet,
        }
    }
}

impl From<FfiDomainLens> for DomainLens {
    fn from(v: FfiDomainLens) -> Self {
        match v {
            FfiDomainLens::Maker => DomainLens::Maker,
            FfiDomainLens::Manager => DomainLens::Manager,
            FfiDomainLens::Bet => DomainLens::Bet,
        }
    }
}

#[derive(Debug, Clone, Copy, uniffi::Enum)]
pub enum FfiNodeKind {
    Task,
    Evidence,
}

impl From<NodeKind> for FfiNodeKind {
    fn from(v: NodeKind) -> Self {
        match v {
            NodeKind::Task => FfiNodeKind::Task,
            NodeKind::Evidence => FfiNodeKind::Evidence,
        }
    }
}

impl From<FfiNodeKind> for NodeKind {
    fn from(v: FfiNodeKind) -> Self {
        match v {
            FfiNodeKind::Task => NodeKind::Task,
            FfiNodeKind::Evidence => NodeKind::Evidence,
        }
    }
}

#[derive(Debug, Clone, Copy, uniffi::Enum)]
pub enum FfiEnergyLevel {
    Deep,
    Steady,
    Low,
}

impl From<EnergyLevel> for FfiEnergyLevel {
    fn from(v: EnergyLevel) -> Self {
        match v {
            EnergyLevel::Deep => FfiEnergyLevel::Deep,
            EnergyLevel::Steady => FfiEnergyLevel::Steady,
            EnergyLevel::Low => FfiEnergyLevel::Low,
        }
    }
}

impl From<FfiEnergyLevel> for EnergyLevel {
    fn from(v: FfiEnergyLevel) -> Self {
        match v {
            FfiEnergyLevel::Deep => EnergyLevel::Deep,
            FfiEnergyLevel::Steady => EnergyLevel::Steady,
            FfiEnergyLevel::Low => EnergyLevel::Low,
        }
    }
}

#[derive(Debug, Clone, Copy, uniffi::Enum)]
pub enum FfiItemStatus {
    Active,
    Parked,
    WaitingOn,
    Done,
}

impl From<ItemStatus> for FfiItemStatus {
    fn from(v: ItemStatus) -> Self {
        match v {
            ItemStatus::Active => FfiItemStatus::Active,
            ItemStatus::Parked => FfiItemStatus::Parked,
            ItemStatus::WaitingOn => FfiItemStatus::WaitingOn,
            ItemStatus::Done => FfiItemStatus::Done,
        }
    }
}

impl From<FfiItemStatus> for ItemStatus {
    fn from(v: FfiItemStatus) -> Self {
        match v {
            FfiItemStatus::Active => ItemStatus::Active,
            FfiItemStatus::Parked => ItemStatus::Parked,
            FfiItemStatus::WaitingOn => ItemStatus::WaitingOn,
            FfiItemStatus::Done => ItemStatus::Done,
        }
    }
}

#[derive(Debug, Clone, Copy, uniffi::Enum)]
pub enum FfiDayMode {
    WorkDay,
    FamilyDay,
    Holiday,
    RestDay,
}

impl From<DayMode> for FfiDayMode {
    fn from(v: DayMode) -> Self {
        match v {
            DayMode::WorkDay => FfiDayMode::WorkDay,
            DayMode::FamilyDay => FfiDayMode::FamilyDay,
            DayMode::Holiday => FfiDayMode::Holiday,
            DayMode::RestDay => FfiDayMode::RestDay,
        }
    }
}

impl From<FfiDayMode> for DayMode {
    fn from(v: FfiDayMode) -> Self {
        match v {
            FfiDayMode::WorkDay => DayMode::WorkDay,
            FfiDayMode::FamilyDay => DayMode::FamilyDay,
            FfiDayMode::Holiday => DayMode::Holiday,
            FfiDayMode::RestDay => DayMode::RestDay,
        }
    }
}

#[derive(Debug, Clone, Copy, uniffi::Enum)]
pub enum FfiTimelineKind {
    HardAnchor,
    FluidDraft,
    FluidAccepted,
}

impl From<TimelineKind> for FfiTimelineKind {
    fn from(v: TimelineKind) -> Self {
        match v {
            TimelineKind::HardAnchor => FfiTimelineKind::HardAnchor,
            TimelineKind::FluidDraft => FfiTimelineKind::FluidDraft,
            TimelineKind::FluidAccepted => FfiTimelineKind::FluidAccepted,
        }
    }
}

#[derive(Debug, Clone, Copy, uniffi::Enum)]
pub enum FfiTriageState {
    Untriaged,
    Fyi,
    Decision,
    Action,
}

impl From<TriageState> for FfiTriageState {
    fn from(v: TriageState) -> Self {
        match v {
            TriageState::Untriaged => FfiTriageState::Untriaged,
            TriageState::Fyi => FfiTriageState::Fyi,
            TriageState::Decision => FfiTriageState::Decision,
            TriageState::Action => FfiTriageState::Action,
        }
    }
}

impl From<FfiTriageState> for TriageState {
    fn from(v: FfiTriageState) -> Self {
        match v {
            FfiTriageState::Untriaged => TriageState::Untriaged,
            FfiTriageState::Fyi => TriageState::Fyi,
            FfiTriageState::Decision => TriageState::Decision,
            FfiTriageState::Action => TriageState::Action,
        }
    }
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiRawDump {
    pub id: i64,
    pub content: String,
    pub triage_state: FfiTriageState,
    pub linked_item: Option<i64>,
    pub created_at: String,
}

impl From<RawDump> for FfiRawDump {
    fn from(v: RawDump) -> Self {
        Self {
            id: v.id,
            content: v.content,
            triage_state: v.triage_state.into(),
            linked_item: v.linked_item,
            created_at: v.created_at,
        }
    }
}

#[derive(Debug, Clone, Copy, uniffi::Enum)]
pub enum FfiLifecycleState {
    Unreviewed,
    Active,
    Permanent,
    RecycleBin,
}

impl From<LifecycleState> for FfiLifecycleState {
    fn from(v: LifecycleState) -> Self {
        match v {
            LifecycleState::Unreviewed => FfiLifecycleState::Unreviewed,
            LifecycleState::Active => FfiLifecycleState::Active,
            LifecycleState::Permanent => FfiLifecycleState::Permanent,
            LifecycleState::RecycleBin => FfiLifecycleState::RecycleBin,
        }
    }
}

#[derive(Debug, Clone, Copy, uniffi::Enum)]
pub enum FfiRetentionChoice {
    Delete,
    Defer60Days,
    Defer2Years,
    MakePermanent,
}

impl From<FfiRetentionChoice> for RetentionChoice {
    fn from(v: FfiRetentionChoice) -> Self {
        match v {
            FfiRetentionChoice::Delete => RetentionChoice::Delete,
            FfiRetentionChoice::Defer60Days => RetentionChoice::Defer60Days,
            FfiRetentionChoice::Defer2Years => RetentionChoice::Defer2Years,
            FfiRetentionChoice::MakePermanent => RetentionChoice::MakePermanent,
        }
    }
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiItem {
    pub id: i64,
    pub title: String,
    pub bucket: FfiBucket,
    pub domain_lens: FfiDomainLens,
    pub node_kind: FfiNodeKind,
    pub energy_req: FfiEnergyLevel,
    pub importance: i32,
    pub pinned: bool,
    pub status: FfiItemStatus,
    pub waiting_on: Option<String>,
    pub riskiest_bet: Option<String>,
    pub breadcrumb: Option<String>,
    pub workspace_ref: Option<String>,
    pub due_at: Option<String>,
    pub est_minutes: i32,
    pub last_touched_at: String,
    pub freshness: f32,
    pub lifecycle_state: FfiLifecycleState,
    pub parent_id: Option<i64>,
    pub aliases: Vec<String>,
    /// Whole days until the retention check is due (`None` for UNREVIEWED / PERMANENT).
    pub days_until_expiry: Option<i32>,
}

impl From<Item> for FfiItem {
    fn from(v: Item) -> Self {
        Self {
            id: v.id,
            title: v.title,
            bucket: v.bucket.into(),
            domain_lens: v.domain_lens.into(),
            node_kind: v.node_kind.into(),
            energy_req: v.energy_req.into(),
            importance: v.importance,
            pinned: v.pinned,
            status: v.status.into(),
            waiting_on: v.waiting_on,
            riskiest_bet: v.riskiest_bet,
            breadcrumb: v.breadcrumb,
            workspace_ref: v.workspace_ref,
            due_at: v.due_at,
            est_minutes: v.est_minutes,
            last_touched_at: v.last_touched_at,
            freshness: v.freshness,
            lifecycle_state: v.lifecycle_state.into(),
            parent_id: v.parent_id,
            aliases: v.aliases,
            days_until_expiry: None,
        }
    }
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiPathSegment {
    pub item_id: i64,
    pub title: String,
}

impl From<PathSegment> for FfiPathSegment {
    fn from(v: PathSegment) -> Self {
        Self {
            item_id: v.item_id,
            title: v.title,
        }
    }
}

/// LSP symbol span. Indices are UTF-16 code-unit offsets so Kotlin `String` slicing works.
#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiSymbolSpan {
    pub start_index: u32,
    pub end_index: u32,
    pub target_item_id: i64,
    pub matched_text: String,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiBacklinkRef {
    pub source_item_id: i64,
    pub source_title: String,
    pub snippet: String,
}

impl From<BacklinkRef> for FfiBacklinkRef {
    fn from(v: BacklinkRef) -> Self {
        Self {
            source_item_id: v.source_item_id,
            source_title: v.source_title,
            snippet: v.snippet,
        }
    }
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiDecayReviewPrompt {
    pub item_id: i64,
    pub title: String,
    pub is_unreviewed: bool,
    pub age_days: i32,
}

impl From<DecayReviewPrompt> for FfiDecayReviewPrompt {
    fn from(v: DecayReviewPrompt) -> Self {
        Self {
            item_id: v.item_id,
            title: v.title,
            is_unreviewed: v.kind == DecayReviewKind::Unreviewed7Day,
            age_days: v.age_days as i32,
        }
    }
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiRecycleBinEntry {
    pub item_id: i64,
    pub title: String,
    pub days_remaining: i32,
}

impl From<RecycleBinEntry> for FfiRecycleBinEntry {
    fn from(v: RecycleBinEntry) -> Self {
        Self {
            item_id: v.item_id,
            title: v.title,
            days_remaining: v.days_remaining as i32,
        }
    }
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiClarificationQuestion {
    pub id: String,
    pub prompt: String,
    pub options: Vec<String>,
    pub allow_other: bool,
}

#[derive(Debug, Clone, uniffi::Enum)]
pub enum FfiIntakeOutcome {
    NeedsClarification { questions: Vec<FfiClarificationQuestion> },
    AutoCreated { item_id: i64, title: String },
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiDeadBetRecord {
    pub item_id: i64,
    pub title: String,
    pub riskiest_bet: Option<String>,
    pub kill_reason: String,
    pub killed_at: String,
}

impl From<DeadBetRecord> for FfiDeadBetRecord {
    fn from(v: DeadBetRecord) -> Self {
        Self {
            item_id: v.item_id,
            title: v.title,
            riskiest_bet: v.riskiest_bet,
            kill_reason: v.kill_reason,
            killed_at: v.killed_at,
        }
    }
}

fn byte_to_utf16(text: &str, byte: usize) -> u32 {
    let mut b = byte.min(text.len());
    while b > 0 && !text.is_char_boundary(b) {
        b -= 1;
    }
    text[..b].encode_utf16().count() as u32
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiTimelineBlock {
    pub id: String,
    pub fluid_block_id: Option<i64>,
    pub item_id: Option<i64>,
    pub title: String,
    pub bucket: FfiBucket,
    pub domain_lens: Option<FfiDomainLens>,
    pub start_at: String,
    pub end_at: String,
    pub kind: FfiTimelineKind,
}

impl From<TimelineBlock> for FfiTimelineBlock {
    fn from(v: TimelineBlock) -> Self {
        Self {
            id: v.id,
            fluid_block_id: v.fluid_block_id,
            item_id: v.item_id,
            title: v.title,
            bucket: v.bucket.into(),
            domain_lens: v.domain_lens.map(Into::into),
            start_at: v.start_at,
            end_at: v.end_at,
            kind: v.kind.into(),
        }
    }
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiDeskSnapshot {
    pub date: String,
    pub day_mode: FfiDayMode,
    pub energy_level: FfiEnergyLevel,
    pub briefing_completed: bool,
    pub top_three: Vec<FfiItem>,
    pub timeline: Vec<FfiTimelineBlock>,
    pub vault_items: Vec<FfiItem>,
    pub vault_count: u32,
    pub pending_decisions: Vec<FfiRawDump>,
    pub total_raw_dumps: u32,
    pub due_decay_reviews: Vec<FfiDecayReviewPrompt>,
    pub recycle_bin_count: u32,
}

impl From<DeskSnapshot> for FfiDeskSnapshot {
    fn from(v: DeskSnapshot) -> Self {
        Self {
            date: v.date,
            day_mode: v.day_mode.into(),
            energy_level: v.energy_level.into(),
            briefing_completed: v.briefing_completed,
            top_three: v.top_three.into_iter().map(Into::into).collect(),
            timeline: v.timeline.into_iter().map(Into::into).collect(),
            vault_items: v.vault_items.into_iter().map(Into::into).collect(),
            vault_count: v.vault_count,
            pending_decisions: v.pending_decisions.into_iter().map(Into::into).collect(),
            total_raw_dumps: v.total_raw_dumps,
            due_decay_reviews: Vec::new(),
            recycle_bin_count: 0,
        }
    }
}

#[derive(uniffi::Object)]
pub struct DunBlurEngine {
    rt: Runtime,
    engine: TursoEngine,
}

impl DunBlurEngine {
    fn map_item(&self, item: Item) -> FfiItem {
        let days_until_expiry = if item.lifecycle_state == LifecycleState::Active {
            item.expires_at
                .as_deref()
                .and_then(|exp| self.engine.days_until(exp))
                .map(|d| d.clamp(i32::MIN as i64, i32::MAX as i64) as i32)
        } else {
            None
        };
        let mut ffi: FfiItem = item.into();
        ffi.days_until_expiry = days_until_expiry;
        ffi
    }
}

#[uniffi::export]
impl DunBlurEngine {
    #[uniffi::constructor]
    pub fn open(db_path: String) -> Result<Arc<Self>, FfiError> {
        let rt = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .map_err(|e| FfiError::Storage {
                detail: e.to_string(),
            })?;
        let engine = rt.block_on(TursoEngine::open(&db_path))?;
        Ok(Arc::new(Self { rt, engine }))
    }

    pub fn capture_raw(&self, text: String) -> Result<i64, FfiError> {
        Ok(self.rt.block_on(self.engine.capture_raw(&text))?)
    }

    pub fn add_quick_item(
        &self,
        title: String,
        bucket: FfiBucket,
        domain_lens: FfiDomainLens,
        energy_req: FfiEnergyLevel,
        importance: i32,
        est_minutes: i32,
        workspace_ref: Option<String>,
        waiting_on: Option<String>,
        riskiest_bet: Option<String>,
    ) -> Result<i64, FfiError> {
        let input = NewItemInput {
            title,
            bucket: bucket.into(),
            domain_lens: domain_lens.into(),
            node_kind: NodeKind::Task,
            energy_req: energy_req.into(),
            importance,
            pinned: false,
            waiting_on,
            riskiest_bet,
            breadcrumb: None,
            workspace_ref,
            due_at: None,
            est_minutes,
        };
        Ok(self.rt.block_on(self.engine.add_item(input))?)
    }

    pub fn get_desk_snapshot(&self, date: String) -> Result<FfiDeskSnapshot, FfiError> {
        self.rt.block_on(async {
            // Expiry & sweep worker runs on every Desk refresh (cheap; purges 30-day-old bin items).
            let sweep = self.engine.run_decay_sweep().await?;
            let bin = self.engine.list_recycle_bin().await?;
            let snap = self.engine.get_desk_snapshot(&date).await?;
            let top_three = snap.top_three.iter().cloned().map(|i| self.map_item(i)).collect();
            let vault_items = snap.vault_items.iter().cloned().map(|i| self.map_item(i)).collect();
            let mut out: FfiDeskSnapshot = snap.into();
            out.top_three = top_three;
            out.vault_items = vault_items;
            out.due_decay_reviews = sweep.due_reviews.into_iter().map(Into::into).collect();
            out.recycle_bin_count = bin.len() as u32;
            Ok(out)
        })
    }

    pub fn set_day_mode(&self, date: String, mode: FfiDayMode) -> Result<(), FfiError> {
        self.rt
            .block_on(self.engine.set_day_mode(&date, mode.into()))?;
        Ok(())
    }

    pub fn set_energy(&self, date: String, energy: FfiEnergyLevel) -> Result<(), FfiError> {
        self.rt
            .block_on(self.engine.set_energy(&date, energy.into()))?;
        Ok(())
    }

    pub fn complete_briefing(&self, date: String) -> Result<(), FfiError> {
        self.rt.block_on(self.engine.complete_briefing(&date))?;
        Ok(())
    }

    pub fn accept_fluid_block(&self, block_id: i64) -> Result<(), FfiError> {
        self.rt
            .block_on(self.engine.accept_fluid_block(block_id))?;
        Ok(())
    }

    pub fn veto_fluid_block(&self, date: String, block_id: i64) -> Result<(), FfiError> {
        self.rt
            .block_on(self.engine.veto_fluid_block(&date, block_id))?;
        Ok(())
    }

    pub fn unveto_fluid_block(&self, block_id: i64) -> Result<(), FfiError> {
        self.rt
            .block_on(self.engine.unveto_fluid_block(block_id))?;
        Ok(())
    }

    pub fn save_breadcrumb(&self, item_id: i64, sentence: String) -> Result<(), FfiError> {
        self.rt
            .block_on(self.engine.save_breadcrumb(item_id, &sentence))?;
        Ok(())
    }

    pub fn complete_item(&self, item_id: i64) -> Result<(), FfiError> {
        self.rt.block_on(self.engine.complete_item(item_id))?;
        Ok(())
    }

    pub fn set_item_status(&self, item_id: i64, status: FfiItemStatus) -> Result<(), FfiError> {
        self.rt
            .block_on(self.engine.set_item_status(item_id, status.into()))?;
        Ok(())
    }

    pub fn triage_raw_dump(
        &self,
        dump_id: i64,
        new_state: FfiTriageState,
        promote_bucket: Option<FfiBucket>,
        promote_lens: Option<FfiDomainLens>,
    ) -> Result<Option<i64>, FfiError> {
        let linked = self.rt.block_on(self.engine.triage_raw_dump(
            dump_id,
            new_state.into(),
            promote_bucket.map(Into::into),
            promote_lens.map(Into::into),
        ))?;
        Ok(linked)
    }

    pub fn undo_triage_raw_dump(&self, dump_id: i64) -> Result<(), FfiError> {
        self.rt
            .block_on(self.engine.undo_triage_raw_dump(dump_id))?;
        Ok(())
    }

    pub fn on_open_node(&self, item_id: i64) -> Result<bool, FfiError> {
        Ok(self.rt.block_on(self.engine.on_open_node(item_id))?)
    }

    pub fn update_item_title_and_note(
        &self,
        item_id: i64,
        title: String,
        note: String,
    ) -> Result<(), FfiError> {
        self.rt
            .block_on(self.engine.update_item_title_and_note(item_id, &title, &note))?;
        Ok(())
    }

    pub fn reparent_item(
        &self,
        item_id: i64,
        new_parent_id: Option<i64>,
    ) -> Result<(), FfiError> {
        self.rt
            .block_on(self.engine.reparent_item(item_id, new_parent_id))?;
        Ok(())
    }

    pub fn update_item_aliases(&self, item_id: i64, aliases: Vec<String>) -> Result<(), FfiError> {
        self.rt
            .block_on(self.engine.update_item_aliases(item_id, &aliases))?;
        Ok(())
    }

    pub fn toggle_pin_to_desk(&self, item_id: i64) -> Result<bool, FfiError> {
        Ok(self.rt.block_on(self.engine.toggle_pin_to_desk(item_id))?)
    }

    pub fn get_parent_path(&self, item_id: i64) -> Result<Vec<FfiPathSegment>, FfiError> {
        let path = self.rt.block_on(self.engine.get_parent_path(item_id))?;
        Ok(path.into_iter().map(Into::into).collect())
    }

    pub fn resolve_symbol_spans(
        &self,
        self_item_id: i64,
        text: String,
    ) -> Result<Vec<FfiSymbolSpan>, FfiError> {
        let spans = self
            .rt
            .block_on(self.engine.resolve_symbol_spans(self_item_id, &text))?;
        Ok(spans
            .into_iter()
            .map(|s| FfiSymbolSpan {
                start_index: byte_to_utf16(&text, s.start_byte),
                end_index: byte_to_utf16(&text, s.end_byte),
                target_item_id: s.target_item_id,
                matched_text: s.matched_text,
            })
            .collect())
    }

    pub fn find_references(&self, target_item_id: i64) -> Result<Vec<FfiBacklinkRef>, FfiError> {
        let refs = self.rt.block_on(self.engine.find_references(target_item_id))?;
        Ok(refs.into_iter().map(Into::into).collect())
    }

    pub fn resolve_unreviewed_check(
        &self,
        item_id: i64,
        still_important: bool,
    ) -> Result<(), FfiError> {
        self.rt
            .block_on(self.engine.resolve_unreviewed_check(item_id, still_important))?;
        Ok(())
    }

    pub fn resolve_retention_check(
        &self,
        item_id: i64,
        choice: FfiRetentionChoice,
    ) -> Result<(), FfiError> {
        self.rt
            .block_on(self.engine.resolve_retention_check(item_id, choice.into()))?;
        Ok(())
    }

    pub fn list_recycle_bin(&self) -> Result<Vec<FfiRecycleBinEntry>, FfiError> {
        let entries = self.rt.block_on(self.engine.list_recycle_bin())?;
        Ok(entries.into_iter().map(Into::into).collect())
    }

    pub fn restore_from_recycle_bin(&self, item_id: i64) -> Result<(), FfiError> {
        self.rt
            .block_on(self.engine.restore_from_recycle_bin(item_id))?;
        Ok(())
    }

    pub fn empty_recycle_bin(&self) -> Result<Vec<i64>, FfiError> {
        Ok(self.rt.block_on(self.engine.empty_recycle_bin())?)
    }

    pub fn submit_intake(
        &self,
        text: String,
        scoped_parent_id: Option<i64>,
        vault_profile: String,
        answers: HashMap<String, String>,
    ) -> Result<FfiIntakeOutcome, FfiError> {
        let bundle = IntakeBundle {
            text: Some(text),
            attachments: Vec::new(),
            scoped_parent_id,
            vault_profile,
        };
        let clar_answers: Vec<ClarificationAnswer> = answers
            .into_iter()
            .map(|(question_id, selected)| ClarificationAnswer {
                question_id,
                selected,
            })
            .collect();
        let outcome = self
            .rt
            .block_on(self.engine.submit_intake(&bundle, &clar_answers))?;
        Ok(match outcome {
            TriageOutcome::NeedsClarification { questions } => {
                FfiIntakeOutcome::NeedsClarification {
                    questions: questions
                        .into_iter()
                        .map(|q| FfiClarificationQuestion {
                            id: q.id,
                            prompt: q.prompt,
                            options: q.options,
                            allow_other: q.allow_other,
                        })
                        .collect(),
                }
            }
            TriageOutcome::AutoCreated { item_id, title, .. } => {
                FfiIntakeOutcome::AutoCreated { item_id, title }
            }
        })
    }

    pub fn kill_bet(&self, item_id: i64, reason: String) -> Result<FfiDeadBetRecord, FfiError> {
        let record = self.rt.block_on(self.engine.kill_bet(item_id, &reason))?;
        Ok(record.into())
    }

    pub fn seed_sample_day(&self, date: String) -> Result<bool, FfiError> {
        Ok(self.rt.block_on(self.engine.seed_sample_day(&date))?)
    }

    pub fn export_mindmap_toml(&self, vault_name: String) -> Result<String, FfiError> {
        Ok(self.rt.block_on(self.engine.export_mindmap_toml(&vault_name))?)
    }

    pub fn import_mindmap_toml(&self, raw_toml: String) -> Result<u32, FfiError> {
        Ok(self.rt.block_on(self.engine.import_mindmap_toml(&raw_toml))?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ffi_full_task_set_3_and_undo_surface_works() {
        let engine = DunBlurEngine::open(":memory:".into()).unwrap();
        let today = "2026-12-09".to_string();
        assert!(engine.seed_sample_day(today.clone()).unwrap());

        // 1. Initial snapshot includes lifecycle metadata & expiry calculation
        let snap0 = engine.get_desk_snapshot(today.clone()).unwrap();
        assert!(!snap0.top_three.is_empty());
        assert_eq!(snap0.recycle_bin_count, 0);
        let parent_id = snap0.top_three[0].id;
        assert_eq!(snap0.top_three[0].lifecycle_state as i32, FfiLifecycleState::Active as i32);
        assert_eq!(snap0.top_three[0].days_until_expiry, Some(60));

        // 2. Ambiguous intake asks MCQ, then answering auto-creates UNREVIEWED item
        let mcq = engine
            .submit_intake("Misc errands".into(), None, "work".into(), HashMap::new())
            .unwrap();
        match mcq {
            FfiIntakeOutcome::NeedsClarification { questions } => {
                assert!(!questions.is_empty());
            }
            other => panic!("expected NeedsClarification, got {other:?}"),
        }

        let mut answers = HashMap::new();
        answers.insert("area".into(), "Deep Work".into());
        answers.insert("placement".into(), "Keep on Map".into());
        let created = engine
            .submit_intake(
                "Calibrate Beacon".into(),
                None,
                "work".into(),
                answers,
            )
            .unwrap();
        let target_id = match created {
            FfiIntakeOutcome::AutoCreated { item_id, .. } => item_id,
            other => panic!("expected AutoCreated, got {other:?}"),
        };

        // 3. Scoped intake immediately attaches under parent
        let scoped = engine
            .submit_intake(
                "Child task under parent".into(),
                Some(parent_id),
                "work".into(),
                HashMap::new(),
            )
            .unwrap();
        let child_id = match scoped {
            FfiIntakeOutcome::AutoCreated { item_id, .. } => item_id,
            other => panic!("expected scoped AutoCreated, got {other:?}"),
        };
        let path = engine.get_parent_path(child_id).unwrap();
        assert_eq!(path.len(), 1);
        assert_eq!(path[0].item_id, parent_id);

        // 4. Passive approval on open + title/note + aliases + UTF-16 LSP spans + backlinks
        assert!(engine.on_open_node(target_id).unwrap());
        assert!(!engine.on_open_node(target_id).unwrap());

        engine
            .update_item_title_and_note(target_id, "Beacon".into(), "Main lab beacon node".into())
            .unwrap();
        engine
            .update_item_aliases(target_id, vec!["LightTower".into()])
            .unwrap();

        let note_with_emoji = "🚀 Check Beacon and LightTower today.".to_string();
        engine
            .update_item_title_and_note(
                child_id,
                "Child task under parent".into(),
                note_with_emoji.clone(),
            )
            .unwrap();

        let spans = engine
            .resolve_symbol_spans(child_id, note_with_emoji.clone())
            .unwrap();
        assert_eq!(spans.len(), 2);
        let utf16: Vec<u16> = note_with_emoji.encode_utf16().collect();
        let slice0 = String::from_utf16(
            &utf16[spans[0].start_index as usize..spans[0].end_index as usize],
        )
        .unwrap();
        let slice1 = String::from_utf16(
            &utf16[spans[1].start_index as usize..spans[1].end_index as usize],
        )
        .unwrap();
        assert_eq!(slice0, "Beacon");
        assert_eq!(slice1, "LightTower");

        let refs = engine.find_references(target_id).unwrap();
        assert_eq!(refs.len(), 1);
        assert_eq!(refs[0].source_item_id, child_id);

        // 5. Reparent + toggle Pin-to-Desk
        engine.reparent_item(child_id, Some(target_id)).unwrap();
        let new_path = engine.get_parent_path(child_id).unwrap();
        assert_eq!(new_path[0].item_id, target_id);

        assert!(engine.toggle_pin_to_desk(child_id).unwrap());
        assert!(!engine.toggle_pin_to_desk(child_id).unwrap());

        // 6. Veto + Unveto fluid block
        let draft = snap0
            .timeline
            .iter()
            .find(|b| matches!(b.kind, FfiTimelineKind::FluidDraft))
            .expect("expected FluidDraft");
        let fb_id = draft.fluid_block_id.unwrap();
        engine.veto_fluid_block(today.clone(), fb_id).unwrap();
        engine.unveto_fluid_block(fb_id).unwrap();
        let snap_after_unveto = engine.get_desk_snapshot(today.clone()).unwrap();
        assert!(
            snap_after_unveto
                .timeline
                .iter()
                .any(|b| b.fluid_block_id == Some(fb_id))
        );

        // 7. Capture raw + triage + undo triage
        let dump_id = engine.capture_raw("FFI triage test".into()).unwrap();
        let promoted = engine
            .triage_raw_dump(
                dump_id,
                FfiTriageState::Action,
                Some(FfiBucket::Work),
                Some(FfiDomainLens::Manager),
            )
            .unwrap();
        assert!(promoted.is_some());
        engine.undo_triage_raw_dump(dump_id).unwrap();

        // 8. Retention Delete + Recycle Bin list + restore + delete + empty
        engine
            .resolve_retention_check(target_id, FfiRetentionChoice::Delete)
            .unwrap();
        let bin1 = engine.list_recycle_bin().unwrap();
        assert_eq!(bin1.len(), 1);
        assert_eq!(bin1[0].item_id, target_id);
        let snap_bin = engine.get_desk_snapshot(today.clone()).unwrap();
        assert_eq!(snap_bin.recycle_bin_count, 1);

        engine.restore_from_recycle_bin(target_id).unwrap();
        assert!(engine.list_recycle_bin().unwrap().is_empty());

        // Also test unreviewed discard -> recycle bin -> empty_recycle_bin
        engine.resolve_unreviewed_check(child_id, false).unwrap();
        assert_eq!(engine.list_recycle_bin().unwrap().len(), 1);
        let purged = engine.empty_recycle_bin().unwrap();
        assert_eq!(purged, vec![child_id]);
        assert!(engine.list_recycle_bin().unwrap().is_empty());
        // 9. kill_bet logs rationale as FYI and moves item into Recycle Bin
        let bet_id = engine
            .add_quick_item(
                "Test voice capture".into(),
                FfiBucket::Passion,
                FfiDomainLens::Bet,
                FfiEnergyLevel::Steady,
                2,
                45,
                None,
                None,
                Some("Users prefer voice".into()),
            )
            .unwrap();
        let killed = engine
            .kill_bet(bet_id, "Users felt awkward speaking aloud".into())
            .unwrap();
        assert_eq!(killed.item_id, bet_id);
        assert!(killed.kill_reason.contains("awkward"));
        assert_eq!(engine.list_recycle_bin().unwrap().len(), 1);
        engine.empty_recycle_bin().unwrap();
    }
}
