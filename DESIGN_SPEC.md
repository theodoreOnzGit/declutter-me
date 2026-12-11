# dun-blur (`declutter-me`) — System & Architecture Design Specification

> Copyright (C) 2026 Victor Ong and Theodore Ong. Licensed under `AGPL-3.0-or-later`.

## 1. Overview & Design Philosophy

`dun-blur` (`declutter-me`) is a local-first personal knowledge management (PKM), life-domain organization, and task-prioritization app built around a Hexagonal (Ports-and-Adapters) Rust Core.

- **Local-First & Zero-Cloud by Default**: All user notes, custom graph nodes, and learned embeddings stay strictly on-device (`MobileAppData` on Android/iOS, `WebBrowserCache` on web demos, or `DesktopLocalRepo` on desktop). Cloud or remote sync executes only when explicitly triggered by the user.
- **Decay by Default**: Nothing lives forever unless the user chooses to keep it. Auto-created nodes require no forced review gate and decay automatically unless passively approved, deferred, or marked permanent.
- **Hybrid Neuro-Symbolic Intelligence**: Uses a compact, quantized sentence encoder (MiniLM, ~22M–33M params, INT8 ONNX) paired with deterministic Rust graph logic—keeping RAM under ~60–100 MB and latency under ~50 ms on low-end Android devices. Heavy generative/multimodal LLM triage remains behind an optional trait boundary.
- **Strict Hexagonal Isolation**: `dun-blur-core` has zero dependencies on ML runtimes (`ort`, `tract-onnx`), platform UI frameworks (Kotlin, Swift, Wasm), or network sync clients.

## 2. Workspace & Hexagonal Architecture

All dependencies point inward toward `dun-blur-core`. Outer crates implement driven traits or call driving use-case methods.

### Crate Naming Alignment

To preserve existing Android UniFFI, Compose Web/Wasm, CLI, and CI workflows, the Cargo workspace keeps the `dun-blur-*` crate prefix while mapping 1-to-1 to the hexagonal roles:

| Logical Role | Cargo Workspace Crate | Responsibility |
|---|---|---|
| `app-core` | `crates/dun-blur-core` | Pure Rust domain, ports (traits), matching, `aho-corasick` LSP index, TOML mindmap format, & decay logic |
| `adapter-repo-git` | `crates/dun-blur-repo-git` | Implements `GraphRepository` (`DesktopLocalRepo`) using human-readable TOML + derived centroid sidecar |
| `adapter-sync-optin` | `crates/dun-blur-sync-optin` | Implements `ExplicitSyncAdapter` (manual Git remote / Google / custom endpoint sync) |
| `adapter-embedder-onnx` | `crates/dun-blur-embedder-onnx` | Implements `TextEmbedder` (`tract-onnx` + INT8 MiniLM + pure-Rust WordPiece tokenizer) |
| `shell-mobile` + `adapter-repo-sqlite` | `crates/dun-blur-ffi` | UniFFI / `cargo-ndk` bindings for Android (Kotlin) & iOS (Swift) + Turso/SQLite storage |
| `shell-web` + `adapter-repo-web` | `crates/dun-blur-wasm` | Wasm Web Worker + browser IndexedDB storage |
| `shell-desktop` (CLI) | `crates/dun-blur-cli` | Native terminal runner for local testing & TOML export/import |

### Hard Dependency & Code Rules

- `dun-blur-core` (default features) MUST NOT depend on `ort`, `tract-onnx`, `rusqlite`, `web-sys`, `uniffi`, or network clients.
- `dun-blur-core` MUST use explicit `Result<T, CoreError>` and exhaustive `match` arms without `unwrap()` / `expect()` panics in library code.
- All third-party dependencies MUST have their licenses recorded in `THIRD_PARTY_LICENSES.md` (`./scripts/generate-third-party-licenses.sh`).

## 3. Two-Tier Knowledge Graph & Decay State Machine

The graph separates immutable starter scaffolding from mutable user-owned data.

### 3.1 Layer Origins

- **`LayerOrigin::Predefined` (Deterministic Starter Layers)**:
  - Bundled read-only scaffolding covering 7 universal life pillars (`Relationships`, `Family`, `Health`, `Finance`, `Food`, `Holidays`, `Work`), common action verbs (`Research`, `Book`, `Buy`, `Plan`, `FollowUp`), and starter sub-node templates.
  - Safe to update across app versions without touching user data or polluting sync diffs.
- **`LayerOrigin::UserDefined` (Personal Dynamic Layers)**:
  - Created by the user or auto-created by the intake pipeline.
  - Stores personal threads, projects, aliases (for LSP linking), notes/attachments, custom child templates, lifecycle state, and adaptive centroid vectors (`Option<Vec<f32>>`).

### 3.2 Auto-Create & Decay Lifecycle Rules

- **Auto-Create (`Unreviewed`)**: High-confidence suggested nodes are created immediately on the Project Map in `LifecycleState::Unreviewed` (subtle dashed ring / muted tint). No forced review modal.
- **Passive Approval**: Opening/viewing an `Unreviewed` node silently transitions it to `Active`, sets `approved_at_epoch_s = now`, and sets `expires_at_epoch_s = now + 60 days`.
- **7-Day Unreviewed Check**: If an `Unreviewed` node goes 7 days without being viewed, surface a non-blocking drawer prompt: *"Is this still important?"*
  - No → `RecycleBin` (`deleted_at_epoch_s = now`).
  - Yes → `Active` (`expires_at_epoch_s = now + 60 days`).
- **60-Day Retention Check**: When an `Active` node passes `expires_at_epoch_s`, prompt with 4 one-tap actions:
  - Delete → `RecycleBin`.
  - Defer (60 days) → `expires_at_epoch_s = now + 60 days`.
  - Defer (2 years) → `expires_at_epoch_s = now + 730 days`.
  - Make Permanent → `LifecycleState::Permanent`, `expires_at_epoch_s = None`.
- **30-Day Recycle Bin Sweep**: Nodes in `RecycleBin` with `now - deleted_at_epoch_s >= 30 days` are permanently purged from storage along with any local attachments.

## 4. Neuro-Symbolic Matching, Indexing & On-Device Learning

When a user submits a Todo/intake note, `TodoGraphEngine::process_todo` runs a deterministic pipeline:

1. **Stage 1: Lexical & Alias Pre-Match (`<1 ms`, Zero ML)**
   - Strip common action prefixes (`do`, `research`, `check`, `book`, `buy`, `plan`) to extract candidate phrases.
   - Run exact and fuzzy matching (`nucleo-matcher`) against `UserDefined` node titles and aliases (excluding `RecycleBin`).
   - High-confidence hits short-circuit or boost candidate scores.
2. **Stage 2: Semantic Embedding & Two-Tier Scoring (`~15–40 ms` on low-end mobile CPU)**
   - Call `TextEmbedder::embed(&note.text)` using a single pre-loaded INT8 quantized MiniLM encoder (384-dim L2-normalized vector).
   - Compute cosine similarity (`dot_product` on normalized vectors) against:
     - `LayerOrigin::UserDefined` (Priority 1): matches active projects, trips, or people first.
     - `LayerOrigin::Predefined` (Priority 2): evaluates top-level `LifePillar`s for fallback routing and multi-pillar detection.
3. **Stage 3: Auto-Creation, Cross-Linking & Optional Clarification**
   - Emits structured `AddOnAction` outputs (`AttachToNode`, `CrossLinkPillar`, `CreateSubNode`, `CreateUserNode`).
   - High-confidence matches (`>= match_threshold`): auto-create resulting nodes directly in `LifecycleState::Unreviewed`.
   - Ambiguous matches: surface 1–3 MCQ chips (e.g., pillar or urgency) before auto-creating.
   - Multi-pillar cross-linking: if a secondary match clears `match_threshold` under a different `LifePillar`, emit `CrossLinkPillar`.
   - **On-Device Personalization (Zero Backprop)**: When a user approves or manually moves a note into `node_id`, update that node's centroid via bounded EMA with `alpha = max(0.1, 1.0 / (n + 1.0))` and L2-renormalize:
     `c_new = normalize((1 - alpha) * c_old + alpha * v)`
4. **Stage 4: Local LSP Symbol Table (`aho-corasick`)**
   - In-memory `GraphSymbolIndex` built from all non-`RecycleBin` node titles and aliases (skipping 1–2 char tokens; enforcing whole-word boundaries).
   - Returns `(byte_range, target_node_id)` spans for note auto-highlighting, tap-to-jump Go to Definition, and incoming backlinks.

## 5. Driven Ports, TOML Mindmap Storage & Opt-In Sync

- **`TextEmbedder`**: Driven embedding port (`embed(&self, text: &str) -> Result<Vec<f32>, CoreError>`).
- **`GraphRepository`**: Driven persistence port targeting `StorageTarget::{MobileAppData, WebBrowserCache, DesktopLocalRepo}`. Persists ONLY `LayerOrigin::UserDefined` nodes and `TodoNote`s.
- **Human-Readable TOML Mindmap Format (`schema_version = 1`)**:
  - Canonical format for `dun-blur-repo-git` (`DesktopLocalRepo`) and portable export/import across Android, Web, and Desktop.
  - Deterministic sorted node/note output for clean Git diffs.
  - Excludes `LayerOrigin::Predefined` scaffolding and omits dense 384-dim `centroid` float arrays from human-edited `.toml` files (centroids live in a derived local sidecar cache).
- **`ExplicitSyncAdapter` (Strictly Opt-In)**:
  - `SyncService::{Google, GitRemote, CustomEndpoint}` with `sync_now(&mut self, repo: &mut dyn GraphRepository) -> Result<SyncReport, CoreError>`.
  - `TodoGraphEngine` holds **no** reference to `ExplicitSyncAdapter`. Sync is invoked exclusively by explicit user action and resolves conflicts deterministically on `last_touched_epoch_s` while preserving `RecycleBin` tombstones until 30-day purge.

## 6. Low-End Android Performance Budget

| Component | Target Constraint | Strategy |
|---|---|---|
| Model Weights | ~22M–33M params (INT8, ~23–35 MB) | Single shared singleton instance loaded off the UI thread |
| Peak RAM Overhead | `< 80–100 MB` total | Pre-normalized `f32` centroids in memory; no local generative LLMs in v1 |
| Inference Latency | `< 50 ms` per Todo | Lexical short-circuit first; max sequence length `<= 64` tokens |
| Battery & Thermals | Zero background compute | On-demand inference on submit only; zero background sync daemons |
