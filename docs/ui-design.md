# UI Design Document: dun-blur (v1.1)

**Scope:** Presentation layer across Android (Kotlin + Jetpack Compose), iOS (Swift + SwiftUI), and Linux (Ratatui TUI).

**Rule of Thumb:** Every client is a thin, stateless shell. It renders immutable state snapshots from `dun-blur-core` (via UniFFI on mobile) and forwards user actions back to Rust.

---

## 1. Core UI Principles ("Silent Vault, Tiny Viewport")

- **Hard Cap of 3**: At most 3 active focus items surface on the Desk. Everything else stays in a muted Vault for peripheral reassurance.
- **Zero Guilt / Zero Red Badges**: No overdue counters, no unread dots, no red text. Neglected `TASK` items naturally fade and archive; `EVIDENCE` nodes never decay.
- **Propose & Veto**: Automation drafts schedule blocks (`DRAFT`, dashed border) and semantic links, never silently mutating user state. User approves (`ACCEPTED`, solid) or permanently vetoes (`TOMBSTONE`).
- **Single-Sentence Breadcrumbs**: Exiting Focus Mode requires one raw sentence capturing mental state for instant context restoration next session.
- **Strict IP Isolation**: Separate `turso` files per life boundary (`work_human.db` vs. `home_human.db`) plus read-only `public_corpus.db` attached via `ATTACH DATABASE`.

---

## 2. Android / Jetpack Compose Specification

### 2.1 Visual & System Chrome
- **Edge-to-Edge Status Bar**: `SystemBarStyle.light(TRANSPARENT, TRANSPARENT)` on light themes (and reactive dark style on dark themes) so status bar icons are always readable.
- **Zero Persistent Clutter on Desk**:
  - No persistent bottom navigation bar on the Desk screen.
  - No floating action button (`+`) on the Desk screen.
  - No Day Strip on the Desk screen (lives exclusively in Timeline).
  - No top-bar Vault pill, theme icon, or Briefing link on the Desk screen.

### 2.2 Minimal Top App Bar
- Left: `dun-blur` title (subtle, clean typography).
- Right: Single Main Menu button (`☰` / `Icons.Rounded.Menu`). Nothing else in the top bar.

### 2.3 Home Screen: The 2×2 Square Grid (Desk)
Vertically centered (`Alignment.Center`) with generous breathing room above and below. Fixed 2×2 layout: two `Row`s of `Modifier.weight(1f).aspectRatio(1f)` tiles with `12.dp` spacing and `16.dp` horizontal padding.

- **Slots 1–3 (Active Focus Squares)**:
  - Entire square is tappable to enter Focus Mode (no play arrow icon).
  - Top chip: `DOMAIN_LENS · est_minutes` (e.g., `MAKER · 90m`, `MANAGER · 30m`, `BET · 60m`).
  - Body: Item title (`maxLines = 3`, `TextOverflow.Ellipsis`).
  - Footer: Previous breadcrumb in muted italics (`maxLines = 2`, `TextOverflow.Ellipsis`).
  - Long metadata (`riskiest_bet`, `waiting_on`, `workspace_ref`) is omitted from the square and shown inside Focus Mode.
  - Empty slots (`<3` active items) render a subtle dashed placeholder so the 2×2 geometry never shifts.
- **Slot 4 (Bottom-Right — Greyed-Out Vault Square)**:
  - Permanently anchored in the bottom-right slot.
  - Muted, low-alpha card with a subtle dashed border.
  - Displays 3–4 faded single-line previews (`○ <truncated title>`) plus `+N in vault`.
  - Tapping anywhere opens the Vault screen.

### 2.4 Main Menu (`☰` Modal Bottom Sheet)
- **Navigation Row**: `Desk` · `Timeline` · `Vault`
- **Quick Capture**: Single 1-line text field (`capture_raw(text)`).
- **Controls**:
  - Morning Briefing button (re-run 30-second check-in)
  - Vault Profile Switcher: `Work` / `Home` pill toggle (subtle accent shift)
  - Theme Toggle: `Light` / `Dark` / `System`

### 2.5 Secondary Screens
- **Focus Mode**: Full-screen distraction-free view showing title, lens-specific context (`workspace_ref`, `waiting_on`, `riskiest_bet`), passive timer, stray-thought capture button, and mandatory 1-sentence breadcrumb modal on Done/Pause (`save_breadcrumb`).
- **Timeline (via Menu)**: Vertical Day Strip displaying `hard_anchors` (solid) and `fluid_blocks` (`DRAFT` dashed/low opacity; `ACCEPTED` solid), with `bottom = 32.dp` scroll padding.
- **Vault (via Menu or Slot 4)**: Searchable list of parked/waiting/decayed items + `raw_dumps`, plus Decision Needed triage stack (hidden unless 3+ uncategorized captures cluster).
- **30-Second Morning Briefing**: Auto-proposed Day Mode (`Work Day`, `Family Day`, `Holiday`, `Rest Day`), 3-option Energy selector (`Deep`, `Steady`, `Low`), and Accept / Veto proposal cards.
- **Quick Capture Widget (Jetpack Glance)**: 1-tap home-screen widget opening a zero-metadata text box with immediate keyboard focus; Enter calls `capture_raw(text)` and closes.
