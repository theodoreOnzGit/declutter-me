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
| `aho-corasick` | 1.1.5 | Unlicense OR MIT | https://github.com/BurntSushi/aho-corasick |
| `async-trait` | 0.1.92 | MIT OR Apache-2.0 | https://github.com/dtolnay/async-trait |
| `jiff` | 0.2.46 | Unlicense OR MIT | https://github.com/BurntSushi/jiff |
| `js-sys` | 0.3.107 | MIT OR Apache-2.0 | https://github.com/wasm-bindgen/wasm-bindgen/tree/master/crates/js-sys |
| `nucleo-matcher` | 0.3.1 | MPL-2.0 | https://github.com/helix-editor/nucleo |
| `prost` | 0.11.9 | Apache-2.0 | https://github.com/tokio-rs/prost |
| `prost` | 0.14.6 | Apache-2.0 | https://github.com/tokio-rs/prost |
| `serde` | 1.0.230 | MIT OR Apache-2.0 | https://github.com/serde-rs/serde |
| `serde_json` | 1.0.157 | MIT OR Apache-2.0 | https://github.com/serde-rs/json |
| `serde-wasm-bindgen` | 0.6.5 | MIT | https://github.com/RReverser/serde-wasm-bindgen |
| `thiserror` | 2.0.21 | MIT OR Apache-2.0 | https://github.com/dtolnay/thiserror |
| `tokio` | 1.54.1 | MIT | https://github.com/tokio-rs/tokio |
| `toml` | 0.8.23 | MIT OR Apache-2.0 | https://github.com/toml-rs/toml |
| `toml` | 1.2.3+spec-1.1.0 | MIT OR Apache-2.0 | https://github.com/toml-rs/toml |
| `tract-onnx` | 0.21.12 | MIT OR Apache-2.0 | https://github.com/snipsco/tract |
| `turso` | 0.8.4 | MIT | https://github.com/tursodatabase/turso |
| `uniffi` | 0.33.0 | MPL-2.0 | https://github.com/mozilla/uniffi-rs |
| `wasm-bindgen` | 0.2.130 | MIT OR Apache-2.0 | https://github.com/wasm-bindgen/wasm-bindgen |
| `wasm-bindgen-futures` | 0.4.80 | MIT OR Apache-2.0 | https://github.com/wasm-bindgen/wasm-bindgen/tree/master/crates/futures |

## Full Transitive Rust Crate Inventory

Auto-generated from `Cargo.lock` via `cargo metadata`:

| Crate | Version | SPDX License | Repository |
|---|---|---|---|
| `adler2` | 2.0.1 | 0BSD OR MIT OR Apache-2.0 | https://github.com/oyvindln/adler2 |
| `aead` | 0.5.2 | MIT OR Apache-2.0 | https://github.com/RustCrypto/traits |
| `aegis` | 0.9.22 | MIT | https://github.com/jedisct1/rust-aegis |
| `aes` | 0.8.4 | MIT OR Apache-2.0 | https://github.com/RustCrypto/block-ciphers |
| `aes-gcm` | 0.10.3 | Apache-2.0 OR MIT | https://github.com/RustCrypto/AEADs |
| `ahash` | 0.8.17 | MIT OR Apache-2.0 | https://github.com/tkaitchuck/ahash |
| `aho-corasick` | 1.1.5 | Unlicense OR MIT | https://github.com/BurntSushi/aho-corasick |
| `allocator-api2` | 0.4.0 | MIT OR Apache-2.0 | https://github.com/zakarumych/allocator-api2 |
| `android_system_properties` | 0.1.7 | MIT OR Apache-2.0 | https://github.com/nical/android_system_properties |
| `anstyle` | 1.0.15 | MIT OR Apache-2.0 | https://github.com/rust-cli/anstyle.git |
| `antithesis_sdk` | 0.3.0 | MIT | https://github.com/antithesishq/antithesis-sdk-rust |
| `anyhow` | 1.0.105 | MIT OR Apache-2.0 | https://github.com/dtolnay/anyhow |
| `anymap2` | 0.13.0 | MIT/Apache-2.0 | https://github.com/azriel91/anymap2 |
| `anymap3` | 1.1.0 | BlueOak-1.0.0 OR MIT OR Apache-2.0 | https://github.com/reivilibre/anymap3 |
| `ar_archive_writer` | 0.5.5 | Apache-2.0 WITH LLVM-exception | https://github.com/rust-lang/ar_archive_writer |
| `arc-swap` | 1.9.5 | MIT OR Apache-2.0 | https://github.com/vorner/arc-swap |
| `aristo` | 0.4.1 | MIT | https://github.com/aretta-ai/aristo |
| `aristo-macros` | 0.4.1 | MIT | https://github.com/aretta-ai/aristo |
| `askama` | 0.16.1 | MIT OR Apache-2.0 | https://github.com/askama-rs/askama |
| `askama_derive` | 0.16.1 | MIT OR Apache-2.0 | https://github.com/askama-rs/askama |
| `askama_macros` | 0.16.1 | MIT OR Apache-2.0 | https://github.com/askama-rs/askama |
| `askama_parser` | 0.16.1 | MIT OR Apache-2.0 | https://github.com/askama-rs/askama |
| `assoc` | 0.1.3 | MIT | https://github.com/mingyli/assoc |
| `async-trait` | 0.1.92 | MIT OR Apache-2.0 | https://github.com/dtolnay/async-trait |
| `autocfg` | 1.5.1 | Apache-2.0 OR MIT | https://github.com/cuviper/autocfg |
| `base64` | 0.22.1 | MIT OR Apache-2.0 | https://github.com/marshallpierce/rust-base64 |
| `basic-toml` | 0.1.10 | MIT OR Apache-2.0 | https://github.com/dtolnay/basic-toml |
| `bigdecimal` | 0.4.11 | MIT/Apache-2.0 | https://github.com/akubera/bigdecimal-rs |
| `bindgen` | 0.69.5 | BSD-3-Clause | https://github.com/rust-lang/rust-bindgen |
| `bitflags` | 2.13.2 | MIT OR Apache-2.0 | https://github.com/bitflags/bitflags |
| `bit-set` | 0.5.3 | MIT/Apache-2.0 | https://github.com/contain-rs/bit-set |
| `bit-vec` | 0.6.3 | MIT/Apache-2.0 | https://github.com/contain-rs/bit-vec |
| `bitvec` | 1.1.1 | MIT | https://github.com/bitvecto-rs/bitvec |
| `branches` | 0.4.6 | MIT | https://github.com/fereidani/branches |
| `bumpalo` | 3.20.4 | MIT OR Apache-2.0 | https://github.com/fitzgen/bumpalo |
| `bytemuck` | 1.25.2 | Zlib OR Apache-2.0 OR MIT | https://github.com/Lokathor/bytemuck |
| `bytemuck_derive` | 1.12.1 | Zlib OR Apache-2.0 OR MIT | https://github.com/Lokathor/bytemuck |
| `byteorder` | 1.5.1 | Unlicense OR MIT | https://github.com/BurntSushi/byteorder |
| `bytes` | 1.12.2 | MIT | https://github.com/tokio-rs/bytes |
| `camino` | 1.2.6 | MIT OR Apache-2.0 | https://github.com/camino-rs/camino |
| `cargo_metadata` | 0.23.1 | MIT | https://github.com/oli-obk/cargo_metadata |
| `cargo-platform` | 0.3.3 | MIT OR Apache-2.0 | https://github.com/rust-lang/cargo |
| `cc` | 1.13.0 | MIT OR Apache-2.0 | https://github.com/rust-lang/cc-rs |
| `cexpr` | 0.6.0 | Apache-2.0/MIT | https://github.com/jethrogb/rust-cexpr |
| `cfg_aliases` | 0.2.2 | MIT | https://github.com/katharostech/cfg_aliases |
| `cfg_block` | 0.1.1 | See repository | https://github.com/pluots/cfg_block |
| `cfg-if` | 1.0.5 | MIT OR Apache-2.0 | https://github.com/rust-lang/cfg-if |
| `chacha20` | 0.10.2 | MIT OR Apache-2.0 | https://github.com/RustCrypto/stream-ciphers |
| `chrono` | 0.4.45 | MIT OR Apache-2.0 | https://github.com/chronotope/chrono |
| `cipher` | 0.4.4 | MIT OR Apache-2.0 | https://github.com/RustCrypto/traits |
| `clang-sys` | 1.9.1 | Apache-2.0 | https://github.com/KyleMayes/clang-sys |
| `clap` | 4.6.10 | MIT OR Apache-2.0 | https://github.com/clap-rs/clap |
| `clap_builder` | 4.6.10 | MIT OR Apache-2.0 | https://github.com/clap-rs/clap |
| `clap_derive` | 4.6.9 | MIT OR Apache-2.0 | https://github.com/clap-rs/clap |
| `clap_lex` | 1.1.2 | MIT OR Apache-2.0 | https://github.com/clap-rs/clap |
| `codespan-reporting` | 0.13.1 | Apache-2.0 | https://github.com/brendanzab/codespan |
| `concurrent-queue` | 2.5.0 | Apache-2.0 OR MIT | https://github.com/smol-rs/concurrent-queue |
| `core-foundation-sys` | 0.8.7 | MIT OR Apache-2.0 | https://github.com/servo/core-foundation-rs |
| `cpufeatures` | 0.2.17 | MIT OR Apache-2.0 | https://github.com/RustCrypto/utils |
| `cpufeatures` | 0.3.1 | MIT OR Apache-2.0 | https://github.com/RustCrypto/utils |
| `crc32c` | 0.6.9 | MIT OR Apache-2.0 | https://github.com/zowens/crc32c |
| `crc32fast` | 1.5.6 | MIT OR Apache-2.0 | https://github.com/srijs/rust-crc32fast |
| `crossbeam-channel` | 0.5.17 | MIT OR Apache-2.0 | https://github.com/crossbeam-rs/crossbeam |
| `crossbeam-epoch` | 0.9.21 | MIT OR Apache-2.0 | https://github.com/crossbeam-rs/crossbeam |
| `crossbeam-utils` | 0.8.23 | MIT OR Apache-2.0 | https://github.com/crossbeam-rs/crossbeam |
| `crunchy` | 0.2.4 | MIT | https://github.com/eira-fransham/crunchy |
| `crypto-common` | 0.1.7 | MIT OR Apache-2.0 | https://github.com/RustCrypto/traits |
| `ctr` | 0.9.2 | MIT OR Apache-2.0 | https://github.com/RustCrypto/block-modes |
| `deranged` | 0.5.9 | MIT OR Apache-2.0 | https://github.com/jhpratt/deranged |
| `derive-new` | 0.5.9 | MIT | https://github.com/nrc/derive-new |
| `displaydoc` | 0.2.7 | MIT OR Apache-2.0 | https://github.com/yaahc/displaydoc |
| `doc-comment` | 0.3.4 | MIT | https://github.com/GuillaumeGomez/doc-comment |
| `downcast-rs` | 1.2.1 | MIT/Apache-2.0 | https://github.com/marcianx/downcast-rs |
| `dyn-clone` | 1.0.20 | MIT OR Apache-2.0 | https://github.com/dtolnay/dyn-clone |
| `dyn-hash` | 0.2.2 | MIT OR Apache-2.0 | https://github.com/dtolnay/dyn-hash |
| `either` | 1.19.0 | MIT OR Apache-2.0 | https://github.com/rayon-rs/either |
| `env_filter` | 2.1.0 | MIT OR Apache-2.0 | https://github.com/rust-cli/env_logger |
| `env_logger` | 0.11.13 | MIT OR Apache-2.0 | https://github.com/rust-cli/env_logger |
| `equivalent` | 1.0.3 | Apache-2.0 OR MIT | https://github.com/indexmap-rs/equivalent |
| `errno` | 0.3.15 | MIT OR Apache-2.0 | https://github.com/lambda-fairy/rust-errno |
| `fallible-iterator` | 0.3.0 | MIT/Apache-2.0 | https://github.com/sfackler/rust-fallible-iterator |
| `fastbloom` | 0.14.1 | MIT OR Apache-2.0 | https://github.com/tomtomwombat/fastbloom/ |
| `fastrand` | 2.5.0 | Apache-2.0 OR MIT | https://github.com/smol-rs/fastrand |
| `filetime` | 0.2.30 | MIT/Apache-2.0 | https://github.com/alexcrichton/filetime |
| `find-msvc-tools` | 0.1.17 | MIT OR Apache-2.0 | https://github.com/rust-lang/cc-rs |
| `flate2` | 1.1.11 | MIT OR Apache-2.0 | https://github.com/rust-lang/flate2-rs |
| `fs-err` | 3.3.2 | MIT OR Apache-2.0 | https://github.com/andrewhickman/fs-err |
| `funty` | 2.0.0 | MIT | https://github.com/myrrlyn/funty |
| `futures-core` | 0.3.34 | MIT OR Apache-2.0 | https://github.com/rust-lang/futures-rs |
| `futures-task` | 0.3.34 | MIT OR Apache-2.0 | https://github.com/rust-lang/futures-rs |
| `futures-util` | 0.3.34 | MIT OR Apache-2.0 | https://github.com/rust-lang/futures-rs |
| `genawaiter` | 0.99.1 | MIT | https://github.com/whatisaphone/genawaiter |
| `genawaiter-macro` | 0.99.1 | MIT/Apache-2.0 | https://github.com/whatisaphone/genawaiter |
| `generator` | 0.8.13 | MIT/Apache-2.0 | https://github.com/Xudong-Huang/generator-rs.git |
| `generic-array` | 0.14.7 | MIT | https://github.com/fizyk20/generic-array.git |
| `getrandom` | 0.2.17 | MIT OR Apache-2.0 | https://github.com/rust-random/getrandom |
| `getrandom` | 0.3.4 | MIT OR Apache-2.0 | https://github.com/rust-random/getrandom |
| `getrandom` | 0.4.4 | MIT OR Apache-2.0 | https://github.com/rust-random/getrandom |
| `ghash` | 0.5.1 | Apache-2.0 OR MIT | https://github.com/RustCrypto/universal-hashes |
| `glob` | 0.3.4 | MIT OR Apache-2.0 | https://github.com/rust-lang/glob |
| `goblin` | 0.8.2 | MIT | https://github.com/m4b/goblin |
| `half` | 2.4.1 | MIT OR Apache-2.0 | https://github.com/starkat99/half-rs |
| `hashbrown` | 0.14.5 | MIT OR Apache-2.0 | https://github.com/rust-lang/hashbrown |
| `hashbrown` | 0.17.2 | MIT OR Apache-2.0 | https://github.com/rust-lang/hashbrown |
| `heck` | 0.5.0 | MIT OR Apache-2.0 | https://github.com/withoutboats/heck |
| `hermit-abi` | 0.5.3 | MIT OR Apache-2.0 | https://github.com/hermit-os/hermit-rs |
| `hex` | 0.4.3 | MIT OR Apache-2.0 | https://github.com/KokaKiwi/rust-hex |
| `home` | 0.5.12 | MIT OR Apache-2.0 | https://github.com/rust-lang/cargo |
| `http` | 1.6.0 | MIT OR Apache-2.0 | https://github.com/hyperium/http |
| `iana-time-zone` | 0.1.65 | MIT OR Apache-2.0 | https://github.com/strawlab/iana-time-zone |
| `iana-time-zone-haiku` | 0.1.2 | MIT OR Apache-2.0 | https://github.com/strawlab/iana-time-zone |
| `icu_collator` | 2.4.1 | Unicode-3.0 | https://github.com/unicode-org/icu4x |
| `icu_collator_data` | 2.4.0 | Unicode-3.0 | https://github.com/unicode-org/icu4x |
| `icu_collections` | 2.4.0 | Unicode-3.0 | https://github.com/unicode-org/icu4x |
| `icu_locale` | 2.4.0 | Unicode-3.0 | https://github.com/unicode-org/icu4x |
| `icu_locale_core` | 2.4.0 | Unicode-3.0 | https://github.com/unicode-org/icu4x |
| `icu_locale_data` | 2.4.0 | Unicode-3.0 | https://github.com/unicode-org/icu4x |
| `icu_locale_fallback` | 2.4.0 | Unicode-3.0 | https://github.com/unicode-org/icu4x |
| `icu_locale_fallback_data` | 2.4.0 | Unicode-3.0 | https://github.com/unicode-org/icu4x |
| `icu_normalizer` | 2.4.0 | Unicode-3.0 | https://github.com/unicode-org/icu4x |
| `icu_normalizer_data` | 2.4.0 | Unicode-3.0 | https://github.com/unicode-org/icu4x |
| `icu_properties` | 2.4.0 | Unicode-3.0 | https://github.com/unicode-org/icu4x |
| `icu_properties_data` | 2.4.0 | Unicode-3.0 | https://github.com/unicode-org/icu4x |
| `icu_provider` | 2.4.0 | Unicode-3.0 | https://github.com/unicode-org/icu4x |
| `indexmap` | 2.14.2 | Apache-2.0 OR MIT | https://github.com/indexmap-rs/indexmap |
| `inout` | 0.1.4 | MIT OR Apache-2.0 | https://github.com/RustCrypto/utils |
| `intrusive-collections` | 0.9.7 | Apache-2.0/MIT | https://github.com/Amanieu/intrusive-rs |
| `io-uring` | 0.7.17 | MIT OR Apache-2.0 | https://github.com/tokio-rs/io-uring |
| `itertools` | 0.10.5 | MIT/Apache-2.0 | https://github.com/rust-itertools/itertools |
| `itertools` | 0.12.1 | MIT OR Apache-2.0 | https://github.com/rust-itertools/itertools |
| `itertools` | 0.13.0 | MIT OR Apache-2.0 | https://github.com/rust-itertools/itertools |
| `itertools` | 0.15.0 | MIT OR Apache-2.0 | https://github.com/rust-itertools/itertools |
| `itoa` | 1.0.19 | MIT OR Apache-2.0 | https://github.com/dtolnay/itoa |
| `jiff` | 0.2.46 | Unlicense OR MIT | https://github.com/BurntSushi/jiff |
| `jiff-core` | 0.1.8 | Unlicense OR MIT | https://github.com/BurntSushi/jiff |
| `jiff-static` | 0.2.46 | Unlicense OR MIT | https://github.com/BurntSushi/jiff |
| `js-sys` | 0.3.107 | MIT OR Apache-2.0 | https://github.com/wasm-bindgen/wasm-bindgen/tree/master/crates/js-sys |
| `kstring` | 2.0.5 | MIT OR Apache-2.0 | https://github.com/cobalt-org/kstring |
| `lazycell` | 1.3.0 | MIT/Apache-2.0 | https://github.com/indiv0/lazycell |
| `lazy_static` | 1.5.1 | MIT OR Apache-2.0 | https://github.com/rust-lang-nursery/lazy-static.rs |
| `libc` | 0.2.191 | MIT OR Apache-2.0 | https://github.com/rust-lang/libc |
| `libloading` | 0.8.9 | ISC | https://github.com/nagisa/rust_libloading/ |
| `libm` | 0.2.16 | MIT | https://github.com/rust-lang/compiler-builtins |
| `linkme` | 0.3.38 | MIT OR Apache-2.0 | https://github.com/dtolnay/linkme |
| `linkme-impl` | 0.3.38 | MIT OR Apache-2.0 | https://github.com/dtolnay/linkme |
| `linux-raw-sys` | 0.12.1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | https://github.com/sunfishcode/linux-raw-sys |
| `linux-raw-sys` | 0.4.15 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | https://github.com/sunfishcode/linux-raw-sys |
| `liquid` | 0.26.8 | MIT OR Apache-2.0 | https://github.com/cobalt-org/liquid-rust |
| `liquid-core` | 0.26.8 | MIT OR Apache-2.0 | https://github.com/cobalt-org/liquid-rust/tree/master/crate/core |
| `liquid-derive` | 0.26.8 | MIT OR Apache-2.0 | https://github.com/cobalt-org/liquid-rust |
| `liquid-lib` | 0.26.8 | MIT OR Apache-2.0 | https://github.com/cobalt-org/liquid-rust/tree/master/liquid-lib |
| `litemap` | 0.8.3 | Unicode-3.0 | https://github.com/unicode-org/icu4x |
| `lock_api` | 0.4.14 | MIT OR Apache-2.0 | https://github.com/Amanieu/parking_lot |
| `log` | 0.4.35 | MIT OR Apache-2.0 | https://github.com/rust-lang/log |
| `loom` | 0.7.3 | MIT | https://github.com/tokio-rs/loom |
| `maplit` | 1.0.2 | MIT/Apache-2.0 | https://github.com/bluss/maplit |
| `matchers` | 0.2.0 | MIT | https://github.com/hawkw/matchers |
| `matrixmultiply` | 0.3.11 | MIT/Apache-2.0 | https://github.com/bluss/matrixmultiply/ |
| `memchr` | 2.8.4 | Unlicense OR MIT | https://github.com/BurntSushi/memchr |
| `memmap2` | 0.9.12 | MIT OR Apache-2.0 | https://github.com/RazrFalcon/memmap2-rs |
| `memoffset` | 0.9.1 | MIT | https://github.com/Gilnaa/memoffset |
| `miette` | 7.6.0 | Apache-2.0 | https://github.com/zkat/miette |
| `miette-derive` | 7.6.0 | Apache-2.0 | https://github.com/zkat/miette |
| `minimal-lexical` | 0.2.1 | MIT/Apache-2.0 | https://github.com/Alexhuszagh/minimal-lexical |
| `miniz_oxide` | 0.9.1 | MIT OR Zlib OR Apache-2.0 | https://github.com/Frommi/miniz_oxide/tree/master/miniz_oxide |
| `ndarray` | 0.16.1 | MIT OR Apache-2.0 | https://github.com/rust-ndarray/ndarray |
| `nom` | 7.1.3 | MIT | https://github.com/Geal/nom |
| `nu-ansi-term` | 0.50.3 | MIT | https://github.com/nushell/nu-ansi-term |
| `nucleo-matcher` | 0.3.1 | MPL-2.0 | https://github.com/helix-editor/nucleo |
| `num-bigint` | 0.4.8 | MIT OR Apache-2.0 | https://github.com/rust-num/num-bigint |
| `num-complex` | 0.4.6 | MIT OR Apache-2.0 | https://github.com/rust-num/num-complex |
| `num-conv` | 0.2.2 | MIT OR Apache-2.0 | https://github.com/jhpratt/num-conv |
| `num-integer` | 0.1.47 | MIT OR Apache-2.0 | https://github.com/rust-num/num-integer |
| `num-traits` | 0.2.19 | MIT OR Apache-2.0 | https://github.com/rust-num/num-traits |
| `object` | 0.39.1 | Apache-2.0 OR MIT | https://github.com/gimli-rs/object |
| `once_cell` | 1.21.4 | MIT OR Apache-2.0 | https://github.com/matklad/once_cell |
| `opaque-debug` | 0.3.1 | MIT OR Apache-2.0 | https://github.com/RustCrypto/utils |
| `owo-colors` | 3.5.0 | MIT | https://github.com/jam1garner/owo-colors |
| `pack1` | 1.1.0 | Zlib OR Apache-2.0 OR MIT | https://github.com/Lokathor/pack1 |
| `parking_lot` | 0.12.5 | MIT OR Apache-2.0 | https://github.com/Amanieu/parking_lot |
| `parking_lot_core` | 0.9.12 | MIT OR Apache-2.0 | https://github.com/Amanieu/parking_lot |
| `paste` | 1.0.15 | MIT OR Apache-2.0 | https://github.com/dtolnay/paste |
| `pastey` | 0.2.3 | MIT OR Apache-2.0 | https://github.com/as1100k/pastey |
| `percent-encoding` | 2.3.2 | MIT OR Apache-2.0 | https://github.com/servo/rust-url/ |
| `pest` | 2.9.7 | MIT OR Apache-2.0 | https://github.com/pest-parser/pest |
| `pest_derive` | 2.9.7 | MIT OR Apache-2.0 | https://github.com/pest-parser/pest |
| `pest_generator` | 2.9.7 | MIT OR Apache-2.0 | https://github.com/pest-parser/pest |
| `pest_meta` | 2.9.7 | MIT OR Apache-2.0 | https://github.com/pest-parser/pest |
| `pest_stack_guard` | 1.0.1 | MIT OR Apache-2.0 | https://github.com/pest-parser/pest_stack_guard |
| `pin-project-lite` | 0.2.19 | Apache-2.0 OR MIT | https://github.com/taiki-e/pin-project-lite |
| `plain` | 0.2.3 | MIT/Apache-2.0 | https://github.com/randomites/plain |
| `polling` | 3.12.0 | Apache-2.0 OR MIT | https://github.com/smol-rs/polling |
| `polyval` | 0.6.2 | Apache-2.0 OR MIT | https://github.com/RustCrypto/universal-hashes |
| `portable-atomic` | 1.15.0 | Apache-2.0 OR MIT | https://github.com/taiki-e/portable-atomic |
| `portable-atomic-util` | 0.2.8 | Apache-2.0 OR MIT | https://github.com/taiki-e/portable-atomic-util |
| `potential_utf` | 0.1.6 | Unicode-3.0 | https://github.com/unicode-org/icu4x |
| `powerfmt` | 0.2.1 | MIT OR Apache-2.0 | https://github.com/jhpratt/powerfmt |
| `ppv-lite86` | 0.2.21 | MIT OR Apache-2.0 | https://github.com/cryptocorrosion/cryptocorrosion |
| `prettyplease` | 0.2.37 | MIT OR Apache-2.0 | https://github.com/dtolnay/prettyplease |
| `primal-check` | 0.3.4 | MIT OR Apache-2.0 | https://github.com/huonw/primal |
| `proc-macro2` | 1.0.107 | MIT OR Apache-2.0 | https://github.com/dtolnay/proc-macro2 |
| `prost` | 0.11.9 | Apache-2.0 | https://github.com/tokio-rs/prost |
| `prost` | 0.14.6 | Apache-2.0 | https://github.com/tokio-rs/prost |
| `prost-derive` | 0.11.9 | Apache-2.0 | https://github.com/tokio-rs/prost |
| `prost-derive` | 0.14.6 | Apache-2.0 | https://github.com/tokio-rs/prost |
| `psm` | 0.1.32 | MIT OR Apache-2.0 | https://github.com/rust-lang/stacker/ |
| `quote` | 1.0.47 | MIT OR Apache-2.0 | https://github.com/dtolnay/quote |
| `radium` | 0.7.0 | MIT | https://github.com/bitvecto-rs/radium |
| `rand` | 0.10.4 | MIT OR Apache-2.0 | https://github.com/rust-random/rand |
| `rand` | 0.8.8 | MIT OR Apache-2.0 | https://github.com/rust-random/rand |
| `rand` | 0.9.5 | MIT OR Apache-2.0 | https://github.com/rust-random/rand |
| `rand_chacha` | 0.3.1 | MIT OR Apache-2.0 | https://github.com/rust-random/rand |
| `rand_chacha` | 0.9.0 | MIT OR Apache-2.0 | https://github.com/rust-random/rand |
| `rand_core` | 0.10.1 | MIT OR Apache-2.0 | https://github.com/rust-random/rand_core |
| `rand_core` | 0.6.4 | MIT OR Apache-2.0 | https://github.com/rust-random/rand |
| `rand_core` | 0.9.5 | MIT OR Apache-2.0 | https://github.com/rust-random/rand |
| `rand_distr` | 0.4.3 | MIT OR Apache-2.0 | https://github.com/rust-random/rand |
| `rand_pcg` | 0.3.1 | MIT OR Apache-2.0 | https://github.com/rust-random/rand |
| `rapidhash` | 4.5.1 | MIT OR Apache-2.0 | https://github.com/hoxxep/rapidhash |
| `rawpointer` | 0.2.1 | MIT/Apache-2.0 | https://github.com/bluss/rawpointer/ |
| `redox_syscall` | 0.5.18 | MIT | https://gitlab.redox-os.org/redox-os/syscall |
| `r-efi` | 5.3.0 | MIT OR Apache-2.0 OR LGPL-2.1-or-later | https://github.com/r-efi/r-efi |
| `r-efi` | 7.2.0 | MIT OR Apache-2.0 OR LGPL-2.1-or-later | https://github.com/r-efi/r-efi |
| `regex` | 1.13.2 | MIT OR Apache-2.0 | https://github.com/rust-lang/regex |
| `regex-automata` | 0.4.19 | MIT OR Apache-2.0 | https://github.com/rust-lang/regex |
| `regex-syntax` | 0.8.12 | MIT OR Apache-2.0 | https://github.com/rust-lang/regex |
| `roaring` | 0.11.5 | MIT OR Apache-2.0 | https://github.com/RoaringBitmap/roaring-rs |
| `rustc-hash` | 1.1.0 | Apache-2.0/MIT | https://github.com/rust-lang-nursery/rustc-hash |
| `rustc-hash` | 2.1.4 | Apache-2.0 OR MIT | https://github.com/rust-lang/rustc-hash |
| `rustc_version` | 0.4.1 | MIT OR Apache-2.0 | https://github.com/djc/rustc-version-rs |
| `rustc_version_runtime` | 0.3.0 | MIT | https://github.com/seppo0010/rustc-version-runtime-rs |
| `rustfft` | 6.4.1 | MIT OR Apache-2.0 | https://github.com/ejmahler/RustFFT |
| `rustix` | 0.38.44 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | https://github.com/bytecodealliance/rustix |
| `rustix` | 1.1.6 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | https://github.com/bytecodealliance/rustix |
| `rustversion` | 1.0.23 | MIT OR Apache-2.0 | https://github.com/dtolnay/rustversion |
| `ryu` | 1.0.23 | Apache-2.0 OR BSL-1.0 | https://github.com/dtolnay/ryu |
| `same-file` | 1.0.6 | Unlicense/MIT | https://github.com/BurntSushi/same-file |
| `scan_fmt` | 0.2.6 | MIT | https://github.com/wlentz/scan_fmt |
| `scoped-tls` | 1.0.1 | MIT/Apache-2.0 | https://github.com/alexcrichton/scoped-tls |
| `scopeguard` | 1.2.0 | MIT OR Apache-2.0 | https://github.com/bluss/scopeguard |
| `scroll` | 0.12.0 | MIT | https://github.com/m4b/scroll |
| `scroll_derive` | 0.12.1 | MIT | https://github.com/m4b/scroll |
| `semver` | 1.0.28 | MIT OR Apache-2.0 | https://github.com/dtolnay/semver |
| `serde` | 1.0.230 | MIT OR Apache-2.0 | https://github.com/serde-rs/serde |
| `serde_core` | 1.0.230 | MIT OR Apache-2.0 | https://github.com/serde-rs/serde |
| `serde_derive` | 1.0.230 | MIT OR Apache-2.0 | https://github.com/serde-rs/serde |
| `serde_json` | 1.0.157 | MIT OR Apache-2.0 | https://github.com/serde-rs/json |
| `serde_spanned` | 0.6.9 | MIT OR Apache-2.0 | https://github.com/toml-rs/toml |
| `serde_spanned` | 1.1.3 | MIT OR Apache-2.0 | https://github.com/toml-rs/toml |
| `serde-wasm-bindgen` | 0.6.5 | MIT | https://github.com/RReverser/serde-wasm-bindgen |
| `sha1_smol` | 1.0.1 | BSD-3-Clause | https://github.com/mitsuhiko/sha1-smol |
| `sharded-slab` | 0.1.7 | MIT | https://github.com/hawkw/sharded-slab |
| `shlex` | 1.3.0 | MIT OR Apache-2.0 | https://github.com/comex/rust-shlex |
| `shlex` | 2.0.1 | MIT OR Apache-2.0 | https://github.com/comex/rust-shlex |
| `shuttle` | 0.8.1 | Apache-2.0 | https://github.com/awslabs/shuttle |
| `simd-adler32` | 0.3.10 | MIT | https://github.com/mcountryman/simd-adler32 |
| `simdutf8` | 0.1.5 | MIT OR Apache-2.0 | https://github.com/rusticstuff/simdutf8 |
| `simsimd` | 6.5.16 | Apache-2.0 | https://github.com/ashvardanian/SimSIMD |
| `siphasher` | 1.0.4 | MIT OR Apache-2.0 | https://github.com/jedisct1/rust-siphash |
| `slab` | 0.4.12 | MIT | https://github.com/tokio-rs/slab |
| `smallvec` | 1.16.6 | MIT OR Apache-2.0 | https://github.com/smallvec/smallvec |
| `smawk` | 0.3.3 | MIT | https://github.com/mgeisler/smawk |
| `softaes` | 0.1.8 | MIT | https://github.com/jedisct1/rust-softaes |
| `stable_deref_trait` | 1.2.1 | MIT OR Apache-2.0 | https://github.com/storyyeller/stable_deref_trait |
| `stacker` | 0.1.25 | MIT OR Apache-2.0 | https://github.com/rust-lang/stacker |
| `static_assertions` | 1.1.0 | MIT OR Apache-2.0 | https://github.com/nvzqz/static-assertions-rs |
| `strength_reduce` | 0.2.4 | MIT OR Apache-2.0 | http://github.com/ejmahler/strength_reduce |
| `string-interner` | 0.15.0 | MIT/Apache-2.0 | https://github.com/robbepop/string-interner |
| `strsim` | 0.11.1 | MIT | https://github.com/rapidfuzz/strsim-rs |
| `strum` | 0.26.3 | MIT | https://github.com/Peternator7/strum |
| `strum_macros` | 0.26.4 | MIT | https://github.com/Peternator7/strum |
| `subtle` | 2.6.1 | BSD-3-Clause | https://github.com/dalek-cryptography/subtle |
| `symlink` | 0.1.0 | MIT/Apache-2.0 | https://gitlab.com/chris-morgan/symlink |
| `syn` | 1.0.109 | MIT OR Apache-2.0 | https://github.com/dtolnay/syn |
| `syn` | 2.0.119 | MIT OR Apache-2.0 | https://github.com/dtolnay/syn |
| `syn` | 3.0.10 | MIT OR Apache-2.0 | https://github.com/dtolnay/syn |
| `synstructure` | 0.14.0 | MIT | https://github.com/mystor/synstructure |
| `tap` | 1.0.1 | MIT | https://github.com/myrrlyn/tap |
| `tar` | 0.4.46 | MIT OR Apache-2.0 | https://github.com/composefs/tar-rs |
| `target-lexicon` | 0.13.6 | Apache-2.0 WITH LLVM-exception | https://github.com/bytecodealliance/target-lexicon |
| `tempfile` | 3.27.0 | MIT OR Apache-2.0 | https://github.com/Stebalien/tempfile |
| `termcolor` | 1.4.1 | Unlicense OR MIT | https://github.com/BurntSushi/termcolor |
| `textwrap` | 0.16.4 | MIT | https://github.com/mgeisler/textwrap |
| `thiserror` | 2.0.21 | MIT OR Apache-2.0 | https://github.com/dtolnay/thiserror |
| `thiserror-impl` | 2.0.21 | MIT OR Apache-2.0 | https://github.com/dtolnay/thiserror |
| `thread_local` | 1.1.10 | MIT OR Apache-2.0 | https://github.com/Amanieu/thread_local-rs |
| `time` | 0.3.55 | MIT OR Apache-2.0 | https://github.com/time-rs/time |
| `time-core` | 0.1.9 | MIT OR Apache-2.0 | https://github.com/time-rs/time |
| `time-macros` | 0.2.32 | MIT OR Apache-2.0 | https://github.com/time-rs/time |
| `tinystr` | 0.8.5 | Unicode-3.0 | https://github.com/unicode-org/icu4x |
| `tinyvec` | 1.13.3 | Zlib OR Apache-2.0 OR MIT | https://github.com/Lokathor/tinyvec |
| `tokio` | 1.54.1 | MIT | https://github.com/tokio-rs/tokio |
| `tokio-macros` | 2.7.2 | MIT | https://github.com/tokio-rs/tokio |
| `toml` | 0.8.23 | MIT OR Apache-2.0 | https://github.com/toml-rs/toml |
| `toml` | 1.2.3+spec-1.1.0 | MIT OR Apache-2.0 | https://github.com/toml-rs/toml |
| `toml_datetime` | 0.6.11 | MIT OR Apache-2.0 | https://github.com/toml-rs/toml |
| `toml_datetime` | 1.1.3+spec-1.1.0 | MIT OR Apache-2.0 | https://github.com/toml-rs/toml |
| `toml_edit` | 0.22.27 | MIT OR Apache-2.0 | https://github.com/toml-rs/toml |
| `toml_parser` | 1.1.7+spec-1.1.0 | MIT OR Apache-2.0 | https://github.com/toml-rs/toml |
| `toml_write` | 0.1.2 | MIT OR Apache-2.0 | https://github.com/toml-rs/toml |
| `toml_writer` | 1.2.0+spec-1.1.0 | MIT OR Apache-2.0 | https://github.com/toml-rs/toml |
| `tracing` | 0.1.44 | MIT | https://github.com/tokio-rs/tracing |
| `tracing-appender` | 0.2.5 | MIT | https://github.com/tokio-rs/tracing |
| `tracing-attributes` | 0.1.31 | MIT | https://github.com/tokio-rs/tracing |
| `tracing-core` | 0.1.36 | MIT | https://github.com/tokio-rs/tracing |
| `tracing-log` | 0.2.0 | MIT | https://github.com/tokio-rs/tracing |
| `tracing-subscriber` | 0.3.23 | MIT | https://github.com/tokio-rs/tracing |
| `tract-core` | 0.21.12 | MIT OR Apache-2.0 | https://github.com/snipsco/tract |
| `tract-data` | 0.21.12 | MIT OR Apache-2.0 | https://github.com/snipsco/tract |
| `tract-hir` | 0.21.12 | MIT OR Apache-2.0 | https://github.com/snipsco/tract |
| `tract-linalg` | 0.21.12 | MIT OR Apache-2.0 | https://github.com/snipsco/tract |
| `tract-nnef` | 0.21.12 | MIT OR Apache-2.0 | https://github.com/snipsco/tract |
| `tract-onnx` | 0.21.12 | MIT OR Apache-2.0 | https://github.com/snipsco/tract |
| `tract-onnx-opl` | 0.21.12 | MIT OR Apache-2.0 | https://github.com/snipsco/tract |
| `transpose` | 0.2.3 | MIT OR Apache-2.0 | https://github.com/ejmahler/transpose |
| `turso` | 0.8.4 | MIT | https://github.com/tursodatabase/turso |
| `turso_core` | 0.8.4 | MIT | https://github.com/tursodatabase/turso |
| `turso_ext` | 0.8.4 | MIT | https://github.com/tursodatabase/turso |
| `turso_macros` | 0.8.4 | MIT | https://github.com/tursodatabase/turso |
| `turso_parser` | 0.8.4 | MIT | https://github.com/tursodatabase/turso |
| `turso_sdk_kit` | 0.8.4 | MIT | https://github.com/tursodatabase/turso |
| `turso_sdk_kit_macros` | 0.8.4 | MIT | https://github.com/tursodatabase/turso |
| `turso_sync_engine` | 0.8.4 | MIT | https://github.com/tursodatabase/turso |
| `turso_sync_sdk_kit` | 0.8.4 | MIT | https://github.com/tursodatabase/turso |
| `twox-hash` | 2.1.5 | MIT | https://github.com/shepmaster/twox-hash |
| `typenum` | 1.20.1 | MIT OR Apache-2.0 | https://github.com/paholg/typenum |
| `ucd-trie` | 0.1.8 | MIT OR Apache-2.0 | https://github.com/BurntSushi/ucd-generate |
| `uncased` | 0.9.10 | MIT OR Apache-2.0 | https://github.com/SergioBenitez/uncased |
| `unicode-ident` | 1.0.27 | (MIT OR Apache-2.0) AND Unicode-3.0 | https://github.com/dtolnay/unicode-ident |
| `unicode-normalization` | 0.1.26 | (MIT OR Apache-2.0) AND Unicode-3.0 | https://github.com/unicode-rs/unicode-normalization |
| `unicode-segmentation` | 1.14.0 | MIT OR Apache-2.0 | https://github.com/unicode-rs/unicode-segmentation |
| `unicode-width` | 0.1.14 | MIT OR Apache-2.0 | https://github.com/unicode-rs/unicode-width |
| `unicode-width` | 0.2.3 | MIT OR Apache-2.0 | https://github.com/unicode-rs/unicode-width |
| `uniffi` | 0.33.0 | MPL-2.0 | https://github.com/mozilla/uniffi-rs |
| `uniffi_bindgen` | 0.33.0 | MPL-2.0 | https://github.com/mozilla/uniffi-rs |
| `uniffi_core` | 0.33.0 | MPL-2.0 | https://github.com/mozilla/uniffi-rs |
| `uniffi_internal_macros` | 0.33.0 | MPL-2.0 | https://github.com/mozilla/uniffi-rs |
| `uniffi_macros` | 0.33.0 | MPL-2.0 | https://github.com/mozilla/uniffi-rs |
| `uniffi_meta` | 0.33.0 | MPL-2.0 | https://github.com/mozilla/uniffi-rs |
| `uniffi_parse_rs` | 0.33.0 | MPL-2.0 | https://github.com/mozilla/uniffi-rs |
| `uniffi_pipeline` | 0.33.0 | MPL-2.0 | https://github.com/mozilla/uniffi-rs |
| `uniffi_udl` | 0.33.0 | MPL-2.0 | https://github.com/mozilla/uniffi-rs |
| `universal-hash` | 0.5.1 | MIT OR Apache-2.0 | https://github.com/RustCrypto/traits |
| `utf16_iter` | 1.1.0 | Apache-2.0 OR MIT | https://github.com/hsivonen/utf16_iter |
| `utf8_iter` | 1.1.0 | Apache-2.0 OR MIT | https://github.com/hsivonen/utf8_iter |
| `utf_types` | 1.0.0 | Apache-2.0 OR MIT | https://github.com/hsivonen/utf_types |
| `uuid` | 1.29.3 | Apache-2.0 OR MIT | https://github.com/uuid-rs/uuid |
| `valuable` | 0.1.1 | MIT | https://github.com/tokio-rs/valuable |
| `version_check` | 0.9.5 | MIT/Apache-2.0 | https://github.com/SergioBenitez/version_check |
| `walkdir` | 2.5.1 | Unlicense/MIT | https://github.com/BurntSushi/walkdir |
| `wasi` | 0.11.1+wasi-snapshot-preview1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | https://github.com/bytecodealliance/wasi |
| `wasip2` | 1.0.4+wasi-0.2.12 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | https://github.com/bytecodealliance/wasi-rs |
| `wasm-bindgen` | 0.2.130 | MIT OR Apache-2.0 | https://github.com/wasm-bindgen/wasm-bindgen |
| `wasm-bindgen-futures` | 0.4.80 | MIT OR Apache-2.0 | https://github.com/wasm-bindgen/wasm-bindgen/tree/master/crates/futures |
| `wasm-bindgen-macro` | 0.2.130 | MIT OR Apache-2.0 | https://github.com/wasm-bindgen/wasm-bindgen/tree/master/crates/macro |
| `wasm-bindgen-macro-support` | 0.2.130 | MIT OR Apache-2.0 | https://github.com/wasm-bindgen/wasm-bindgen/tree/main/crates/macro-support |
| `wasm-bindgen-shared` | 0.2.130 | MIT OR Apache-2.0 | https://github.com/wasm-bindgen/wasm-bindgen/tree/master/crates/shared |
| `weedle2` | 5.0.0 | MIT | https://github.com/mozilla/uniffi-rs |
| `which` | 4.4.2 | MIT | https://github.com/harryfei/which-rs.git |
| `winapi-util` | 0.1.11 | Unlicense OR MIT | https://github.com/BurntSushi/winapi-util |
| `windows_aarch64_gnullvm` | 0.52.6 | MIT OR Apache-2.0 | https://github.com/microsoft/windows-rs |
| `windows_aarch64_msvc` | 0.52.6 | MIT OR Apache-2.0 | https://github.com/microsoft/windows-rs |
| `windows-core` | 0.100.0 | MIT OR Apache-2.0 | https://github.com/microsoft/windows-rs |
| `windows-core` | 0.62.2 | MIT OR Apache-2.0 | https://github.com/microsoft/windows-rs |
| `windows_i686_gnu` | 0.52.6 | MIT OR Apache-2.0 | https://github.com/microsoft/windows-rs |
| `windows_i686_gnullvm` | 0.52.6 | MIT OR Apache-2.0 | https://github.com/microsoft/windows-rs |
| `windows_i686_msvc` | 0.52.6 | MIT OR Apache-2.0 | https://github.com/microsoft/windows-rs |
| `windows-implement` | 0.100.0 | MIT OR Apache-2.0 | https://github.com/microsoft/windows-rs |
| `windows-implement` | 0.60.2 | MIT OR Apache-2.0 | https://github.com/microsoft/windows-rs |
| `windows-interface` | 0.100.0 | MIT OR Apache-2.0 | https://github.com/microsoft/windows-rs |
| `windows-interface` | 0.59.3 | MIT OR Apache-2.0 | https://github.com/microsoft/windows-rs |
| `windows-link` | 0.100.0 | MIT OR Apache-2.0 | https://github.com/microsoft/windows-rs |
| `windows-link` | 0.101.0 | MIT OR Apache-2.0 | https://github.com/microsoft/windows-rs |
| `windows-link` | 0.2.1 | MIT OR Apache-2.0 | https://github.com/microsoft/windows-rs |
| `windows-result` | 0.100.0 | MIT OR Apache-2.0 | https://github.com/microsoft/windows-rs |
| `windows-result` | 0.4.1 | MIT OR Apache-2.0 | https://github.com/microsoft/windows-rs |
| `windows-strings` | 0.100.0 | MIT OR Apache-2.0 | https://github.com/microsoft/windows-rs |
| `windows-strings` | 0.5.1 | MIT OR Apache-2.0 | https://github.com/microsoft/windows-rs |
| `windows-sys` | 0.101.0 | MIT OR Apache-2.0 | https://github.com/microsoft/windows-rs |
| `windows-sys` | 0.59.0 | MIT OR Apache-2.0 | https://github.com/microsoft/windows-rs |
| `windows-sys` | 0.61.2 | MIT OR Apache-2.0 | https://github.com/microsoft/windows-rs |
| `windows-targets` | 0.52.6 | MIT OR Apache-2.0 | https://github.com/microsoft/windows-rs |
| `windows_x86_64_gnu` | 0.52.6 | MIT OR Apache-2.0 | https://github.com/microsoft/windows-rs |
| `windows_x86_64_gnullvm` | 0.52.6 | MIT OR Apache-2.0 | https://github.com/microsoft/windows-rs |
| `windows_x86_64_msvc` | 0.52.6 | MIT OR Apache-2.0 | https://github.com/microsoft/windows-rs |
| `winnow` | 0.7.15 | MIT | https://github.com/winnow-rs/winnow |
| `winnow` | 1.0.5 | MIT | https://github.com/winnow-rs/winnow |
| `wit-bindgen` | 0.57.1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | https://github.com/bytecodealliance/wit-bindgen |
| `write16` | 1.0.0 | Apache-2.0 OR MIT | https://github.com/hsivonen/write16 |
| `writeable` | 0.6.4 | Unicode-3.0 | https://github.com/unicode-org/icu4x |
| `wyz` | 0.5.1 | MIT | https://github.com/myrrlyn/wyz |
| `xattr` | 1.7.0 | MIT OR Apache-2.0 | https://github.com/Stebalien/xattr |
| `yoke` | 0.8.4 | Unicode-3.0 | https://github.com/unicode-org/icu4x |
| `yoke-derive` | 0.8.4 | Unicode-3.0 | https://github.com/unicode-org/icu4x |
| `zerocopy` | 0.8.66 | BSD-2-Clause OR Apache-2.0 OR MIT | https://github.com/google/zerocopy |
| `zerocopy-derive` | 0.8.66 | BSD-2-Clause OR Apache-2.0 OR MIT | https://github.com/google/zerocopy |
| `zerofrom` | 0.1.8 | Unicode-3.0 | https://github.com/unicode-org/icu4x |
| `zerofrom-derive` | 0.1.8 | Unicode-3.0 | https://github.com/unicode-org/icu4x |
| `zerotrie` | 0.2.5 | Unicode-3.0 | https://github.com/unicode-org/icu4x |
| `zerovec` | 0.11.9 | Unicode-3.0 | https://github.com/unicode-org/icu4x |
| `zerovec-derive` | 0.11.7 | Unicode-3.0 | https://github.com/unicode-org/icu4x |
| `zlib-rs` | 0.6.9 | Zlib | https://github.com/trifectatechfoundation/zlib-rs |
| `zmij` | 1.0.23 | MIT | https://github.com/dtolnay/zmij |

## Common License Texts & References

- **Apache-2.0**: https://www.apache.org/licenses/LICENSE-2.0
- **MIT**: https://opensource.org/licenses/MIT
- **MPL-2.0**: https://www.mozilla.org/en-US/MPL/2.0/
- **BSD-2-Clause / BSD-3-Clause**: https://opensource.org/licenses/BSD-3-Clause
- **LGPL-2.1-or-later**: https://www.gnu.org/licenses/old-licenses/lgpl-2.1.html
- **Unicode-3.0**: https://www.unicode.org/license.txt
- **Unlicense**: https://unlicense.org/
