use std::cell::RefCell;

use async_trait::async_trait;
use dun_blur_core::{
    Bucket, ClarificationAnswer, CoreError, Engine, InMemoryStorage, IntakeBundle, LlmEngine,
    LlmRequest, LlmResponse, Result as CoreResult, SystemClock,
};
use js_sys::{Function, Promise};
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;

/// Browser `LlmEngine` bridge that forwards prompts to a JS WebLLM (WebGPU) callback
/// when registered, or returns `CoreError::LlmUnavailable` for zero-AI offline mode.
#[derive(Default)]
pub struct JsLlmEngine {
    callback: RefCell<Option<Function>>,
}

impl JsLlmEngine {
    pub fn set_callback(&self, cb: Option<Function>) {
        *self.callback.borrow_mut() = cb;
    }
}

#[async_trait(?Send)]
impl LlmEngine for JsLlmEngine {
    fn is_available(&self) -> bool {
        self.callback.borrow().is_some()
    }

    async fn complete(&self, request: LlmRequest) -> CoreResult<LlmResponse> {
        let cb = self
            .callback
            .borrow()
            .clone()
            .ok_or_else(|| CoreError::Llm("WebLLM callback not registered".into()))?;
        let req_js = serde_wasm_bindgen::to_value(&request)
            .map_err(|e| CoreError::Llm(format!("serialize LlmRequest: {e}")))?;
        let ret = cb
            .call1(&JsValue::NULL, &req_js)
            .map_err(|e| CoreError::Llm(format!("WebLLM callback threw: {e:?}")))?;
        let value = if ret.is_instance_of::<Promise>() {
            JsFuture::from(Promise::from(ret))
                .await
                .map_err(|e| CoreError::Llm(format!("WebLLM promise rejected: {e:?}")))?
        } else {
            ret
        };
        let text = value
            .as_string()
            .ok_or_else(|| CoreError::Llm("WebLLM callback must resolve to a string".into()))?;
        Ok(LlmResponse { text })
    }
}

fn to_js_err(e: CoreError) -> JsValue {
    JsValue::from_str(&e.to_string())
}

fn to_js_val<T: serde::Serialize>(v: &T) -> Result<JsValue, JsValue> {
    serde_wasm_bindgen::to_value(v).map_err(|e| JsValue::from_str(&e.to_string()))
}

/// WebAssembly facade over `dun-blur-core` designed to run inside a dedicated Web Worker
/// (standard `postMessage`, no COOP/COEP or `SharedArrayBuffer` required).
#[wasm_bindgen]
pub struct WasmEngine {
    inner: Engine<InMemoryStorage, JsLlmEngine, SystemClock>,
}

#[wasm_bindgen]
impl WasmEngine {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        Self {
            inner: Engine::new(InMemoryStorage::new(), JsLlmEngine::default(), SystemClock),
        }
    }

    /// Attach or clear a JS WebLLM (WebGPU) async function `(request) => Promise<string>`.
    #[wasm_bindgen(js_name = setWebLlmCallback)]
    pub fn set_webllm_callback(&self, cb: Option<Function>) {
        self.inner.llm().set_callback(cb);
    }

    #[wasm_bindgen(js_name = captureRaw)]
    pub async fn capture_raw(&self, text: String) -> Result<f64, JsValue> {
        let id = self.inner.capture_raw(&text).await.map_err(to_js_err)?;
        Ok(id as f64)
    }

    #[wasm_bindgen(js_name = seedSampleDay)]
    pub async fn seed_sample_day(&self, date: String) -> Result<bool, JsValue> {
        self.inner.seed_sample_day(&date).await.map_err(to_js_err)
    }

    #[wasm_bindgen(js_name = getDeskSnapshot)]
    pub async fn get_desk_snapshot(&self, date: String) -> Result<JsValue, JsValue> {
        let snap = self.inner.get_desk_snapshot(&date).await.map_err(to_js_err)?;
        to_js_val(&snap)
    }

    #[wasm_bindgen(js_name = importIcsFeed)]
    pub async fn import_ics_feed(
        &self,
        date: String,
        account_id: String,
        bucket: String,
        ics_text: String,
    ) -> Result<JsValue, JsValue> {
        let anchors = self
            .inner
            .import_ics_feed(&date, &account_id, Bucket::from_db(&bucket), &ics_text)
            .await
            .map_err(to_js_err)?;
        to_js_val(&anchors)
    }

    #[wasm_bindgen(js_name = computeOpenGaps)]
    pub async fn compute_open_gaps(&self, date: String) -> Result<JsValue, JsValue> {
        let gaps = self
            .inner
            .compute_open_gaps_for_day(&date)
            .await
            .map_err(to_js_err)?;
        to_js_val(&gaps)
    }

    #[wasm_bindgen(js_name = detectFireAlarms)]
    pub async fn detect_fire_alarms(&self, date: String) -> Result<JsValue, JsValue> {
        let alarms = self
            .inner
            .detect_fire_alarms(&date)
            .await
            .map_err(to_js_err)?;
        to_js_val(&alarms)
    }

    #[wasm_bindgen(js_name = submitIntake)]
    pub async fn submit_intake(
        &self,
        bundle_js: JsValue,
        answers_js: JsValue,
    ) -> Result<JsValue, JsValue> {
        let bundle: IntakeBundle = serde_wasm_bindgen::from_value(bundle_js)
            .map_err(|e| JsValue::from_str(&e.to_string()))?;
        let answers: Vec<ClarificationAnswer> = if answers_js.is_undefined() || answers_js.is_null()
        {
            Vec::new()
        } else {
            serde_wasm_bindgen::from_value(answers_js)
                .map_err(|e| JsValue::from_str(&e.to_string()))?
        };
        let outcome = self
            .inner
            .submit_intake(&bundle, &answers)
            .await
            .map_err(to_js_err)?;
        to_js_val(&outcome)
    }

    #[wasm_bindgen(js_name = onOpenNode)]
    pub async fn on_open_node(&self, item_id: f64) -> Result<bool, JsValue> {
        self.inner
            .on_open_node(item_id as i64)
            .await
            .map_err(to_js_err)
    }

    #[wasm_bindgen(js_name = runDecaySweep)]
    pub async fn run_decay_sweep(&self) -> Result<JsValue, JsValue> {
        let report = self.inner.run_decay_sweep().await.map_err(to_js_err)?;
        to_js_val(&report)
    }

    #[wasm_bindgen(js_name = fuzzySearch)]
    pub async fn fuzzy_search(&self, query: String, limit: usize) -> Result<JsValue, JsValue> {
        let hits = self
            .inner
            .fuzzy_search(&query, limit)
            .await
            .map_err(to_js_err)?;
        to_js_val(&hits)
    }

    #[wasm_bindgen(js_name = resolveSymbolSpans)]
    pub async fn resolve_symbol_spans(
        &self,
        self_item_id: f64,
        text: String,
    ) -> Result<JsValue, JsValue> {
        let spans = self
            .inner
            .resolve_symbol_spans(self_item_id as i64, &text)
            .await
            .map_err(to_js_err)?;
        to_js_val(&spans)
    }

    #[wasm_bindgen(js_name = findReferences)]
    pub async fn find_references(&self, target_item_id: f64) -> Result<JsValue, JsValue> {
        let refs = self
            .inner
            .find_references(target_item_id as i64)
            .await
            .map_err(to_js_err)?;
        to_js_val(&refs)
    }

    #[wasm_bindgen(js_name = killBet)]
    pub async fn kill_bet(&self, item_id: f64, reason: String) -> Result<JsValue, JsValue> {
        let rec = self
            .inner
            .kill_bet(item_id as i64, &reason)
            .await
            .map_err(to_js_err)?;
        to_js_val(&rec)
    }
}
