use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Bucket {
    Family,
    Work,
    Passion,
    Friends,
}

impl Bucket {
    pub fn as_str(&self) -> &'static str {
        match self {
            Bucket::Family => "FAMILY",
            Bucket::Work => "WORK",
            Bucket::Passion => "PASSION",
            Bucket::Friends => "FRIENDS",
        }
    }

    pub fn from_db(s: &str) -> Self {
        match s.to_ascii_uppercase().as_str() {
            "FAMILY" => Bucket::Family,
            "WORK" => Bucket::Work,
            "PASSION" => Bucket::Passion,
            "FRIENDS" => Bucket::Friends,
            _ => Bucket::Work,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DomainLens {
    Maker,
    Manager,
    Bet,
}

impl DomainLens {
    pub fn as_str(&self) -> &'static str {
        match self {
            DomainLens::Maker => "MAKER",
            DomainLens::Manager => "MANAGER",
            DomainLens::Bet => "BET",
        }
    }

    pub fn from_db(s: &str) -> Self {
        match s.to_ascii_uppercase().as_str() {
            "MAKER" => DomainLens::Maker,
            "BET" => DomainLens::Bet,
            _ => DomainLens::Manager,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum NodeKind {
    Task,
    Evidence,
}

impl NodeKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            NodeKind::Task => "TASK",
            NodeKind::Evidence => "EVIDENCE",
        }
    }

    pub fn from_db(s: &str) -> Self {
        match s.to_ascii_uppercase().as_str() {
            "EVIDENCE" => NodeKind::Evidence,
            _ => NodeKind::Task,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EnergyLevel {
    Deep,
    Steady,
    Low,
}

impl EnergyLevel {
    pub fn as_str(&self) -> &'static str {
        match self {
            EnergyLevel::Deep => "DEEP",
            EnergyLevel::Steady => "STEADY",
            EnergyLevel::Low => "LOW",
        }
    }

    pub fn from_db(s: &str) -> Self {
        match s.to_ascii_uppercase().as_str() {
            "DEEP" => EnergyLevel::Deep,
            "LOW" => EnergyLevel::Low,
            _ => EnergyLevel::Steady,
        }
    }

    pub fn rank_value(&self) -> i32 {
        match self {
            EnergyLevel::Deep => 3,
            EnergyLevel::Steady => 2,
            EnergyLevel::Low => 1,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ItemStatus {
    Active,
    Parked,
    WaitingOn,
    Done,
}

impl ItemStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            ItemStatus::Active => "ACTIVE",
            ItemStatus::Parked => "PARKED",
            ItemStatus::WaitingOn => "WAITING_ON",
            ItemStatus::Done => "DONE",
        }
    }

    pub fn from_db(s: &str) -> Self {
        match s.to_ascii_uppercase().as_str() {
            "PARKED" => ItemStatus::Parked,
            "WAITING_ON" => ItemStatus::WaitingOn,
            "DONE" => ItemStatus::Done,
            _ => ItemStatus::Active,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DayMode {
    WorkDay,
    FamilyDay,
    Holiday,
    RestDay,
}

impl DayMode {
    pub fn as_str(&self) -> &'static str {
        match self {
            DayMode::WorkDay => "WORK_DAY",
            DayMode::FamilyDay => "FAMILY_DAY",
            DayMode::Holiday => "HOLIDAY",
            DayMode::RestDay => "REST_DAY",
        }
    }

    pub fn from_db(s: &str) -> Self {
        match s.to_ascii_uppercase().as_str() {
            "FAMILY_DAY" => DayMode::FamilyDay,
            "HOLIDAY" => DayMode::Holiday,
            "REST_DAY" => DayMode::RestDay,
            _ => DayMode::WorkDay,
        }
    }

    pub fn is_bucket_on_duty(&self, bucket: Bucket) -> bool {
        match self {
            DayMode::WorkDay => matches!(bucket, Bucket::Work | Bucket::Passion),
            DayMode::FamilyDay => matches!(bucket, Bucket::Family | Bucket::Friends),
            DayMode::Holiday => matches!(bucket, Bucket::Family | Bucket::Friends | Bucket::Passion),
            DayMode::RestDay => matches!(bucket, Bucket::Passion | Bucket::Family),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BlockState {
    Draft,
    Accepted,
    Vetoed,
}

impl BlockState {
    pub fn as_str(&self) -> &'static str {
        match self {
            BlockState::Draft => "DRAFT",
            BlockState::Accepted => "ACCEPTED",
            BlockState::Vetoed => "VETOED",
        }
    }

    pub fn from_db(s: &str) -> Self {
        match s.to_ascii_uppercase().as_str() {
            "ACCEPTED" => BlockState::Accepted,
            "VETOED" => BlockState::Vetoed,
            _ => BlockState::Draft,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TriageState {
    Untriaged,
    Fyi,
    Decision,
    Action,
}

impl TriageState {
    pub fn as_str(&self) -> &'static str {
        match self {
            TriageState::Untriaged => "UNTRIAGED",
            TriageState::Fyi => "FYI",
            TriageState::Decision => "DECISION",
            TriageState::Action => "ACTION",
        }
    }

    pub fn from_db(s: &str) -> Self {
        match s.to_ascii_uppercase().as_str() {
            "FYI" => TriageState::Fyi,
            "DECISION" => TriageState::Decision,
            "ACTION" => TriageState::Action,
            _ => TriageState::Untriaged,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RawDump {
    pub id: i64,
    pub content: String,
    pub triage_state: TriageState,
    pub linked_item: Option<i64>,
    pub created_at: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum LifecycleState {
    Unreviewed,
    Active,
    Permanent,
    RecycleBin,
}

impl LifecycleState {
    pub fn as_str(&self) -> &'static str {
        match self {
            LifecycleState::Unreviewed => "UNREVIEWED",
            LifecycleState::Active => "ACTIVE",
            LifecycleState::Permanent => "PERMANENT",
            LifecycleState::RecycleBin => "RECYCLE_BIN",
        }
    }

    pub fn from_db(s: &str) -> Self {
        match s.to_ascii_uppercase().as_str() {
            "UNREVIEWED" => LifecycleState::Unreviewed,
            "PERMANENT" => LifecycleState::Permanent,
            "RECYCLE_BIN" => LifecycleState::RecycleBin,
            _ => LifecycleState::Active,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RetentionChoice {
    Delete,
    Defer60Days,
    Defer2Years,
    MakePermanent,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DecayReviewKind {
    Unreviewed7Day,
    ActiveExpired,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DecayReviewPrompt {
    pub item_id: i64,
    pub title: String,
    pub kind: DecayReviewKind,
    pub age_days: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SweepReport {
    pub due_reviews: Vec<DecayReviewPrompt>,
    pub purged_item_ids: Vec<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecycleBinEntry {
    pub item_id: i64,
    pub title: String,
    pub deleted_at: String,
    pub days_remaining: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Item {
    pub id: i64,
    pub title: String,
    pub bucket: Bucket,
    pub domain_lens: DomainLens,
    pub node_kind: NodeKind,
    pub energy_req: EnergyLevel,
    pub importance: i32,
    pub pinned: bool,
    pub status: ItemStatus,
    pub waiting_on: Option<String>,
    pub riskiest_bet: Option<String>,
    pub breadcrumb: Option<String>,
    pub workspace_ref: Option<String>,
    pub due_at: Option<String>,
    pub est_minutes: i32,
    pub last_touched_at: String,
    pub lifecycle_state: LifecycleState,
    pub created_at: String,
    pub approved_at: Option<String>,
    pub expires_at: Option<String>,
    pub deleted_at: Option<String>,
    pub parent_id: Option<i64>,
    pub aliases: Vec<String>,
    /// Visual contrast factor (1.0 = fresh, down to 0.35 = neglected fade)
    pub freshness: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewItemInput {
    pub title: String,
    pub bucket: Bucket,
    pub domain_lens: DomainLens,
    pub node_kind: NodeKind,
    pub energy_req: EnergyLevel,
    pub importance: i32,
    pub pinned: bool,
    pub waiting_on: Option<String>,
    pub riskiest_bet: Option<String>,
    pub breadcrumb: Option<String>,
    pub workspace_ref: Option<String>,
    pub due_at: Option<String>,
    pub est_minutes: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TimelineKind {
    HardAnchor,
    FluidDraft,
    FluidAccepted,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimelineBlock {
    pub id: String,
    pub fluid_block_id: Option<i64>,
    pub item_id: Option<i64>,
    pub title: String,
    pub bucket: Bucket,
    pub domain_lens: Option<DomainLens>,
    pub start_at: String,
    pub end_at: String,
    pub kind: TimelineKind,
}

/// Immutable, pre-sorted state snapshot rendered by stateless UI shells.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeskSnapshot {
    pub date: String,
    pub day_mode: DayMode,
    pub energy_level: EnergyLevel,
    pub briefing_completed: bool,
    /// Hard cap of 3 active focus cards for the Tiny Viewport.
    pub top_three: Vec<Item>,
    /// Merged hard anchors + accepted/draft fluid blocks sorted chronologically.
    pub timeline: Vec<TimelineBlock>,
    /// Remaining active, waiting_on, and parked items kept in the collapsed drawer.
    pub vault_items: Vec<Item>,
    pub vault_count: u32,
    /// Untriaged raw dumps surfaced only once 3+ cluster (Decision Needed).
    pub pending_decisions: Vec<RawDump>,
    pub total_raw_dumps: u32,
}

/// Raw persisted item row returned by `Storage` before `dun-blur-core` computes neglect decay.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoredItem {
    pub id: i64,
    pub title: String,
    pub bucket: Bucket,
    pub domain_lens: DomainLens,
    pub node_kind: NodeKind,
    pub energy_req: EnergyLevel,
    pub importance: i32,
    pub pinned: bool,
    pub status: ItemStatus,
    pub waiting_on: Option<String>,
    pub riskiest_bet: Option<String>,
    pub breadcrumb: Option<String>,
    pub workspace_ref: Option<String>,
    pub due_at: Option<String>,
    pub est_minutes: i32,
    pub last_touched_at: String,
    pub lifecycle_state: LifecycleState,
    pub created_at: String,
    pub approved_at: Option<String>,
    pub expires_at: Option<String>,
    pub deleted_at: Option<String>,
    pub parent_id: Option<i64>,
    pub aliases: Vec<String>,
}

impl StoredItem {
    pub fn with_freshness(self, freshness: f32) -> Item {
        Item {
            id: self.id,
            title: self.title,
            bucket: self.bucket,
            domain_lens: self.domain_lens,
            node_kind: self.node_kind,
            energy_req: self.energy_req,
            importance: self.importance,
            pinned: self.pinned,
            status: self.status,
            waiting_on: self.waiting_on,
            riskiest_bet: self.riskiest_bet,
            breadcrumb: self.breadcrumb,
            workspace_ref: self.workspace_ref,
            due_at: self.due_at,
            est_minutes: self.est_minutes,
            last_touched_at: self.last_touched_at,
            lifecycle_state: self.lifecycle_state,
            created_at: self.created_at,
            approved_at: self.approved_at,
            expires_at: self.expires_at,
            deleted_at: self.deleted_at,
            parent_id: self.parent_id,
            aliases: self.aliases,
            freshness,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HardAnchor {
    pub id: String,
    pub account_id: String,
    pub bucket: Bucket,
    pub title: String,
    pub start_at: String,
    pub end_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FluidBlock {
    pub id: i64,
    pub item_id: i64,
    pub start_at: String,
    pub end_at: String,
    pub state: BlockState,
}

/// Hard-deadline "fire alarm" whisper that can gently break through off-duty Day Modes
/// without using guilt-inducing red badges.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FireAlarm {
    pub item_id: i64,
    pub title: String,
    pub bucket: Bucket,
    pub due_at: String,
    pub off_duty: bool,
}

/// Append-only record capturing why a `BET` item was pruned/killed for future decision recall.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeadBetRecord {
    pub item_id: i64,
    pub title: String,
    pub riskiest_bet: Option<String>,
    pub kill_reason: String,
    pub killed_at: String,
}
