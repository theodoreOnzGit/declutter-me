// Dedicated Web Worker hosting dun-blur-wasm off the main UI thread.
// Uses standard postMessage (no COOP/COEP or SharedArrayBuffer required for GitHub Pages).

import init, { WasmEngine } from "../pkg/dun_blur_wasm.js";

const engines = new Map();
let activeProfile = "work";
let initialized = false;

async function ensureInit() {
  if (!initialized) {
    await init();
    initialized = true;
  }
}

async function openProfileEngine(profile) {
  await ensureInit();
  const key = (profile || "work").toLowerCase();
  if (!engines.has(key)) {
    const instance = await WasmEngine.open(key);
    engines.set(key, instance);
  }
  activeProfile = key;
  return engines.get(key);
}

self.onmessage = async (event) => {
  const { id, method, args = [] } = event.data || {};
  try {
    if (method === "openProfile") {
      await openProfileEngine(args[0] || "work");
      self.postMessage({ id, ok: true, result: "null" });
      return;
    }

    const core = await openProfileEngine(activeProfile);
    if (method === "dispatchJson") {
      const [rpcMethod, argsJson = "{}"] = args;
      const result = await core.dispatchJson(rpcMethod, argsJson);
      self.postMessage({ id, ok: true, result });
      return;
    }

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
