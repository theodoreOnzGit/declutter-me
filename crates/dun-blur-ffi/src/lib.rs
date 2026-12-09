use std::sync::Arc;

use dun_blur_core::{
    Bucket, CoreError, DayMode, DeskSnapshot, DomainLens, EnergyLevel, Item, ItemStatus,
    NewItemInput, NodeKind, RawDump, TimelineBlock, TimelineKind, TriageState, TursoEngine,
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
        }
    }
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
        }
    }
}

#[derive(uniffi::Object)]
pub struct DunBlurEngine {
    rt: Runtime,
    engine: TursoEngine,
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
        let snap = self.rt.block_on(self.engine.get_desk_snapshot(&date))?;
        Ok(snap.into())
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

    pub fn seed_sample_day(&self, date: String) -> Result<bool, FfiError> {
        Ok(self.rt.block_on(self.engine.seed_sample_day(&date))?)
    }
}
