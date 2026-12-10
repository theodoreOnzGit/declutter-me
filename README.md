# dun-blur (`declutter-me`)

A calm, local-first personal desk and project map built with a shared Rust core (`dun-blur-core`), Turso/IndexedDB persistence, and a Compose Multiplatform UI targeting Android and Web (WebAssembly).

## Repository Layout

- `crates/dun-blur-core` — Shared Rust domain engine (Rule-of-Three Desk, Morning Check-In, Project Map, LSP symbol linking, decay lifecycle, Turso & snapshot storage).
- `crates/dun-blur-ffi` — UniFFI bridge exposing `dun-blur-core` to Android/Kotlin.
- `crates/dun-blur-wasm` — `wasm-bindgen` + Web Worker + IndexedDB (`dun_blur_vaults`) bridge for the Web app.
- `crates/dun-blur-cli` — Lightweight local CLI for quick testing against a Turso database file.
- `android/` — Compose Multiplatform app (`commonMain`, `androidMain`, `wasmJsMain`).
- `scripts/` — Helper build and license scripts (`build-web-wasm.sh`, `build-android-apk.sh`, `generate-third-party-licenses.sh`).

## Prerequisites

- **Rust** (stable, edition 2024) via [`rustup`](https://rustup.rs/)
- **JDK 21** (required by Gradle / Compose Multiplatform)
- **Gradle 8.8+** (on `PATH` as `gradle`)
- **Python 3** (or any static HTTP server) for serving the Web build locally
- **Android SDK + NDK** (only needed if building the Android APK)

Clone and switch to `develop`:

```bash
git clone https://github.com/theodoreOnzGit/declutter-me.git
cd declutter-me
git checkout develop
```

---

## 1. Build & Test the Web App Locally (Fastest)

The Web app runs the real Rust `dun-blur-wasm` engine in a Web Worker backed by browser IndexedDB.

1. Add the WebAssembly Rust target:

   ```bash
   rustup target add wasm32-unknown-unknown
   ```

2. Build the Rust Wasm worker and stage its assets into `android/app/src/wasmJsMain/resources/wasm/`:

   ```bash
   ./scripts/build-web-wasm.sh
   ```

   *(This automatically fetches or installs the exact `wasm-bindgen` CLI version locked in `Cargo.lock`.)*

3. Build the Compose for Web production bundle:

   ```bash
   gradle -p android :app:wasmJsBrowserDistribution --no-daemon
   ```

   *(Ensure `JAVA_HOME` points to JDK 21 if your system default Java differs.)*

4. Serve the generated bundle locally:

   ```bash
   python3 -m http.server 8080 --directory android/app/build/dist/wasmJs/productionExecutable
   ```

5. Open `http://localhost:8080` in a Chromium/Firefox/Safari browser with WebAssembly GC support.
   - All Desk state persists locally in browser IndexedDB (`dun_blur_vaults`).
   - Theme (`Gruvbox Light` / `Gruvbox Dark`) and active Space (`Work` / `Home`) persist in `localStorage`.

---

## 2. Build & Install the Android APK

1. Add the Android ARM64 Rust target:

   ```bash
   rustup target add aarch64-linux-android
   ```

2. Ensure `JAVA_HOME` (JDK 21) and `ANDROID_HOME` (with an Android NDK installed under `$ANDROID_HOME/ndk/`) are exported:

   ```bash
   export JAVA_HOME=/usr/lib/jvm/java-21-openjdk-amd64
   export ANDROID_HOME=/path/to/android-sdk
   ```

3. Build the native Rust `.so`, regenerate Kotlin UniFFI bindings, and assemble the debug APK:

   ```bash
   ./scripts/build-android-apk.sh
   ```

   *(Note: `scripts/build-android-apk.sh` defaults to the `linux-x86_64` NDK prebuilt toolchain directory; on macOS/Windows, update `TOOLCHAIN` in the script to match your host prebuilt folder.)*

4. Install onto a connected device or emulator:

   ```bash
   adb install -r android/app/build/outputs/apk/debug/app-debug.apk
   ```

---

## 3. Run the Rust Tests & CLI

Run the workspace unit and integration tests:

```bash
cargo test -p dun-blur-core --all-features
cargo test -p dun-blur-ffi
cargo test -p dun-blur-wasm
```

Try the local CLI (defaults to `work_human.db`, or pass `--db <path>`):

```bash
cargo run -p dun-blur-cli -- --db /tmp/test.db seed
cargo run -p dun-blur-cli -- --db /tmp/test.db desk
cargo run -p dun-blur-cli -- --db /tmp/test.db capture "Follow up on hardware prototype"
```

---

## Third-Party Licenses & Copyright

Whenever dependencies are added, updated, or removed, regenerate `THIRD_PARTY_LICENSES.md`:

```bash
./scripts/generate-third-party-licenses.sh
```

Copyright (C) 2026 Victor Ong and Theodore Ong.  
Licensed under the GNU Affero General Public License v3.0 or later (`AGPL-3.0-or-later`). See `LICENSE`, `NOTICE`, and `THIRD_PARTY_LICENSES.md` for details.
