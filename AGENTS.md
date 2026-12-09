# Repository Guidelines

## Git Workflow

- **Work on `develop`**: All development and commits must be done on the `develop` branch (or feature branches branched off `develop`). Do not commit directly to `main`.
- **Squash merge to `main`**: When changes on `develop` are ready to be integrated into `main`, use a squash merge (`git merge --squash develop` or GitHub's "Squash and merge" on a PR) with a clear, descriptive commit message.
- **Keep `develop` synced**: After squash-merging `develop` into `main`, sync `develop` with `main` (e.g., `git checkout develop && git merge main` or resetting `develop` to `main`) to avoid merge conflicts on future squash merges.
