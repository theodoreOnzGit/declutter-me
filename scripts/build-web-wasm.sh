#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "${ROOT_DIR}"

# Match wasm-bindgen CLI version exactly to the wasm-bindgen crate locked in Cargo.lock
WB_VERSION="$(
  awk '
    $0 == "name = \"wasm-bindgen\"" { found=1; next }
    found && $1 == "version" { gsub(/"/, "", $3); print $3; exit }
  ' Cargo.lock
)"

if [[ -z "${WB_VERSION}" ]]; then
  echo "ERROR: Could not determine wasm-bindgen version from Cargo.lock" >&2
  exit 1
fi

BIN_DIR="${ROOT_DIR}/target/tools/wasm-bindgen-${WB_VERSION}"
WB_BIN="${BIN_DIR}/wasm-bindgen"

if [[ ! -x "${WB_BIN}" ]]; then
  # Reuse globally installed wasm-bindgen only if its version matches Cargo.lock exactly
  if command -v wasm-bindgen >/dev/null 2>&1 && [[ "$(wasm-bindgen --version | awk '{print $2}')" == "${WB_VERSION}" ]]; then
    WB_BIN="$(command -v wasm-bindgen)"
  else
    mkdir -p "${BIN_DIR}"
    ARCH="$(uname -m)"
    OS="$(uname -s)"
    if [[ "${OS}" == "Linux" && "${ARCH}" == "x86_64" ]]; then
      TARBALL_URL="https://github.com/rustwasm/wasm-bindgen/releases/download/${WB_VERSION}/wasm-bindgen-${WB_VERSION}-x86_64-unknown-linux-musl.tar.gz"
      echo "==> Downloading wasm-bindgen CLI ${WB_VERSION}..."
      if curl -fsSL "${TARBALL_URL}" -o "${BIN_DIR}/wb.tar.gz"; then
        tar -xzf "${BIN_DIR}/wb.tar.gz" -C "${BIN_DIR}" --strip-components=1
        rm -f "${BIN_DIR}/wb.tar.gz"
        chmod +x "${WB_BIN}"
      else
        rm -f "${BIN_DIR}/wb.tar.gz"
      fi
    fi
    if [[ ! -x "${WB_BIN}" ]]; then
      echo "==> Installing wasm-bindgen-cli ${WB_VERSION} via cargo..."
      cargo install wasm-bindgen-cli --version "${WB_VERSION}" --locked --root "${ROOT_DIR}/target/tools/cargo-wb"
      WB_BIN="${ROOT_DIR}/target/tools/cargo-wb/bin/wasm-bindgen"
    fi
  fi
fi

echo "==> Building dun-blur-wasm for wasm32-unknown-unknown (release)..."
cargo build -p dun-blur-wasm --release --target wasm32-unknown-unknown

PKG_DIR="${ROOT_DIR}/crates/dun-blur-wasm/pkg"
rm -rf "${PKG_DIR}"
mkdir -p "${PKG_DIR}"

echo "==> Generating wasm-bindgen web glue (${WB_VERSION})..."
"${WB_BIN}" \
  --target web \
  --no-typescript \
  --out-dir "${PKG_DIR}" \
  "${ROOT_DIR}/target/wasm32-unknown-unknown/release/dun_blur_wasm.wasm"

RES_WASM_DIR="${ROOT_DIR}/android/app/src/wasmJsMain/resources/wasm"
rm -rf "${RES_WASM_DIR}"
mkdir -p "${RES_WASM_DIR}/pkg" "${RES_WASM_DIR}/js"
cp -R "${PKG_DIR}/." "${RES_WASM_DIR}/pkg/"
cp "${ROOT_DIR}/crates/dun-blur-wasm/js/worker.js" "${RES_WASM_DIR}/js/worker.js"

echo "==> Done! WebAssembly worker assets staged at ${RES_WASM_DIR}"
ls -lh "${RES_WASM_DIR}/pkg/"
