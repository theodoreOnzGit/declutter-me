//! Pure-Rust fuzzy-find scorer for the Project Map search bar (3–5 capped results).
//!
//! Zero external dependencies so it compiles identically on native ARM64 and `wasm32`.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SearchHitKind {
    ActiveItem,
    VaultItem,
    RawNote,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SearchHit {
    pub kind: SearchHitKind,
    pub id: i64,
    pub title: String,
    pub subtitle: Option<String>,
    pub score: i32,
}

/// Compute a fuzzy match score for `query` against `candidate`.
/// Returns `None` if there is no reasonable match; higher scores are better.
pub fn fuzzy_score(query: &str, candidate: &str) -> Option<i32> {
    let q = query.trim().to_ascii_lowercase();
    if q.is_empty() {
        return None;
    }
    let c = candidate.to_ascii_lowercase();

    // 1. Exact or substring match gets strong boost
    if let Some(pos) = c.find(&q) {
        let boundary_bonus = if pos == 0
            || c.as_bytes()
                .get(pos.saturating_sub(1))
                .is_some_and(|b| !b.is_ascii_alphanumeric())
        {
            40
        } else {
            10
        };
        let len_penalty = (c.len().saturating_sub(q.len())).min(60) as i32;
        return Some(200 + boundary_bonus - len_penalty);
    }

    // 2. Ordered subsequence match across words (handles partial words & abbreviations)
    let q_chars: Vec<char> = q.chars().filter(|ch| !ch.is_whitespace()).collect();
    if q_chars.is_empty() {
        return None;
    }
    let c_chars: Vec<char> = c.chars().collect();

    if let Some(sub_score) = subsequence_score(&q_chars, &c_chars) {
        return Some(sub_score);
    }

    // 3. Single-typo tolerance for queries >= 4 chars against any word in candidate
    if q_chars.len() >= 4 {
        for word in c.split(|ch: char| !ch.is_alphanumeric()) {
            if word.len() >= 3 && edit_distance_leq_one(&q, word) {
                return Some(90);
            }
        }
    }

    None
}

fn subsequence_score(q: &[char], c: &[char]) -> Option<i32> {
    let mut qi = 0;
    let mut score = 0i32;
    let mut consecutive = 0i32;
    let mut prev_match: Option<usize> = None;

    for (ci, &ch) in c.iter().enumerate() {
        if qi < q.len() && ch == q[qi] {
            score += 12;
            if ci == 0 || !c[ci - 1].is_alphanumeric() {
                score += 18;
            }
            if prev_match.is_some_and(|p| p + 1 == ci) {
                consecutive += 1;
                score += 8 * consecutive;
            } else {
                consecutive = 0;
            }
            prev_match = Some(ci);
            qi += 1;
        }
    }

    if qi == q.len() {
        Some(score - (c.len().min(80) as i32 / 4))
    } else {
        None
    }
}

fn edit_distance_leq_one(a: &str, b: &str) -> bool {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    if a.len().abs_diff(b.len()) > 1 {
        return false;
    }
    let (mut i, mut j, mut edits) = (0, 0, 0);
    while i < a.len() && j < b.len() {
        if a[i] == b[j] {
            i += 1;
            j += 1;
        } else {
            edits += 1;
            if edits > 1 {
                return false;
            }
            if a.len() > b.len() {
                i += 1;
            } else if b.len() > a.len() {
                j += 1;
            } else {
                i += 1;
                j += 1;
            }
        }
    }
    if i < a.len() || j < b.len() {
        edits += 1;
    }
    edits <= 1
}
