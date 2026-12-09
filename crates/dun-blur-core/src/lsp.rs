//! Offline LSP-style Symbol Table & Go-to-Definition matcher backed by `aho-corasick`.
//!
//! Indexes every non-`RECYCLE_BIN` node's title + optional aliases in single-pass O(n) time,
//! enforcing whole-word boundaries and skipping 1–2 character tokens.

use aho_corasick::{AhoCorasick, AhoCorasickBuilder, MatchKind};
use serde::{Deserialize, Serialize};

use crate::model::{LifecycleState, StoredItem};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SymbolSpan {
    pub start_byte: usize,
    pub end_byte: usize,
    pub target_item_id: i64,
    pub matched_text: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BacklinkRef {
    pub source_item_id: i64,
    pub source_title: String,
    pub snippet: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PathSegment {
    pub item_id: i64,
    pub title: String,
}

pub struct SymbolTable {
    ac: Option<AhoCorasick>,
    pattern_targets: Vec<i64>,
}

impl SymbolTable {
    /// Build a live symbol table from all items, excluding `RECYCLE_BIN` nodes and tokens < 3 chars.
    pub fn build(items: &[StoredItem]) -> Self {
        let mut patterns: Vec<String> = Vec::new();
        let mut pattern_targets: Vec<i64> = Vec::new();

        for item in items {
            if item.lifecycle_state == LifecycleState::RecycleBin {
                continue;
            }
            push_symbol(&item.title, item.id, &mut patterns, &mut pattern_targets);
            for alias in &item.aliases {
                push_symbol(alias, item.id, &mut patterns, &mut pattern_targets);
            }
        }

        if patterns.is_empty() {
            return Self {
                ac: None,
                pattern_targets,
            };
        }

        let ac = AhoCorasickBuilder::new()
            .ascii_case_insensitive(true)
            .match_kind(MatchKind::LeftmostLongest)
            .build(&patterns)
            .ok();

        Self {
            ac,
            pattern_targets,
        }
    }

    /// Find all whole-word symbol matches inside `text`, excluding self-references to `self_item_id`.
    pub fn find_spans(&self, self_item_id: i64, text: &str) -> Vec<SymbolSpan> {
        let Some(ac) = &self.ac else {
            return Vec::new();
        };
        let mut spans = Vec::new();
        for mat in ac.find_iter(text) {
            let target_id = self.pattern_targets[mat.pattern().as_usize()];
            if target_id == self_item_id {
                continue;
            }
            let start = mat.start();
            let end = mat.end();
            if !is_whole_word(text, start, end) {
                continue;
            }
            spans.push(SymbolSpan {
                start_byte: start,
                end_byte: end,
                target_item_id: target_id,
                matched_text: text[start..end].to_string(),
            });
        }
        spans
    }
}

fn push_symbol(raw: &str, item_id: i64, patterns: &mut Vec<String>, targets: &mut Vec<i64>) {
    let trimmed = raw.trim();
    if trimmed.chars().count() < 3 {
        return;
    }
    patterns.push(trimmed.to_string());
    targets.push(item_id);
}

fn is_whole_word(text: &str, start: usize, end: usize) -> bool {
    let before_ok = text[..start]
        .chars()
        .next_back()
        .is_none_or(|ch| !ch.is_alphanumeric() && ch != '_');
    let after_ok = text[end..]
        .chars()
        .next()
        .is_none_or(|ch| !ch.is_alphanumeric() && ch != '_');
    before_ok && after_ok
}
