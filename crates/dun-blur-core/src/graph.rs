//! Two-tier knowledge graph, 3-stage neuro-symbolic matching (`nucleo-matcher` + `TextEmbedder`),
//! EMA on-device personalization, `aho-corasick` LSP symbol index, and 7d/60d/30d decay lifecycle.
//!
//! All library code in this module uses explicit `Result<T, CoreError>` with zero `unwrap()`/`expect()`.

use std::collections::{BTreeMap, HashMap};
use std::ops::Range;

use aho_corasick::{AhoCorasickBuilder, MatchKind};
use nucleo_matcher::pattern::{CaseMatching, Normalization, Pattern};
use nucleo_matcher::{Config, Matcher, Utf32Str};
use serde::{Deserialize, Serialize};

use crate::error::{CoreError, Result};
use crate::model::LifecycleState;

pub const SECONDS_PER_DAY: i64 = 86_400;
pub const UNREVIEWED_CHECK_DAYS: i64 = 7;
pub const DEFAULT_RETENTION_DAYS: i64 = 60;
pub const DEFER_TWO_YEARS_DAYS: i64 = 730;
pub const RECYCLE_BIN_PURGE_DAYS: i64 = 30;
pub const EMBEDDING_DIM: usize = 384;

const ACTION_PREFIXES: &[&str] = &[
    "follow up on ",
    "follow up ",
    "research ",
    "check ",
    "book ",
    "buy ",
    "plan ",
    "do ",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum LayerOrigin {
    Predefined,
    UserDefined,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum LifePillar {
    Relationships,
    Family,
    Health,
    Finance,
    Food,
    Holidays,
    Work,
}

impl LifePillar {
    pub const ALL: [LifePillar; 7] = [
        LifePillar::Relationships,
        LifePillar::Family,
        LifePillar::Health,
        LifePillar::Finance,
        LifePillar::Food,
        LifePillar::Holidays,
        LifePillar::Work,
    ];

    pub fn as_str(&self) -> &'static str {
        match self {
            LifePillar::Relationships => "Relationships",
            LifePillar::Family => "Family",
            LifePillar::Health => "Health",
            LifePillar::Finance => "Finance",
            LifePillar::Food => "Food",
            LifePillar::Holidays => "Holidays",
            LifePillar::Work => "Work",
        }
    }

    pub fn predefined_id(&self) -> &'static str {
        match self {
            LifePillar::Relationships => "predefined:relationships",
            LifePillar::Family => "predefined:family",
            LifePillar::Health => "predefined:health",
            LifePillar::Finance => "predefined:finance",
            LifePillar::Food => "predefined:food",
            LifePillar::Holidays => "predefined:holidays",
            LifePillar::Work => "predefined:work",
        }
    }

    pub fn starter_child_templates(&self) -> &'static [&'static str] {
        match self {
            LifePillar::Relationships => &["Check-ins", "Gifts & Dates", "Shared Plans"],
            LifePillar::Family => &["Parents & Relatives", "Home Logistics", "Family Events"],
            LifePillar::Health => &["Appointments", "Exercise & Sleep", "Nutrition & Meds"],
            LifePillar::Finance => &["Bills & Taxes", "Budget & Savings", "Investments & Insurance"],
            LifePillar::Food => &["Groceries", "Meal Ideas", "Restaurants to Try"],
            LifePillar::Holidays => &["Destinations", "Flights & Hotels", "Packing & Itinerary"],
            LifePillar::Work => &["Deep Work Projects", "Admin & Follow-Ups", "Experiments"],
        }
    }

    pub fn starter_keywords(&self) -> &'static [&'static str] {
        match self {
            LifePillar::Relationships => &["friend", "partner", "date", "anniversary", "gift", "catch up"],
            LifePillar::Family => &["family", "mom", "dad", "parents", "kids", "home", "house"],
            LifePillar::Health => &["doctor", "dentist", "gym", "run", "sleep", "clinic", "health", "medicine"],
            LifePillar::Finance => &["tax", "budget", "bank", "invoice", "insurance", "invest", "bill", "salary"],
            LifePillar::Food => &["dinner", "lunch", "grocery", "groceries", "recipe", "restaurant", "cook", "cafe"],
            LifePillar::Holidays => &["flight", "hotel", "trip", "holiday", "vacation", "itinerary", "visa", "travel"],
            LifePillar::Work => &["repo", "sprint", "deploy", "meeting", "client", "code", "design", "project"],
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ActionVerb {
    Research,
    Book,
    Buy,
    Plan,
    FollowUp,
}

impl ActionVerb {
    pub const ALL: [ActionVerb; 5] = [
        ActionVerb::Research,
        ActionVerb::Book,
        ActionVerb::Buy,
        ActionVerb::Plan,
        ActionVerb::FollowUp,
    ];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Placement {
    Desk,
    Vault,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum StorageTarget {
    MobileAppData,
    WebBrowserCache,
    DesktopLocalRepo,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SyncService {
    Google,
    GitRemote,
    CustomEndpoint,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GraphNode {
    pub id: String,
    pub title: String,
    /// First line doubles as Desk tile breadcrumb.
    pub note: String,
    pub origin: LayerOrigin,
    pub pillar: LifePillar,
    pub parent_id: Option<String>,
    /// Synonyms for lexical match & LSP auto-highlighting.
    pub aliases: Vec<String>,
    pub child_templates: Vec<String>,
    /// 384-dim L2-normalized MiniLM centroid (never serialized into human-edited TOML).
    pub centroid: Option<Vec<f32>>,
    pub sample_count: u32,
    pub lifecycle: LifecycleState,
    pub placement: Placement,
    pub created_at_epoch_s: i64,
    pub approved_at_epoch_s: Option<i64>,
    pub expires_at_epoch_s: Option<i64>,
    pub deleted_at_epoch_s: Option<i64>,
    pub last_touched_epoch_s: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TodoNote {
    pub id: String,
    pub text: String,
    pub created_at_epoch_s: i64,
}

/// Deterministic read-only starter scaffolding for all 7 life pillars.
pub fn predefined_starter_nodes() -> Vec<GraphNode> {
    LifePillar::ALL
        .iter()
        .map(|&pillar| GraphNode {
            id: pillar.predefined_id().to_string(),
            title: pillar.as_str().to_string(),
            note: format!(
                "Starter layer for {}: {}",
                pillar.as_str(),
                pillar.starter_keywords().join(", ")
            ),
            origin: LayerOrigin::Predefined,
            pillar,
            parent_id: None,
            aliases: pillar
                .starter_keywords()
                .iter()
                .map(|kw| (*kw).to_string())
                .collect(),
            child_templates: pillar
                .starter_child_templates()
                .iter()
                .map(|tpl| (*tpl).to_string())
                .collect(),
            centroid: None,
            sample_count: 0,
            lifecycle: LifecycleState::Permanent,
            placement: Placement::Vault,
            created_at_epoch_s: 0,
            approved_at_epoch_s: Some(0),
            expires_at_epoch_s: None,
            deleted_at_epoch_s: None,
            last_touched_epoch_s: 0,
        })
        .collect()
}

/// Driven port for on-device text embeddings (e.g. INT8 MiniLM via ONNX or deterministic mock).
pub trait TextEmbedder {
    fn embed(&self, text: &str) -> Result<Vec<f32>>;
}

/// Driven persistence port for `LayerOrigin::UserDefined` nodes and `TodoNote`s.
pub trait GraphRepository {
    fn target(&self) -> StorageTarget;
    fn list_user_nodes(&self) -> Result<Vec<GraphNode>>;
    fn save_user_node(&mut self, node: &GraphNode) -> Result<()>;
    fn delete_user_node(&mut self, node_id: &str) -> Result<()>;

    fn list_todo_notes(&self) -> Result<Vec<TodoNote>> {
        Ok(Vec::new())
    }

    fn save_todo_note(&mut self, _note: &TodoNote) -> Result<()> {
        Ok(())
    }

    fn delete_todo_note(&mut self, _note_id: &str) -> Result<()> {
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct SyncReport {
    pub service_name: String,
    pub pushed_nodes: usize,
    pub pulled_nodes: usize,
    pub conflicts_resolved_local_wins: usize,
    pub conflicts_resolved_remote_wins: usize,
    pub tombstones_propagated: usize,
    pub synced_todos: usize,
}

/// Strictly opt-in sync port: NEVER called automatically during ingestion or saving.
pub trait ExplicitSyncAdapter {
    fn service(&self) -> SyncService;
    fn sync_now(&mut self, repo: &mut dyn GraphRepository) -> Result<SyncReport>;
}

/// Pure-Rust in-memory `GraphRepository` for deterministic tests and transient sessions.
#[derive(Debug, Clone)]
pub struct InMemoryGraphRepository {
    target: StorageTarget,
    nodes: BTreeMap<String, GraphNode>,
    todos: BTreeMap<String, TodoNote>,
}

impl InMemoryGraphRepository {
    pub fn new(target: StorageTarget) -> Self {
        Self {
            target,
            nodes: BTreeMap::new(),
            todos: BTreeMap::new(),
        }
    }
}

impl Default for InMemoryGraphRepository {
    fn default() -> Self {
        Self::new(StorageTarget::MobileAppData)
    }
}

impl GraphRepository for InMemoryGraphRepository {
    fn target(&self) -> StorageTarget {
        self.target
    }

    fn list_user_nodes(&self) -> Result<Vec<GraphNode>> {
        Ok(self.nodes.values().cloned().collect())
    }

    fn save_user_node(&mut self, node: &GraphNode) -> Result<()> {
        if node.origin != LayerOrigin::UserDefined {
            return Err(CoreError::InvalidInput(
                "only LayerOrigin::UserDefined nodes may be persisted to GraphRepository".into(),
            ));
        }
        self.nodes.insert(node.id.clone(), node.clone());
        Ok(())
    }

    fn delete_user_node(&mut self, node_id: &str) -> Result<()> {
        self.nodes.remove(node_id);
        Ok(())
    }

    fn list_todo_notes(&self) -> Result<Vec<TodoNote>> {
        Ok(self.todos.values().cloned().collect())
    }

    fn save_todo_note(&mut self, note: &TodoNote) -> Result<()> {
        self.todos.insert(note.id.clone(), note.clone());
        Ok(())
    }

    fn delete_todo_note(&mut self, note_id: &str) -> Result<()> {
        self.todos.remove(note_id);
        Ok(())
    }
}

/// Deterministic keyword-anchored 384-dim embedder for unit tests and zero-ML verification.
#[derive(Debug, Default, Clone, Copy)]
pub struct MockTextEmbedder;

impl TextEmbedder for MockTextEmbedder {
    fn embed(&self, text: &str) -> Result<Vec<f32>> {
        let lower = text.to_lowercase();
        let mut vec = vec![0.0f32; EMBEDDING_DIM];

        // Anchor dimensions 0..7 strongly to the 7 LifePillar starter lexicons
        for (p_idx, pillar) in LifePillar::ALL.iter().enumerate() {
            let pillar_word = pillar.as_str().to_lowercase();
            if lower.contains(&pillar_word) {
                vec[p_idx] += 3.0;
            }
            for kw in pillar.starter_keywords() {
                if lower.contains(kw) {
                    vec[p_idx] += 2.0;
                }
            }
        }

        // Hash content tokens into remaining dimensions 8..384 for user-node similarity
        for token in lower
            .split(|c: char| !c.is_alphanumeric())
            .filter(|t| t.len() >= 3)
        {
            let mut h: u64 = 14_695_981_039_346_656_037;
            for b in token.as_bytes() {
                h ^= u64::from(*b);
                h = h.wrapping_mul(1_099_511_628_211);
            }
            let bucket = 8 + (h as usize % (EMBEDDING_DIM - 8));
            vec[bucket] += 1.0;
        }

        l2_normalize(&vec)
    }
}

pub fn l2_normalize(vec: &[f32]) -> Result<Vec<f32>> {
    if vec.is_empty() {
        return Err(CoreError::InvalidInput("cannot normalize empty vector".into()));
    }
    let norm = vec.iter().map(|v| v * v).sum::<f32>().sqrt();
    if norm <= f32::EPSILON {
        let mut fallback = vec![0.0f32; vec.len()];
        fallback[0] = 1.0;
        return Ok(fallback);
    }
    Ok(vec.iter().map(|v| v / norm).collect())
}

pub fn cosine_similarity(a: &[f32], b: &[f32]) -> Result<f32> {
    if a.len() != b.len() || a.is_empty() {
        return Err(CoreError::InvalidInput(format!(
            "embedding dimension mismatch: {} vs {}",
            a.len(),
            b.len()
        )));
    }
    Ok(a.iter().zip(b.iter()).map(|(x, y)| x * y).sum())
}

/// Bounded EMA update (`alpha = max(0.1, 1.0 / (n + 1))`) followed by L2 renormalization.
pub fn update_centroid_ema(
    current: Option<&[f32]>,
    sample_count: u32,
    new_vec: &[f32],
) -> Result<(Vec<f32>, u32)> {
    let normalized_new = l2_normalize(new_vec)?;
    let next_count = sample_count.saturating_add(1);
    let updated = match current {
        None => normalized_new,
        Some(prev) => {
            if prev.len() != normalized_new.len() {
                return Err(CoreError::InvalidInput(format!(
                    "centroid dimension mismatch: {} vs {}",
                    prev.len(),
                    normalized_new.len()
                )));
            }
            let alpha = (1.0f32 / (sample_count as f32 + 1.0)).max(0.1);
            let one_minus_alpha = 1.0 - alpha;
            let blended: Vec<f32> = prev
                .iter()
                .zip(normalized_new.iter())
                .map(|(old_v, new_v)| one_minus_alpha * old_v + alpha * new_v)
                .collect();
            l2_normalize(&blended)?
        }
    };
    Ok((updated, next_count))
}

/// Strip common leading action prefixes (`do`, `research`, `check`, `book`, `buy`, `plan`, `follow up`).
pub fn strip_action_prefix(text: &str) -> String {
    let trimmed = text.trim();
    let lower = trimmed.to_lowercase();
    for prefix in ACTION_PREFIXES {
        if lower.starts_with(prefix) && trimmed.len() > prefix.len() {
            return trimmed[prefix.len()..].trim().to_string();
        }
    }
    trimmed.to_string()
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum AddOnAction {
    AttachToNode {
        node_id: String,
        origin: LayerOrigin,
        reason: String,
    },
    CrossLinkPillar {
        pillar: LifePillar,
        reason: String,
    },
    CreateSubNode {
        parent_id: String,
        parent_origin: LayerOrigin,
        suggested_title: String,
    },
    CreateUserNode {
        suggested_title: String,
        pillar: LifePillar,
        parent_id: Option<String>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClarificationChip {
    pub question: String,
    pub options: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProcessTodoResult {
    pub actions: Vec<AddOnAction>,
    pub created_nodes: Vec<GraphNode>,
    pub clarifications: Vec<ClarificationChip>,
    pub lexical_short_circuit: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GraphDecayPromptKind {
    Unreviewed7d,
    Retention60d,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GraphDecayPrompt {
    pub node_id: String,
    pub title: String,
    pub kind: GraphDecayPromptKind,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct GraphDecaySweep {
    pub prompts: Vec<GraphDecayPrompt>,
    pub purged_node_ids: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GraphRetentionChoice {
    Delete,
    Defer60d,
    Defer2y,
    MakePermanent,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GraphSymbolSpan {
    pub byte_range: Range<usize>,
    pub target_node_id: String,
    pub matched_text: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GraphBacklink {
    pub source_node_id: String,
    pub source_title: String,
    pub excerpt: String,
}

/// Stage 4 local LSP Symbol Table over `GraphNode`s (`aho-corasick`, whole-word boundaries, skips 1–2 char tokens).
pub struct GraphSymbolIndex {
    ac: Option<aho_corasick::AhoCorasick>,
    pattern_to_node: Vec<String>,
}

impl GraphSymbolIndex {
    pub fn build(nodes: &[GraphNode]) -> Result<Self> {
        let mut entries: Vec<(String, String)> = Vec::new();
        for node in nodes {
            if node.lifecycle == LifecycleState::RecycleBin {
                continue;
            }
            let title = node.title.trim();
            if title.chars().count() >= 3 {
                entries.push((title.to_string(), node.id.clone()));
            }
            for alias in &node.aliases {
                let a = alias.trim();
                if a.chars().count() >= 3 {
                    entries.push((a.to_string(), node.id.clone()));
                }
            }
        }
        if entries.is_empty() {
            return Ok(Self {
                ac: None,
                pattern_to_node: Vec::new(),
            });
        }
        // Longest patterns first for clean LeftmostLongest resolution
        entries.sort_by(|a, b| b.0.len().cmp(&a.0.len()).then_with(|| a.0.cmp(&b.0)));

        let mut patterns = Vec::with_capacity(entries.len());
        let mut pattern_to_node = Vec::with_capacity(entries.len());
        for (pat, node_id) in entries {
            patterns.push(pat);
            pattern_to_node.push(node_id);
        }

        let ac = AhoCorasickBuilder::new()
            .ascii_case_insensitive(true)
            .match_kind(MatchKind::LeftmostLongest)
            .build(&patterns)
            .map_err(|e| CoreError::InvalidInput(format!("failed to build symbol index: {e}")))?;

        Ok(Self {
            ac: Some(ac),
            pattern_to_node,
        })
    }

    pub fn find_spans(&self, self_node_id: Option<&str>, text: &str) -> Vec<GraphSymbolSpan> {
        let Some(ac) = &self.ac else {
            return Vec::new();
        };
        let mut spans = Vec::new();
        for m in ac.find_iter(text) {
            let Some(target_id) = self.pattern_to_node.get(m.pattern().as_usize()) else {
                continue;
            };
            if self_node_id.is_some_and(|sid| sid == target_id) {
                continue;
            }
            let start = m.start();
            let end = m.end();
            let left_ok = text[..start]
                .chars()
                .next_back()
                .is_none_or(|c| !c.is_alphanumeric() && c != '_');
            let right_ok = text[end..]
                .chars()
                .next()
                .is_none_or(|c| !c.is_alphanumeric() && c != '_');
            if !left_ok || !right_ok {
                continue;
            }
            spans.push(GraphSymbolSpan {
                byte_range: start..end,
                target_node_id: target_id.clone(),
                matched_text: text[start..end].to_string(),
            });
        }
        spans
    }

    pub fn find_backlinks(&self, target_node_id: &str, nodes: &[GraphNode]) -> Vec<GraphBacklink> {
        let mut out = Vec::new();
        for node in nodes {
            if node.lifecycle == LifecycleState::RecycleBin || node.id == target_node_id {
                continue;
            }
            let spans = self.find_spans(Some(&node.id), &node.note);
            if spans.iter().any(|s| s.target_node_id == target_node_id) {
                let first_line = node.note.lines().next().unwrap_or("").trim().to_string();
                out.push(GraphBacklink {
                    source_node_id: node.id.clone(),
                    source_title: node.title.clone(),
                    excerpt: first_line,
                });
            }
        }
        out
    }
}

#[derive(Debug, Clone)]
pub struct MatchingConfig {
    pub match_threshold: f32,
    pub cross_link_threshold: f32,
    pub lexical_short_circuit_score: u32,
}

impl Default for MatchingConfig {
    fn default() -> Self {
        Self {
            match_threshold: 0.42,
            cross_link_threshold: 0.35,
            lexical_short_circuit_score: 120,
        }
    }
}

/// Core graph use-case engine.
///
/// Strictly isolated: holds NO reference to `ExplicitSyncAdapter`.
pub struct TodoGraphEngine<R: GraphRepository, E: TextEmbedder> {
    repo: R,
    embedder: E,
    predefined: Vec<GraphNode>,
    predefined_vectors: HashMap<LifePillar, Vec<f32>>,
    config: MatchingConfig,
}

impl<R: GraphRepository, E: TextEmbedder> TodoGraphEngine<R, E> {
    pub fn new(repo: R, embedder: E) -> Result<Self> {
        Self::with_config(repo, embedder, MatchingConfig::default())
    }

    pub fn with_config(repo: R, embedder: E, config: MatchingConfig) -> Result<Self> {
        let predefined = predefined_starter_nodes();
        let mut predefined_vectors = HashMap::with_capacity(predefined.len());
        for node in &predefined {
            let prompt = format!("{} {}", node.title, node.aliases.join(" "));
            let vec = embedder.embed(&prompt)?;
            predefined_vectors.insert(node.pillar, vec);
        }
        Ok(Self {
            repo,
            embedder,
            predefined,
            predefined_vectors,
            config,
        })
    }

    pub fn repository(&self) -> &R {
        &self.repo
    }

    pub fn repository_mut(&mut self) -> &mut R {
        &mut self.repo
    }

    pub fn predefined_nodes(&self) -> &[GraphNode] {
        &self.predefined
    }

    /// Runs the 3-stage neuro-symbolic pipeline:
    /// 1. Lexical & alias pre-match via `nucleo-matcher` (<1 ms, zero ML).
    /// 2. Semantic embedding & two-tier scoring (UserDefined Priority 1 -> Predefined Priority 2).
    /// 3. Structured `AddOnAction` + direct `Unreviewed` auto-create (no forced review gate) or MCQ chips.
    pub fn process_todo(&mut self, note: TodoNote, now_epoch_s: i64) -> Result<ProcessTodoResult> {
        let cleaned_phrase = strip_action_prefix(&note.text);
        if cleaned_phrase.is_empty() {
            return Err(CoreError::InvalidInput("todo note text cannot be empty".into()));
        }

        self.repo.save_todo_note(&note)?;

        let user_nodes: Vec<GraphNode> = self
            .repo
            .list_user_nodes()?
            .into_iter()
            .filter(|n| n.lifecycle != LifecycleState::RecycleBin)
            .collect();

        // Stage 1: Lexical & Alias Pre-Match via nucleo-matcher
        let lexical_hit = best_lexical_match(&cleaned_phrase, &user_nodes);
        if let Some((ref matched_node, score)) = lexical_hit
            && score >= self.config.lexical_short_circuit_score
        {
            let child = self.auto_create_unreviewed_node(
                &note,
                &cleaned_phrase,
                matched_node.pillar,
                Some(matched_node.id.clone()),
                None,
                now_epoch_s,
            )?;
            let actions = vec![
                AddOnAction::AttachToNode {
                    node_id: matched_node.id.clone(),
                    origin: LayerOrigin::UserDefined,
                    reason: format!("Exact/fuzzy lexical match (score {score})"),
                },
                AddOnAction::CreateSubNode {
                    parent_id: matched_node.id.clone(),
                    parent_origin: LayerOrigin::UserDefined,
                    suggested_title: child.title.clone(),
                },
            ];
            return Ok(ProcessTodoResult {
                actions,
                created_nodes: vec![child],
                clarifications: Vec::new(),
                lexical_short_circuit: true,
            });
        }

        // Stage 2: Semantic Embedding & Two-Tier Scoring
        let query_vec = self.embedder.embed(&note.text)?;

        // Priority 1: UserDefined nodes (using learned centroid or on-demand title/alias vector)
        let mut best_user: Option<(GraphNode, f32)> = None;
        for node in &user_nodes {
            let node_vec = match &node.centroid {
                Some(c) if c.len() == query_vec.len() => c.clone(),
                _ => self
                    .embedder
                    .embed(&format!("{} {}", node.title, node.aliases.join(" ")))?,
            };
            let mut sim = cosine_similarity(&query_vec, &node_vec)?;
            if let Some((ref lex_node, lex_score)) = lexical_hit
                && lex_node.id == node.id
            {
                sim += (lex_score as f32 / 400.0).min(0.25);
            }
            if best_user.as_ref().is_none_or(|(_, best)| sim > *best) {
                best_user = Some((node.clone(), sim));
            }
        }

        // Priority 2: Predefined LifePillars
        let mut pillar_scores: Vec<(LifePillar, f32)> = Vec::with_capacity(LifePillar::ALL.len());
        for &pillar in &LifePillar::ALL {
            if let Some(p_vec) = self.predefined_vectors.get(&pillar) {
                let sim = cosine_similarity(&query_vec, p_vec)?;
                pillar_scores.push((pillar, sim));
            }
        }
        pillar_scores.sort_by(|a, b| b.1.total_cmp(&a.1));

        // Stage 3: Auto-Creation, Cross-Linking, or Optional MCQ Clarification
        let mut actions = Vec::new();
        let mut created_nodes = Vec::new();
        let mut clarifications = Vec::new();

        let primary_pillar = if let Some((ref u_node, u_sim)) = best_user
            && u_sim >= self.config.match_threshold
        {
            let child = self.auto_create_unreviewed_node(
                &note,
                &cleaned_phrase,
                u_node.pillar,
                Some(u_node.id.clone()),
                Some(query_vec.clone()),
                now_epoch_s,
            )?;
            actions.push(AddOnAction::AttachToNode {
                node_id: u_node.id.clone(),
                origin: LayerOrigin::UserDefined,
                reason: format!("Semantic match to user node (cosine {:.2})", u_sim),
            });
            actions.push(AddOnAction::CreateSubNode {
                parent_id: u_node.id.clone(),
                parent_origin: LayerOrigin::UserDefined,
                suggested_title: child.title.clone(),
            });
            created_nodes.push(child);
            Some(u_node.pillar)
        } else if let Some(&(top_pillar, top_sim)) = pillar_scores.first()
            && top_sim >= self.config.match_threshold
        {
            let created = self.auto_create_unreviewed_node(
                &note,
                &cleaned_phrase,
                top_pillar,
                Some(top_pillar.predefined_id().to_string()),
                Some(query_vec.clone()),
                now_epoch_s,
            )?;
            actions.push(AddOnAction::CreateUserNode {
                suggested_title: created.title.clone(),
                pillar: top_pillar,
                parent_id: Some(top_pillar.predefined_id().to_string()),
            });
            created_nodes.push(created);
            Some(top_pillar)
        } else {
            let top_options: Vec<String> = pillar_scores
                .iter()
                .take(3)
                .map(|(p, _)| p.as_str().to_string())
                .collect();
            clarifications.push(ClarificationChip {
                question: "Which life pillar fits this best?".into(),
                options: top_options,
            });
            None
        };

        // Multi-pillar cross-linking: if a secondary pillar clears threshold, emit CrossLinkPillar
        if let Some(primary) = primary_pillar {
            for &(pillar, sim) in &pillar_scores {
                if pillar != primary && sim >= self.config.cross_link_threshold {
                    actions.push(AddOnAction::CrossLinkPillar {
                        pillar,
                        reason: format!(
                            "Secondary pillar relevance (cosine {:.2})",
                            sim
                        ),
                    });
                    break;
                }
            }
        }

        Ok(ProcessTodoResult {
            actions,
            created_nodes,
            clarifications,
            lexical_short_circuit: false,
        })
    }

    fn auto_create_unreviewed_node(
        &mut self,
        note: &TodoNote,
        title: &str,
        pillar: LifePillar,
        parent_id: Option<String>,
        centroid: Option<Vec<f32>>,
        now_epoch_s: i64,
    ) -> Result<GraphNode> {
        let node = GraphNode {
            id: format!("node-{}", note.id),
            title: title.to_string(),
            note: note.text.clone(),
            origin: LayerOrigin::UserDefined,
            pillar,
            parent_id,
            aliases: Vec::new(),
            child_templates: Vec::new(),
            sample_count: if centroid.is_some() { 1 } else { 0 },
            centroid,
            lifecycle: LifecycleState::Unreviewed,
            placement: Placement::Vault,
            created_at_epoch_s: now_epoch_s,
            approved_at_epoch_s: None,
            expires_at_epoch_s: None,
            deleted_at_epoch_s: None,
            last_touched_epoch_s: now_epoch_s,
        };
        self.repo.save_user_node(&node)?;
        Ok(node)
    }

    /// Passive approval on open/view: `Unreviewed` -> `Active` (+60d timer).
    pub fn open_node(&mut self, node_id: &str, now_epoch_s: i64) -> Result<bool> {
        let mut node = self.find_user_node(node_id)?;
        if node.lifecycle != LifecycleState::Unreviewed {
            return Ok(false);
        }
        node.lifecycle = LifecycleState::Active;
        node.approved_at_epoch_s = Some(now_epoch_s);
        node.expires_at_epoch_s = Some(now_epoch_s + DEFAULT_RETENTION_DAYS * SECONDS_PER_DAY);
        node.last_touched_epoch_s = now_epoch_s;
        self.repo.save_user_node(&node)?;
        Ok(true)
    }

    /// On-device EMA personalization when the user approves or manually moves a note into `node_id`.
    pub fn approve_or_move_note(
        &mut self,
        node_id: &str,
        note_text: &str,
        now_epoch_s: i64,
    ) -> Result<GraphNode> {
        let mut node = self.find_user_node(node_id)?;
        let note_vec = self.embedder.embed(note_text)?;
        let (updated_centroid, updated_count) =
            update_centroid_ema(node.centroid.as_deref(), node.sample_count, &note_vec)?;
        node.centroid = Some(updated_centroid);
        node.sample_count = updated_count;
        if node.lifecycle == LifecycleState::Unreviewed {
            node.lifecycle = LifecycleState::Active;
            node.approved_at_epoch_s = Some(now_epoch_s);
            node.expires_at_epoch_s = Some(now_epoch_s + DEFAULT_RETENTION_DAYS * SECONDS_PER_DAY);
        }
        node.last_touched_epoch_s = now_epoch_s;
        self.repo.save_user_node(&node)?;
        Ok(node)
    }

    /// Evaluates 7d Unreviewed check, 60d Active retention check, and 30d RecycleBin hard-purge.
    pub fn run_decay_sweep(&mut self, now_epoch_s: i64) -> Result<GraphDecaySweep> {
        let nodes = self.repo.list_user_nodes()?;
        let mut sweep = GraphDecaySweep::default();
        let mut to_purge = Vec::new();

        for node in nodes {
            match node.lifecycle {
                LifecycleState::Unreviewed => {
                    if now_epoch_s - node.created_at_epoch_s
                        >= UNREVIEWED_CHECK_DAYS * SECONDS_PER_DAY
                    {
                        sweep.prompts.push(GraphDecayPrompt {
                            node_id: node.id,
                            title: node.title,
                            kind: GraphDecayPromptKind::Unreviewed7d,
                        });
                    }
                }
                LifecycleState::Active => {
                    if let Some(expires_at) = node.expires_at_epoch_s
                        && now_epoch_s >= expires_at
                    {
                        sweep.prompts.push(GraphDecayPrompt {
                            node_id: node.id,
                            title: node.title,
                            kind: GraphDecayPromptKind::Retention60d,
                        });
                    }
                }
                LifecycleState::Permanent => {}
                LifecycleState::RecycleBin => {
                    if let Some(deleted_at) = node.deleted_at_epoch_s
                        && now_epoch_s - deleted_at >= RECYCLE_BIN_PURGE_DAYS * SECONDS_PER_DAY
                    {
                        to_purge.push(node.id);
                    }
                }
            }
        }

        for id in &to_purge {
            self.repo.delete_user_node(id)?;
        }
        sweep.purged_node_ids = to_purge;
        Ok(sweep)
    }

    pub fn resolve_unreviewed(
        &mut self,
        node_id: &str,
        still_important: bool,
        now_epoch_s: i64,
    ) -> Result<()> {
        let mut node = self.find_user_node(node_id)?;
        if still_important {
            node.lifecycle = LifecycleState::Active;
            node.approved_at_epoch_s = Some(now_epoch_s);
            node.expires_at_epoch_s = Some(now_epoch_s + DEFAULT_RETENTION_DAYS * SECONDS_PER_DAY);
            node.deleted_at_epoch_s = None;
        } else {
            node.lifecycle = LifecycleState::RecycleBin;
            node.expires_at_epoch_s = None;
            node.deleted_at_epoch_s = Some(now_epoch_s);
        }
        node.last_touched_epoch_s = now_epoch_s;
        self.repo.save_user_node(&node)
    }

    pub fn resolve_retention(
        &mut self,
        node_id: &str,
        choice: GraphRetentionChoice,
        now_epoch_s: i64,
    ) -> Result<()> {
        let mut node = self.find_user_node(node_id)?;
        match choice {
            GraphRetentionChoice::Delete => {
                node.lifecycle = LifecycleState::RecycleBin;
                node.expires_at_epoch_s = None;
                node.deleted_at_epoch_s = Some(now_epoch_s);
            }
            GraphRetentionChoice::Defer60d => {
                node.lifecycle = LifecycleState::Active;
                node.expires_at_epoch_s =
                    Some(now_epoch_s + DEFAULT_RETENTION_DAYS * SECONDS_PER_DAY);
                node.deleted_at_epoch_s = None;
            }
            GraphRetentionChoice::Defer2y => {
                node.lifecycle = LifecycleState::Active;
                node.expires_at_epoch_s =
                    Some(now_epoch_s + DEFER_TWO_YEARS_DAYS * SECONDS_PER_DAY);
                node.deleted_at_epoch_s = None;
            }
            GraphRetentionChoice::MakePermanent => {
                node.lifecycle = LifecycleState::Permanent;
                node.expires_at_epoch_s = None;
                node.deleted_at_epoch_s = None;
            }
        }
        node.last_touched_epoch_s = now_epoch_s;
        self.repo.save_user_node(&node)
    }

    pub fn build_symbol_index(&self) -> Result<GraphSymbolIndex> {
        let nodes = self.repo.list_user_nodes()?;
        GraphSymbolIndex::build(&nodes)
    }

    fn find_user_node(&self, node_id: &str) -> Result<GraphNode> {
        self.repo
            .list_user_nodes()?
            .into_iter()
            .find(|n| n.id == node_id)
            .ok_or_else(|| CoreError::NotFound(format!("graph node '{node_id}' not found")))
    }
}

/// Stage 1 lexical & alias matching using `nucleo-matcher`.
fn best_lexical_match(query: &str, nodes: &[GraphNode]) -> Option<(GraphNode, u32)> {
    let mut matcher = Matcher::new(Config::DEFAULT);
    let mut buf = Vec::new();
    let query_lower = query.to_lowercase();
    let mut best: Option<(GraphNode, u32)> = None;

    for node in nodes {
        let mut best_for_node: u32 = 0;

        for candidate in std::iter::once(node.title.as_str())
            .chain(node.aliases.iter().map(String::as_str))
        {
            let cand_trimmed = candidate.trim();
            if cand_trimmed.len() < 3 {
                continue;
            }
            let cand_lower = cand_trimmed.to_lowercase();

            // Exact substring match (e.g. "Tokyo trip" mentioned inside "Book flights for Tokyo trip")
            if query_lower.contains(&cand_lower) || cand_lower.contains(&query_lower) {
                best_for_node = best_for_node.max(200);
                continue;
            }

            // Fuzzy match in both directions with nucleo-matcher
            let pat_cand = Pattern::parse(cand_trimmed, CaseMatching::Ignore, Normalization::Smart);
            if let Some(s) = pat_cand.score(Utf32Str::new(query, &mut buf), &mut matcher) {
                best_for_node = best_for_node.max(s);
            }
            let pat_query = Pattern::parse(query, CaseMatching::Ignore, Normalization::Smart);
            if let Some(s) = pat_query.score(Utf32Str::new(cand_trimmed, &mut buf), &mut matcher) {
                best_for_node = best_for_node.max(s);
            }
        }

        if best_for_node > 0 && best.as_ref().is_none_or(|(_, b)| best_for_node > *b) {
            best = Some((node.clone(), best_for_node));
        }
    }

    best
}
