//! Pure-Rust INT8 MiniLM ONNX `TextEmbedder` adapter (`adapter-embedder-onnx`, #37).
//!
//! Designed for the low-end Android performance budget:
//! - Pure Rust (`tract-onnx`) — cross-compiles cleanly to `aarch64-linux-android` with zero C++ `.so` deps.
//! - Enforces `max_seq_len <= 64` tokens and on-demand inference only (zero background compute).
//! - Supports single shared singleton session (`SharedMiniLmEmbedder`) loaded off the UI thread.
//! - Built-in WordPiece tokenizer supporting English, Singlish, Chinese, and Japanese Unicode splitting.

use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader, Read};
use std::path::Path;
use std::sync::{Arc, OnceLock};

use dun_blur_core::{CoreError, EMBEDDING_DIM, Result, TextEmbedder, l2_normalize};
use tract_onnx::prelude::*;

pub const DEFAULT_MAX_SEQ_LEN: usize = 64;
pub const HARD_MAX_SEQ_LEN: usize = 64;

#[derive(Debug, Clone)]
pub struct MiniLmConfig {
    /// Enforced `<= 64` per low-end Android latency/RAM budget.
    pub max_seq_len: usize,
    /// Expected output dimension (384 for MiniLM).
    pub embedding_dim: usize,
}

impl Default for MiniLmConfig {
    fn default() -> Self {
        Self {
            max_seq_len: DEFAULT_MAX_SEQ_LEN,
            embedding_dim: EMBEDDING_DIM,
        }
    }
}

/// Pure-Rust BERT/MiniLM WordPiece tokenizer (`vocab.txt`), supporting Latin + CJK tokenization.
#[derive(Debug, Clone)]
pub struct WordPieceTokenizer {
    vocab: HashMap<String, i64>,
    cls_id: i64,
    sep_id: i64,
    unk_id: i64,
    pad_id: i64,
    max_seq_len: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EncodedTokens {
    pub input_ids: Vec<i64>,
    pub attention_mask: Vec<i64>,
    pub token_type_ids: Vec<i64>,
}

impl WordPieceTokenizer {
    pub fn from_vocab_file(path: impl AsRef<Path>, max_seq_len: usize) -> Result<Self> {
        let file = File::open(path.as_ref()).map_err(|e| {
            CoreError::Storage(format!(
                "failed to open vocab file {}: {e}",
                path.as_ref().display()
            ))
        })?;
        Self::from_vocab_reader(BufReader::new(file), max_seq_len)
    }

    pub fn from_vocab_reader<R: BufRead>(reader: R, max_seq_len: usize) -> Result<Self> {
        let clamped_len = max_seq_len.clamp(4, HARD_MAX_SEQ_LEN);
        let mut vocab = HashMap::new();
        for (idx, line) in reader.lines().enumerate() {
            let token = line
                .map_err(|e| CoreError::InvalidInput(format!("failed to read vocab line: {e}")))?;
            let clean = token.trim_end_matches(&['\r', '\n'][..]).to_string();
            if !clean.is_empty() {
                vocab.insert(clean, idx as i64);
            }
        }
        if vocab.is_empty() {
            return Err(CoreError::InvalidInput("vocab.txt is empty".into()));
        }
        let pad_id = *vocab.get("[PAD]").unwrap_or(&0);
        let unk_id = *vocab.get("[UNK]").unwrap_or(&100);
        let cls_id = *vocab.get("[CLS]").unwrap_or(&101);
        let sep_id = *vocab.get("[SEP]").unwrap_or(&102);

        Ok(Self {
            vocab,
            cls_id,
            sep_id,
            unk_id,
            pad_id,
            max_seq_len: clamped_len,
        })
    }

    pub fn encode(&self, text: &str) -> EncodedTokens {
        let mut ids = Vec::with_capacity(self.max_seq_len);
        ids.push(self.cls_id);

        let content_limit = self.max_seq_len.saturating_sub(2);
        for word in basic_tokenize(text) {
            if ids.len() - 1 >= content_limit {
                break;
            }
            for sub_id in self.wordpiece_word(&word) {
                if ids.len() - 1 >= content_limit {
                    break;
                }
                ids.push(sub_id);
            }
        }
        ids.push(self.sep_id);

        let real_len = ids.len();
        let mut attention_mask = vec![1i64; real_len];
        let mut token_type_ids = vec![0i64; real_len];

        // Pad to fixed `max_seq_len` so static-shape ONNX graphs run with zero re-allocation
        while ids.len() < self.max_seq_len {
            ids.push(self.pad_id);
            attention_mask.push(0);
            token_type_ids.push(0);
        }

        EncodedTokens {
            input_ids: ids,
            attention_mask,
            token_type_ids,
        }
    }

    fn wordpiece_word(&self, word: &str) -> Vec<i64> {
        if let Some(&id) = self.vocab.get(word) {
            return vec![id];
        }
        let chars: Vec<char> = word.chars().collect();
        if chars.len() > 64 {
            return vec![self.unk_id];
        }
        let mut out = Vec::new();
        let mut start = 0;
        while start < chars.len() {
            let mut end = chars.len();
            let mut found = None;
            while start < end {
                let slice: String = chars[start..end].iter().collect();
                let candidate = if start > 0 {
                    format!("##{slice}")
                } else {
                    slice
                };
                if let Some(&id) = self.vocab.get(&candidate) {
                    found = Some(id);
                    break;
                }
                end -= 1;
            }
            match found {
                Some(id) => {
                    out.push(id);
                    start = end;
                }
                None => return vec![self.unk_id],
            }
        }
        out
    }
}

fn basic_tokenize(text: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut current = String::new();

    for ch in text.chars() {
        let lower = ch.to_lowercase().next().unwrap_or(ch);
        if lower.is_whitespace() {
            if !current.is_empty() {
                tokens.push(std::mem::take(&mut current));
            }
        } else if is_cjk(lower) || lower.is_ascii_punctuation() {
            if !current.is_empty() {
                tokens.push(std::mem::take(&mut current));
            }
            tokens.push(lower.to_string());
        } else {
            current.push(lower);
        }
    }
    if !current.is_empty() {
        tokens.push(current);
    }
    tokens
}

fn is_cjk(c: char) -> bool {
    matches!(
        c as u32,
        0x3040..=0x309F // Hiragana
            | 0x30A0..=0x30FF // Katakana
            | 0x4E00..=0x9FFF // CJK Unified Ideographs
            | 0x3400..=0x4DBF // CJK Extension A
    )
}

type TractRunnable = SimplePlan<TypedFact, Box<dyn TypedOp>, Graph<TypedFact, Box<dyn TypedOp>>>;

/// On-demand, thread-safe INT8 MiniLM ONNX sentence embedder backed by pure-Rust `tract-onnx`.
pub struct OnnxMiniLmEmbedder {
    model: TractRunnable,
    input_count: usize,
    tokenizer: WordPieceTokenizer,
    config: MiniLmConfig,
}

impl OnnxMiniLmEmbedder {
    pub fn from_files(
        model_onnx_path: impl AsRef<Path>,
        vocab_txt_path: impl AsRef<Path>,
        config: MiniLmConfig,
    ) -> Result<Self> {
        let mut model_file = File::open(model_onnx_path.as_ref()).map_err(|e| {
            CoreError::Storage(format!(
                "failed to open ONNX model {}: {e}",
                model_onnx_path.as_ref().display()
            ))
        })?;
        let tokenizer = WordPieceTokenizer::from_vocab_file(vocab_txt_path, config.max_seq_len)?;
        Self::from_reader(&mut model_file, tokenizer, config)
    }

    pub fn from_reader<R: Read>(
        model_reader: &mut R,
        tokenizer: WordPieceTokenizer,
        mut config: MiniLmConfig,
    ) -> Result<Self> {
        config.max_seq_len = config.max_seq_len.clamp(4, HARD_MAX_SEQ_LEN);

        let mut parsed = tract_onnx::onnx()
            .model_for_read(model_reader)
            .map_err(|e| CoreError::Llm(format!("failed to parse ONNX model: {e}")))?;

        let input_count = parsed
            .input_outlets()
            .map_err(|e| CoreError::Llm(format!("failed to inspect ONNX inputs: {e}")))?
            .len();

        if input_count == 0 || input_count > 3 {
            return Err(CoreError::InvalidInput(format!(
                "expected 1..=3 ONNX inputs (input_ids[, attention_mask[, token_type_ids]]), got {input_count}"
            )));
        }

        let seq_fact = InferenceFact::dt_shape(i64::datum_type(), tvec![1usize, config.max_seq_len]);
        for idx in 0..input_count {
            parsed
                .set_input_fact(idx, seq_fact.clone())
                .map_err(|e| CoreError::Llm(format!("failed to set ONNX input fact #{idx}: {e}")))?;
        }

        let runnable = parsed
            .into_optimized()
            .map_err(|e| CoreError::Llm(format!("failed to optimize ONNX graph: {e}")))?
            .into_runnable()
            .map_err(|e| CoreError::Llm(format!("failed to compile runnable ONNX plan: {e}")))?;

        Ok(Self {
            model: runnable,
            input_count,
            tokenizer,
            config,
        })
    }

    pub fn config(&self) -> &MiniLmConfig {
        &self.config
    }
}

impl TextEmbedder for OnnxMiniLmEmbedder {
    fn embed(&self, text: &str) -> Result<Vec<f32>> {
        let encoded = self.tokenizer.encode(text);
        let seq_len = self.config.max_seq_len;

        let ids_tensor: Tensor =
            tract_onnx::prelude::tract_ndarray::Array2::from_shape_vec(
                (1, seq_len),
                encoded.input_ids,
            )
            .map_err(|e| CoreError::InvalidInput(format!("input_ids shape error: {e}")))?
            .into();
        let mask_tensor: Tensor =
            tract_onnx::prelude::tract_ndarray::Array2::from_shape_vec(
                (1, seq_len),
                encoded.attention_mask.clone(),
            )
            .map_err(|e| CoreError::InvalidInput(format!("attention_mask shape error: {e}")))?
            .into();
        let types_tensor: Tensor =
            tract_onnx::prelude::tract_ndarray::Array2::from_shape_vec(
                (1, seq_len),
                encoded.token_type_ids,
            )
            .map_err(|e| CoreError::InvalidInput(format!("token_type_ids shape error: {e}")))?
            .into();

        let inputs: TVec<TValue> = match self.input_count {
            1 => tvec![ids_tensor.into()],
            2 => tvec![ids_tensor.into(), mask_tensor.into()],
            _ => tvec![ids_tensor.into(), mask_tensor.into(), types_tensor.into()],
        };

        let outputs = self
            .model
            .run(inputs)
            .map_err(|e| CoreError::Llm(format!("ONNX inference failed: {e}")))?;

        let first = outputs
            .first()
            .ok_or_else(|| CoreError::Llm("ONNX model returned zero outputs".into()))?;
        let tensor = first
            .to_array_view::<f32>()
            .map_err(|e| CoreError::Llm(format!("expected f32 ONNX output tensor: {e}")))?;

        let pooled = match tensor.ndim() {
            // [1, hidden_dim] — already pooled sentence embedding
            2 => {
                let dim = tensor.shape()[1];
                let mut vec = Vec::with_capacity(dim);
                for d in 0..dim {
                    vec.push(tensor[[0, d]]);
                }
                vec
            }
            // [1, seq_len, hidden_dim] — attention-masked mean pooling
            3 => {
                let out_seq = tensor.shape()[1].min(encoded.attention_mask.len());
                let dim = tensor.shape()[2];
                let mut accum = vec![0.0f32; dim];
                let mut mask_sum = 0.0f32;
                for s in 0..out_seq {
                    let m = encoded.attention_mask[s] as f32;
                    if m > 0.0 {
                        mask_sum += m;
                        for d in 0..dim {
                            accum[d] += tensor[[0, s, d]] * m;
                        }
                    }
                }
                let denom = mask_sum.max(1.0);
                for v in &mut accum {
                    *v /= denom;
                }
                accum
            }
            other => {
                return Err(CoreError::Llm(format!(
                    "unsupported ONNX output rank {other} (expected 2 or 3)"
                )));
            }
        };

        if pooled.len() != self.config.embedding_dim {
            return Err(CoreError::Llm(format!(
                "ONNX embedding dim {} != expected {}",
                pooled.len(),
                self.config.embedding_dim
            )));
        }

        l2_normalize(&pooled)
    }
}

/// Process-wide singleton holder for sharing one INT8 MiniLM session across mobile/desktop calls.
static SHARED_EMBEDDER: OnceLock<Arc<OnnxMiniLmEmbedder>> = OnceLock::new();

pub fn init_shared_embedder(
    model_onnx_path: impl AsRef<Path>,
    vocab_txt_path: impl AsRef<Path>,
    config: MiniLmConfig,
) -> Result<Arc<OnnxMiniLmEmbedder>> {
    if let Some(existing) = SHARED_EMBEDDER.get() {
        return Ok(Arc::clone(existing));
    }
    let embedder = Arc::new(OnnxMiniLmEmbedder::from_files(
        model_onnx_path,
        vocab_txt_path,
        config,
    )?);
    let _ = SHARED_EMBEDDER.set(Arc::clone(&embedder));
    Ok(SHARED_EMBEDDER
        .get()
        .map(Arc::clone)
        .unwrap_or(embedder))
}

pub fn shared_embedder() -> Option<Arc<OnnxMiniLmEmbedder>> {
    SHARED_EMBEDDER.get().map(Arc::clone)
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;
    use std::time::Instant;

    use tract_onnx::pb::{
        GraphProto, ModelProto, NodeProto, OperatorSetIdProto, TensorProto, TensorShapeProto,
        TypeProto, ValueInfoProto,
        tensor_proto::DataType,
        tensor_shape_proto::{Dimension, dimension::Value as DimValue},
        type_proto::{Tensor as TypeTensor, Value as TypeValue},
    };
    use prost::Message;

    use super::*;

    /// Builds a valid minimal ONNX embedding graph (`Gather(weight, input_ids)` -> `[1, 64, 384]`)
    /// matching MiniLM's exact input/output tensor interface for real `tract-onnx` verification.
    fn build_synthetic_minilm_onnx(vocab_size: usize, dim: usize, seq_len: usize) -> Vec<u8> {
        let mut weights = Vec::with_capacity(vocab_size * dim);
        for v in 0..vocab_size {
            for d in 0..dim {
                let val = (((v * 31 + d * 17) % 97) as f32 - 48.0) / 48.0;
                weights.push(val);
            }
        }

        let weight_tensor = TensorProto {
            name: "embeddings".into(),
            dims: vec![vocab_size as i64, dim as i64],
            data_type: DataType::Float as i32,
            float_data: weights,
            ..Default::default()
        };

        let make_i64_input = |name: &str| ValueInfoProto {
            name: name.into(),
            r#type: Some(TypeProto {
                value: Some(TypeValue::TensorType(TypeTensor {
                    elem_type: DataType::Int64 as i32,
                    shape: Some(TensorShapeProto {
                        dim: vec![
                            Dimension {
                                value: Some(DimValue::DimValue(1)),
                                ..Default::default()
                            },
                            Dimension {
                                value: Some(DimValue::DimValue(seq_len as i64)),
                                ..Default::default()
                            },
                        ],
                    }),
                })),
                ..Default::default()
            }),
            ..Default::default()
        };

        let output_info = ValueInfoProto {
            name: "last_hidden_state".into(),
            r#type: Some(TypeProto {
                value: Some(TypeValue::TensorType(TypeTensor {
                    elem_type: DataType::Float as i32,
                    shape: Some(TensorShapeProto {
                        dim: vec![
                            Dimension {
                                value: Some(DimValue::DimValue(1)),
                                ..Default::default()
                            },
                            Dimension {
                                value: Some(DimValue::DimValue(seq_len as i64)),
                                ..Default::default()
                            },
                            Dimension {
                                value: Some(DimValue::DimValue(dim as i64)),
                                ..Default::default()
                            },
                        ],
                    }),
                })),
                ..Default::default()
            }),
            ..Default::default()
        };

        let gather_node = NodeProto {
            op_type: "Gather".into(),
            input: vec!["embeddings".into(), "input_ids".into()],
            output: vec!["last_hidden_state".into()],
            ..Default::default()
        };

        let graph = GraphProto {
            name: "synthetic_minilm".into(),
            node: vec![gather_node],
            initializer: vec![weight_tensor],
            input: vec![make_i64_input("input_ids")],
            output: vec![output_info],
            ..Default::default()
        };

        let model = ModelProto {
            ir_version: 7,
            opset_import: vec![OperatorSetIdProto {
                version: 13,
                ..Default::default()
            }],
            graph: Some(graph),
            ..Default::default()
        };

        let mut bytes = Vec::new();
        model.encode(&mut bytes).unwrap();
        bytes
    }

    #[test]
    fn onnx_embedder_produces_unit_norm_384d_under_50ms_and_handles_multilingual_tokens() {
        let vocab_text = "[PAD]\n[UNK]\n[CLS]\n[SEP]\nbook\ntokyo\nflight\n##s\nlah\n東\n京\n旅\n行\n";
        let tokenizer =
            WordPieceTokenizer::from_vocab_reader(Cursor::new(vocab_text), DEFAULT_MAX_SEQ_LEN)
                .unwrap();

        let encoded = tokenizer.encode("Book Tokyo flights lah 東京旅行");
        assert_eq!(encoded.input_ids.len(), DEFAULT_MAX_SEQ_LEN);
        assert_eq!(encoded.attention_mask.len(), DEFAULT_MAX_SEQ_LEN);
        assert_eq!(encoded.input_ids[0], 2); // [CLS]
        assert!(encoded.input_ids.contains(&7)); // "##s" subword for "flights"
        assert!(encoded.input_ids.contains(&9)); // "東" CJK split

        let onnx_bytes = build_synthetic_minilm_onnx(16, EMBEDDING_DIM, DEFAULT_MAX_SEQ_LEN);
        let embedder = OnnxMiniLmEmbedder::from_reader(
            &mut Cursor::new(onnx_bytes),
            tokenizer,
            MiniLmConfig::default(),
        )
        .unwrap();

        // Warmup + timed inference under low-end Android <50ms budget
        let v1 = embedder.embed("Book Tokyo flights lah 東京旅行").unwrap();
        let t0 = Instant::now();
        let v2 = embedder.embed("Book Tokyo flights lah 東京旅行").unwrap();
        let elapsed_ms = t0.elapsed().as_millis();

        assert_eq!(v1.len(), EMBEDDING_DIM);
        assert_eq!(v1, v2, "embeddings must be deterministic");
        let norm: f32 = v1.iter().map(|x| x * x).sum::<f32>().sqrt();
        assert!((norm - 1.0).abs() < 1e-4, "expected unit L2 norm, got {norm}");
        let budget_ms = if cfg!(debug_assertions) { 250 } else { 50 };
        assert!(
            elapsed_ms < budget_ms,
            "inference took {elapsed_ms}ms, exceeding {budget_ms}ms budget"
        );
    }
}
