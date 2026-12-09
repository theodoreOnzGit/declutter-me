#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
ANDROID_HOME="${ANDROID_HOME:-/opt/android-sdk}"

NDK_DIR="$(find "${ANDROID_HOME}/ndk" -maxdepth 1 -mindepth 1 -type d | sort -V | tail -n 1)"
if [[ -z "${NDK_DIR}" ]]; then
    echo "ERROR: No Android NDK found under ${ANDROID_HOME}/ndk" >&2
    exit 1
fi

TOOLCHAIN="${NDK_DIR}/toolchains/llvm/prebuilt/linux-x86_64"
export CC_aarch64_linux_android="${TOOLCHAIN}/bin/aarch64-linux-android26-clang"
export CXX_aarch64_linux_android="${TOOLCHAIN}/bin/aarch64-linux-android26-clang++"
export AR_aarch64_linux_android="${TOOLCHAIN}/bin/llvm-ar"
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="${TOOLCHAIN}/bin/aarch64-linux-android26-clang"

echo "==> Building dun-blur-ffi for aarch64-linux-android (release)..."
cd "${ROOT_DIR}"
cargo build -p dun-blur-ffi --lib --release --target aarch64-linux-android

JNILIBS_DIR="${ROOT_DIR}/android/app/src/androidMain/jniLibs/arm64-v8a"
mkdir -p "${JNILIBS_DIR}"
cp "${ROOT_DIR}/target/aarch64-linux-android/release/libdun_blur_ffi.so" "${JNILIBS_DIR}/libdun_blur_ffi.so"

echo "==> Generating Kotlin UniFFI bindings..."
cargo run -p dun-blur-ffi --bin uniffi-bindgen -- generate \
    --library "${ROOT_DIR}/target/aarch64-linux-android/release/libdun_blur_ffi.so" \
    --language kotlin \
    --out-dir "${ROOT_DIR}/android/app/src/androidMain/kotlin"

echo "==> Building Android APK (assembleDebug)..."
cd "${ROOT_DIR}/android"
gradle :app:assembleDebug

APK_PATH="${ROOT_DIR}/android/app/build/outputs/apk/debug/app-debug.apk"
echo "==> Done! Installable APK ready at: ${APK_PATH}"
ls -lh "${APK_PATH}"
