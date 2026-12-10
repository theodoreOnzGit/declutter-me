# Repository Guidelines

## Git Workflow

- **Work on `develop`**: All development and commits must be done on the `develop` branch (or feature branches branched off `develop`). Do not commit directly to `main`.
- **Squash merge to `main` only when requested**: Only squash-merge `develop` into `main` when explicitly instructed by the user. Use a squash merge (`git merge --squash develop` or GitHub's "Squash and merge" on a PR) with a clear, descriptive commit message.
- **Keep `develop` synced**: After squash-merging `develop` into `main`, sync `develop` with `main` (e.g., `git checkout develop && git merge main` or resetting `develop` to `main`) to avoid merge conflicts on future squash merges.
- **Web demo branch (`web-deploy`)**: The GitHub Pages web demo deployment workflow (`.github/workflows/web-deploy.yml`) triggers **only** on pushes to `web-deploy`.
- **Release workflow (`main` only)**: The Android APK release workflow triggers **only** on pushes (squash merges) to `main`.

## Project Structure

- **Rust workspace**: This repository is organized as a Rust Cargo workspace.

## Issue Tracking

- **GitHub Issues**: Use GitHub Issues (`gh issue`) to track design discovery, architecture, milestones, tasks, and bugs.

## Hard Rules

- **Copyright ownership**: All copyright in this repository belongs to **Victor Ong and Theodore Ong** (`Copyright (C) 2026 Victor Ong and Theodore Ong`, see `NOTICE` and `LICENSE`).
- **No monetization content**: Nothing about monetization, pricing, payments, Play Store fees, or IAPs may ever be added to the repository (code, docs, README, releases) or GitHub Issues.
- **Open-source license attribution**: All third-party dependencies (Rust crates, Kotlin/Gradle libraries, Web/JS packages, and third-party assets/palettes) must have their open-source licenses recorded in `THIRD_PARTY_LICENSES.md` with required copyright/license notices preserved. Update `THIRD_PARTY_LICENSES.md` (run `./scripts/generate-third-party-licenses.sh` for Rust crates) whenever dependencies are added, updated, or removed.

## UI & Cognitive Design Laws

All UI and interaction changes must adhere to these principles:

### Clarity & Cognitive Load
- **Don't Make Me Think** *(Steve Krug)*: Every screen, button, and label must be self-evident in under a second; simplify any abbreviation or ambiguous icon.
- **Speak the User's Language** *(Jakob Nielsen)*: Use plain, human words instead of internal jargon or schema names (e.g., never surface `est_minutes` or cryptic codes like `BET`).
- **Hick's Law** *(William Edmund Hick & Ray Hyman)*: Decision time grows with choices—fewer visible options and controls create a calmer, faster interface.
- **Miller's Law (Chunking)** *(George A. Miller)*: Working memory holds ~5–7 items; group information into small, distinct chunks (e.g., the 3+1 Desk grid).
- **Recognition Over Recall** *(Jakob Nielsen)*: Surface needed context right where the user acts (e.g., single-sentence breadcrumbs) rather than making them remember.

### Layout & Visual Hierarchy
- **Progressive Disclosure** *(Jakob Nielsen)*: Show only essentials up front; tuck secondary navigation, settings, and metadata one layer deeper (e.g., inside the `☰` menu).
- **Aesthetic & Minimalist Design** *(Jakob Nielsen)*: Remove any label, badge, or divider that does not earn its pixels.
- **Law of Proximity** *(Gestalt Psychology — Max Wertheimer)*: Group related items via spacing and separate distinct ideas with whitespace instead of heavy borders or boxes.
- **Clear Visual Hierarchy**: Use size, weight, and contrast to guide the eye in order (e.g., bold title → muted italic breadcrumb → faded vault preview).
- **Jakob's Law** *(Jakob Nielsen)*: Rely on familiar conventions (`☰` menu, tapping cards to open) rather than inventing novel gestures.

### Interaction & Ergonomics
- **Fitts's Law** *(Paul Fitts)*: Larger, closer targets are faster to tap—make primary actions large (whole-card tap targets) and keep frequent actions within thumb reach.
- **Clear Signifiers (Affordance)** *(Don Norman)*: Interactive controls must look tappable; drafts and disabled states must look visually distinct (e.g., dashed/low-opacity vs. solid).
- **Visibility of System Status** *(Jakob Nielsen)*: Provide immediate, subtle feedback for every action (save confirmation, clear accepted/vetoed state change).
- **Design for Forgiveness** *(Jakob Nielsen)*: Make accidental or destructive actions easy to undo (e.g., soft archive or Undo snackbar instead of silent permanent deletion).
