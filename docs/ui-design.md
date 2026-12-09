# UI Design Document: declutter-me

**Scope:** Presentation layer across Linux (Ratatui), Android (Kotlin / Jetpack Compose), and iOS (Swift / SwiftUI).

**Rule of Thumb:** Every client is a thin, stateless shell. It renders immutable state snapshots from `declutter-core` (via UniFFI on mobile) and forwards user actions back to Rust.

---

## 1. Core UI Principles ("The Tiny Viewport")

- **Zero Red Badges**: No overdue counters, no unread notification dots, no guilt-inducing red text. Neglected tasks simply lose visual contrast (fade to muted grey) before quietly archiving.
- **Hard Cap of 3**: The active desk never renders more than 3 items per bucket. Everything else stays behind a collapsed `"Vault / Waiting On"` drawer for peripheral reassurance without visual clutter.
- **Draft vs. Committed Visuals**: Automation (`DRAFT` fluid blocks, suggested links) always renders with dashed borders and lower opacity. User-approved items (`ACCEPTED`) and calendar `hard_anchors` render with solid fills.
- **Sub-2-Second Capture**: Getting a thought out of your head must never require picking a folder, tag, date, or project.

---

## 2. Core Screens & User Flows

All three platforms implement the same five views, adapted to their native idioms.

### 2.1 Quick Capture (The Raw Sink)
- **Trigger**: Global hotkey / CLI (`declutter add "thought"`) on Linux; 1-tap Glance (Android) or WidgetKit (iOS) home-screen widget; floating `+` button inside the app.
- **UI**: A single text input box with the keyboard immediately focused. No metadata fields.
- **Action**: Pressing Enter / Submit calls `capture_raw(text)`, flashes a subtle confirmation, and immediately closes the sheet/widget.

### 2.2 30-Second Morning Briefing (Modal / First-Open Flow)
Triggered once per day (or manually re-run). Designed to be completed in under 30 seconds:
- **Check-In Strip**:
  - Auto-proposed Day Mode chip (`Work Day`, `Family Day`, `Holiday`, `Rest Day`) — tap to override.
  - Energy Selector: 3 large segmented buttons (`Deep`, `Steady`, `Low`).
- **Proposed Timeline**:
  - Shows today's `hard_anchors` (solid, locked) alongside `declutter-core`'s proposed `fluid_blocks` (dashed, ranked by Energy → Importance → Urgency).
- **Propose & Veto Controls**:
  - Tap / Swipe Right → `ACCEPTED` (border turns solid).
  - Swipe Left / `X` → `VETOED` (block disappears; next ranked item can backfill).
  - Single **"Start Day"** CTA commits the active schedule.

### 2.3 The Active Desk (Home Screen)
Split into two clean zones (or toggleable tabs on smaller phone screens):
- **Top 3 Focus Cards**:
  - Displays item title, Domain Lens tag (`MAKER` / `MANAGER` / `BET`), estimated duration, and the previous single-sentence breadcrumb directly underneath in muted italic text.
  - Lens-specific cues:
    - `MAKER` cards show `workspace_ref` (repo/branch).
    - `MANAGER` cards show `waiting_on` person/blocker.
    - `BET` cards show the 1-line `riskiest_bet`.
- **Compact Day Strip**: Vertical timeline showing current time, upcoming `hard_anchors`, and `ACCEPTED` `fluid_blocks`.
- **Collapsed Footer Drawer**: `Vault & Waiting On (N)` — stays shut by default; expands only when you want to search or pull something manually.

### 2.4 Focus Mode & Breadcrumb Exit
- **Active State**: Full-screen distraction-free view showing only the current item, its `workspace_ref` or notes, a passive timer, and a quick-capture button (for stray thoughts that pop up mid-focus).
- **Exit Gate (The Breadcrumb Prompt)**: Tapping **Done** or **Pause** opens a single-line prompt:
  > *"Where is your head at right now? (1 sentence for future you)"*
  
  Saving calls `save_breadcrumb(item_id, sentence)` and returns to the Active Desk.

### 2.5 Decision Needed (Triage Inbox)
- **Visibility**: Hidden completely unless `declutter-core` flags a trigger (e.g., 3+ uncategorized `raw_dumps` have clustered, or a borderline semantic link needs a human tie-breaker).
- **UI**: Swipeable card stack showing the raw dump + top 3 proposed categories/links. One tap to **Accept**, **Reassign**, or **Veto** (`TOMBSTONE`).

---

## 3. Platform-Specific Implementations

| Feature | Linux (Ratatui TUI) | Android (Kotlin + Compose) | iOS (Swift + SwiftUI) |
| --- | --- | --- | --- |
| **Navigation** | Vim-style keys (`j`/`k`, `a` accept, `x` veto, `c` capture, `1`–`4` Day Modes). | Bottom bar (Desk, Timeline, Vault) + Material 3 gestures. | Native `TabView` + SwiftUI swipe actions. |
| **Quick Capture** | CLI subcommand (`declutter add "..."`) or `c` modal in TUI. | Jetpack Glance home-screen widget + Quick Settings Tile. | WidgetKit lock/home-screen widget + Action Button / Shortcut. |
| **Vault Switching** | CLI flag (`--vault work`) or top-bar toggle. | Top-left Profile Pill (Work / Home) with subtle accent color shift. | Top-left Profile Pill (Work / Home) with subtle accent color shift. |
| **Secret Storage** | Linux `secret-service` (passed to core at sync). | Android Keystore (encrypted prefs passed to core). | iOS Keychain (passed to core). |
| **Background Sync** | `systemd` user timer or background daemon. | `WorkManager` periodic task (15–30 min `.ics` + `turso` sync). | `BGTaskScheduler` background app refresh. |

---

## 4. State Flow & UniFFI UI Contract

To keep all UI shells dead simple, clients never query SQLite or compute rankings. They follow a strict unidirectional loop:

1. **Load**: Client (`declutter-tui`, Android `ViewModel`, iOS `ObservableObject`) calls `engine.get_desk_snapshot(date)` on a background thread.
2. **Render**: `declutter-core` returns a flat, pre-sorted `DeskSnapshot` struct (active Day Mode, Top 3 cards, timeline blocks, collapsed vault count, pending decision count).
3. **Mutate**: User taps Accept/Veto or saves a breadcrumb → UI calls the single core / UniFFI method (`capture_raw`, `save_breadcrumb`, accept/veto) → Rust updates `human.db` → UI re-fetches `DeskSnapshot`.
