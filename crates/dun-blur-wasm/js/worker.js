// Dedicated Web Worker hosting dun-blur-wasm off the main UI thread.
// Uses standard postMessage (no COOP/COEP or SharedArrayBuffer required for GitHub Pages).

import init, { WasmEngine } from "../pkg/dun_blur_wasm.js";

let engine = null;

async function ensureReady() {
  if (!engine) {
    await init();
    engine = new WasmEngine();
  }
  return engine;
}

self.onmessage = async (event) => {
  const { id, method, args = [] } = event.data || {};
  try {
    const core = await ensureReady();
    if (typeof core[method] !== "function") {
      throw new Error(`Unknown dun-blur-wasm method: ${method}`);
    }
    const result = await core[method](...args);
    self.postMessage({ id, ok: true, result });
  } catch (err) {
    self.postMessage({
      id,
      ok: false,
      error: err instanceof Error ? err.message : String(err),
    });
  }
};
