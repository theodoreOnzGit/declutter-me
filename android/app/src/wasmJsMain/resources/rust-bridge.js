// Main-thread bridge routing Kotlin/WasmJs DunBlurBackend calls to the Rust dun-blur-wasm Web Worker.
(function () {
  let worker = null;
  let nextId = 1;
  const pending = new Map();

  function getWorker() {
    if (typeof Worker === "undefined") {
      throw new Error("Web Worker unavailable in this environment");
    }
    if (!worker) {
      worker = new Worker("./wasm/js/worker.js", { type: "module" });
      worker.onmessage = (event) => {
        const msg = event.data || {};
        const entry = pending.get(msg.id);
        if (!entry) return;
        pending.delete(msg.id);
        if (msg.ok) {
          entry.onSuccess(typeof msg.result === "string" ? msg.result : JSON.stringify(msg.result ?? null));
        } else {
          entry.onError(String(msg.error || "Unknown worker error"));
        }
      };
      worker.onerror = (err) => {
        const reason = err && err.message ? err.message : "Worker execution error";
        for (const [id, entry] of pending.entries()) {
          pending.delete(id);
          entry.onError(reason);
        }
      };
    }
    return worker;
  }

  globalThis.dunBlurCall = function (method, argsJson, onSuccess, onError) {
    try {
      const w = getWorker();
      const id = nextId++;
      pending.set(id, { onSuccess, onError });
      if (method === "openProfile") {
        let profile = "work";
        try {
          const parsed = JSON.parse(argsJson || "{}");
          if (parsed && parsed.profile) profile = String(parsed.profile);
        } catch (_) {}
        w.postMessage({ id, method: "openProfile", args: [profile] });
      } else {
        w.postMessage({ id, method: "dispatchJson", args: [method, argsJson || "{}"] });
      }
    } catch (e) {
      onError(e instanceof Error ? e.message : String(e));
    }
  };
  globalThis.dunBlurTodayIsoDate = function () {
    const now = new Date();
    const y = now.getFullYear();
    const m = String(now.getMonth() + 1).padStart(2, "0");
    const d = String(now.getDate()).padStart(2, "0");
    return `${y}-${m}-${d}`;
  };
})();
