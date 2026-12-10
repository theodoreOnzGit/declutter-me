#!/usr/bin/env bash
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
OUT="${REPO_ROOT}/THIRD_PARTY_LICENSES.md"

cd "${REPO_ROOT}"

cat > "${OUT}" <<'EOF'
# Third-Party Open-Source Licenses

`dun-blur` (`declutter-me`) — **Copyright (C) 2026 Victor Ong and Theodore Ong** — is licensed under **AGPL-3.0-or-later** (see [`LICENSE`](LICENSE) and [`NOTICE`](NOTICE)) and builds upon the open-source libraries and color palettes listed below.

> **Maintainers:** Whenever dependencies are added, updated, or removed, regenerate this file with `./scripts/generate-third-party-licenses.sh` and update the Kotlin/Gradle or Web sections below (Hard Rule in [`AGENTS.md`](AGENTS.md)).

## Kotlin Multiplatform, Compose & Android Dependencies

| Library | Version | License | Source |
|---|---|---|---|
| Kotlin Multiplatform & Stdlib (`org.jetbrains.kotlin`) | 2.0.21 | Apache-2.0 | https://github.com/JetBrains/kotlin |
| Compose Multiplatform (`org.jetbrains.compose`: runtime, foundation, material3, ui) | 1.7.0 | Apache-2.0 | https://github.com/JetBrains/compose-multiplatform |
| Kotlinx Coroutines (`org.jetbrains.kotlinx:kotlinx-coroutines-core`, `kotlinx-coroutines-android`) | 1.9.0 | Apache-2.0 | https://github.com/Kotlin/kotlinx.coroutines |
| Android Gradle Plugin (`com.android.application`) | 8.5.2 | Apache-2.0 | https://android.googlesource.com/platform/tools/base |
| AndroidX Core KTX (`androidx.core:core-ktx`) | 1.13.1 | Apache-2.0 | https://github.com/androidx/androidx |
| AndroidX Activity Compose (`androidx.activity:activity-compose`) | 1.9.3 | Apache-2.0 | https://github.com/androidx/androidx |
| Java Native Access (`net.java.dev.jna:jna`) | 5.15.0 | Apache-2.0 OR LGPL-2.1-or-later | https://github.com/java-native-access/jna |

## Design & Color Palette Attribution

| Asset | License | Attribution |
|---|---|---|
| Gruvbox Color Scheme | MIT | Copyright (c) 2012 Pavel Pertsev (`morhetz/gruvbox`, https://github.com/morhetz/gruvbox) |

## Direct Rust Workspace Dependencies

| Crate | Version | SPDX License | Repository |
|---|---|---|---|
EOF

cargo metadata --format-version 1 | jq -r '
  .workspace_members as $wm |
  ([.packages[] | select(.id as $id | $wm | index($id)) | .dependencies[].name] | unique) as $direct |
  .packages[] |
  select(.source != null and (.name as $n | $direct | index($n))) |
  "| `\(.name)` | \(.version) | \(.license // "See repository") | \(.repository // .homepage // "—") |"
' | sort -u >> "${OUT}"

cat >> "${OUT}" <<'EOF'

## Full Transitive Rust Crate Inventory

Auto-generated from `Cargo.lock` via `cargo metadata`:

| Crate | Version | SPDX License | Repository |
|---|---|---|---|
EOF

cargo metadata --format-version 1 | jq -r '
  .packages[] |
  select(.source != null) |
  "| `\(.name)` | \(.version) | \(.license // "See repository") | \(.repository // .homepage // "—") |"
' | sort -u >> "${OUT}"

cat >> "${OUT}" <<'EOF'

## Common License Texts & References

- **Apache-2.0**: https://www.apache.org/licenses/LICENSE-2.0
- **MIT**: https://opensource.org/licenses/MIT
- **MPL-2.0**: https://www.mozilla.org/en-US/MPL/2.0/
- **BSD-2-Clause / BSD-3-Clause**: https://opensource.org/licenses/BSD-3-Clause
- **LGPL-2.1-or-later**: https://www.gnu.org/licenses/old-licenses/lgpl-2.1.html
- **Unicode-3.0**: https://www.unicode.org/license.txt
- **Unlicense**: https://unlicense.org/
EOF

echo "Generated ${OUT}"
