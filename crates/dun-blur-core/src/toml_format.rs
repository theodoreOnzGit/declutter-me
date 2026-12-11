//! Human-readable, versioned TOML storage & export/import format for user-generated mindmaps (#40).
//!
//! Guarantees:
//! - Only `LayerOrigin::UserDefined` nodes and `TodoNote`s are serialized (never `Predefined` scaffolding).
//! - Dense 384-dim `centroid` vectors are omitted from human-edited `.toml` files (stored in a derived local sidecar).
//! - Deterministic ordering ensures clean, minimal Git diffs.

use serde::{Deserialize, Serialize};

use crate::error::{CoreError, Result};
use crate::graph::{GraphNode, LayerOrigin, LifePillar, Placement, TodoNote};
use crate::model::LifecycleState;

pub const MINDMAP_TOML_SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MindmapTomlDocument {
    pub schema_version: u32,
    pub vault_name: String,
    #[serde(default)]
    pub nodes: Vec<TomlGraphNode>,
    #[serde(default)]
    pub todos: Vec<TomlTodoNote>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TomlGraphNode {
    pub id: String,
    pub title: String,
    pub pillar: LifePillar,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent_id: Option<String>,
    pub placement: Placement,
    pub lifecycle: LifecycleState,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub aliases: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub child_templates: Vec<String>,
    #[serde(default)]
    pub sample_count: u32,
    pub created_at_epoch_s: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub approved_at_epoch_s: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires_at_epoch_s: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deleted_at_epoch_s: Option<i64>,
    pub last_touched_epoch_s: i64,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub note: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TomlTodoNote {
    pub id: String,
    pub text: String,
    pub created_at_epoch_s: i64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ImportedMindmap {
    pub schema_version: u32,
    pub vault_name: String,
    pub nodes: Vec<GraphNode>,
    pub todos: Vec<TodoNote>,
}

impl From<&GraphNode> for TomlGraphNode {
    fn from(node: &GraphNode) -> Self {
        let mut aliases = node.aliases.clone();
        aliases.sort();
        aliases.dedup();
        let mut child_templates = node.child_templates.clone();
        child_templates.sort();
        child_templates.dedup();
        Self {
            id: node.id.clone(),
            title: node.title.clone(),
            pillar: node.pillar,
            parent_id: node.parent_id.clone(),
            placement: node.placement,
            lifecycle: node.lifecycle,
            aliases,
            child_templates,
            sample_count: node.sample_count,
            created_at_epoch_s: node.created_at_epoch_s,
            approved_at_epoch_s: node.approved_at_epoch_s,
            expires_at_epoch_s: node.expires_at_epoch_s,
            deleted_at_epoch_s: node.deleted_at_epoch_s,
            last_touched_epoch_s: node.last_touched_epoch_s,
            note: node.note.clone(),
        }
    }
}

impl From<TomlGraphNode> for GraphNode {
    fn from(t: TomlGraphNode) -> Self {
        Self {
            id: t.id,
            title: t.title,
            note: t.note,
            origin: LayerOrigin::UserDefined,
            pillar: t.pillar,
            parent_id: t.parent_id,
            aliases: t.aliases,
            child_templates: t.child_templates,
            centroid: None,
            sample_count: t.sample_count,
            lifecycle: t.lifecycle,
            placement: t.placement,
            created_at_epoch_s: t.created_at_epoch_s,
            approved_at_epoch_s: t.approved_at_epoch_s,
            expires_at_epoch_s: t.expires_at_epoch_s,
            deleted_at_epoch_s: t.deleted_at_epoch_s,
            last_touched_epoch_s: t.last_touched_epoch_s,
        }
    }
}

/// Serializes user-generated mindmap nodes and todo notes to deterministic, human-readable TOML.
///
/// Automatically filters out any `LayerOrigin::Predefined` nodes and omits dense `centroid` vectors.
pub fn export_mindmap_toml(
    vault_name: &str,
    nodes: &[GraphNode],
    todos: &[TodoNote],
) -> Result<String> {
    let mut toml_nodes: Vec<TomlGraphNode> = nodes
        .iter()
        .filter(|n| n.origin == LayerOrigin::UserDefined)
        .map(TomlGraphNode::from)
        .collect();
    toml_nodes.sort_by(|a, b| {
        a.pillar
            .cmp(&b.pillar)
            .then_with(|| a.title.cmp(&b.title))
            .then_with(|| a.id.cmp(&b.id))
    });

    let mut toml_todos: Vec<TomlTodoNote> = todos
        .iter()
        .map(|t| TomlTodoNote {
            id: t.id.clone(),
            text: t.text.clone(),
            created_at_epoch_s: t.created_at_epoch_s,
        })
        .collect();
    toml_todos.sort_by(|a, b| {
        a.created_at_epoch_s
            .cmp(&b.created_at_epoch_s)
            .then_with(|| a.id.cmp(&b.id))
    });

    let doc = MindmapTomlDocument {
        schema_version: MINDMAP_TOML_SCHEMA_VERSION,
        vault_name: vault_name.to_string(),
        nodes: toml_nodes,
        todos: toml_todos,
    };

    toml::to_string_pretty(&doc)
        .map_err(|e| CoreError::Storage(format!("failed to serialize mindmap TOML: {e}")))
}

/// Parses a human-readable mindmap TOML document back into `LayerOrigin::UserDefined` nodes and `TodoNote`s.
pub fn import_mindmap_toml(raw: &str) -> Result<ImportedMindmap> {
    let doc: MindmapTomlDocument = toml::from_str(raw)
        .map_err(|e| CoreError::InvalidInput(format!("failed to parse mindmap TOML: {e}")))?;

    if doc.schema_version != MINDMAP_TOML_SCHEMA_VERSION {
        return Err(CoreError::InvalidInput(format!(
            "unsupported mindmap TOML schema_version {} (expected {})",
            doc.schema_version, MINDMAP_TOML_SCHEMA_VERSION
        )));
    }

    let nodes = doc.nodes.into_iter().map(GraphNode::from).collect();
    let todos = doc
        .todos
        .into_iter()
        .map(|t| TodoNote {
            id: t.id,
            text: t.text,
            created_at_epoch_s: t.created_at_epoch_s,
        })
        .collect();

    Ok(ImportedMindmap {
        schema_version: doc.schema_version,
        vault_name: doc.vault_name,
        nodes,
        todos,
    })
}
