//! Extensible intake pipeline types and UI-agnostic Auto-Create triage state machine.
//!
//! Phase 1 supports text + image prompts and Claude-style MCQ disambiguation, immediately
//! auto-creating nodes in `UNREVIEWED` state (Decay by Default). Phase 2 (bottom chat bar,
//! local files, external connectors) reuses `IntakeBundle` and `AttachmentRef` without refactor.

use serde::{Deserialize, Serialize};

use crate::model::{Bucket, DomainLens, LifecycleState};

/// Extensible attachment reference supporting Phase 1 images and Phase 2 files / connectors.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum AttachmentRef {
    Image {
        uri: String,
        mime_type: Option<String>,
        caption: Option<String>,
    },
    File {
        uri: String,
        name: String,
        mime_type: Option<String>,
    },
    ExternalSource {
        provider: String,
        uri: String,
        snippet: Option<String>,
    },
}

/// Platform- and UI-agnostic intake payload shared by Project Map long-press and future chat bar.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IntakeBundle {
    pub text: Option<String>,
    pub attachments: Vec<AttachmentRef>,
    /// Pre-scoped parent item/cluster when launched by long-pressing an existing node.
    pub scoped_parent_id: Option<i64>,
    /// Active Vault Profile (`work` | `home`) to enforce strict IP/context boundaries.
    pub vault_profile: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClarificationQuestion {
    pub id: String,
    pub prompt: String,
    pub options: Vec<String>,
    pub allow_other: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClarificationAnswer {
    pub question_id: String,
    pub selected: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum NodePlacement {
    MapOnly,
    Vault,
    Desk,
}

/// Outcome of submitting an `IntakeBundle` through the decoupled triage state machine.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum TriageOutcome {
    /// Ambiguous placement or urgency: UI renders 1–3 concise MCQ option-chip questions.
    NeedsClarification {
        questions: Vec<ClarificationQuestion>,
    },
    /// Clear intent (or MCQ answered): node is immediately auto-created in `UNREVIEWED` state.
    AutoCreated {
        item_id: i64,
        title: String,
        bucket: Bucket,
        domain_lens: DomainLens,
        placement: NodePlacement,
        lifecycle_state: LifecycleState,
    },
}
