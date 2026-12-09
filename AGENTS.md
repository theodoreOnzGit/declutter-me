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

- **No monetization content**: Nothing about monetization, pricing, payments, Play Store fees, or IAPs may ever be added to the repository (code, docs, README, releases) or GitHub Issues.
