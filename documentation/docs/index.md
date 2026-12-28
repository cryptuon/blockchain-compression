# blockchain-compression

**Rust library for lossless compression of Solana blockchain data, with Zstandard presets for archival and indexing.**

---

## Overview

`blockchain-compression` is a Rust library that wraps Zstandard (zstd) in Solana-oriented presets and a built-in dictionary of common program IDs and patterns. Today its ratios are about the same as plain zstd at the same level; a reproducible benchmark on post-Alpenglow Solana data is in progress ([#7](https://github.com/cryptuon/blockchain-compression/issues/7)), and dictionary training is tracked in [#8](https://github.com/cryptuon/blockchain-compression/issues/8).

## Key Features

- **Lossless** -- `SolanaCompressor` returns the exact input bytes
- **6 compression presets** mapping to zstd levels 3, 6 and 19
- **Built-in Zstandard dictionary** of common Solana program IDs and patterns (experimental; does not yet beat plain zstd on binary data)
- **Multiple backends** -- Zstandard (recommended, required by `SolanaCompressor`), DEFLATE, LZ4
- **`Send` + `Sync` types** -- use one compressor per thread

!!! warning "Experimental types are not lossless"
    `PracticalMaxCompression`, `PatternEngine`, `MultiPassCompressor` and `EnhancedCTW` are experimental. `PracticalMaxCompression` and `PatternEngine` do not round-trip ([#5](https://github.com/cryptuon/blockchain-compression/issues/5)). Do not use them for data you need back.
- **Trait-based architecture** -- implement `CompressionStrategy` for custom compressors

## At a Glance

```rust
use blockchain_compression::presets::solana::{SolanaCompressor, SolanaPreset};
use blockchain_compression::core::traits::CompressionStrategy;

let mut compressor = SolanaCompressor::new(SolanaPreset::Transactions);

let compressed = compressor.compress(data)?;
let decompressed = compressor.decompress(&compressed)?;
assert_eq!(data, decompressed.as_slice());
```

## Presets

| Preset | Zstd Level | Best For |
|--------|-----------|----------|
| `FastCompression` | 3 | Real-time processing |
| `Transactions` | 3 | Transaction data |
| `Instructions` | 6 | Program instructions |
| `Accounts` | 6 | Account state snapshots |
| `Mixed` | 6 | General-purpose |
| `MaxCompression` | 19 | Archival storage |

Ratios are workload-dependent. Measure on a sample of your own data.

## Used by

- [SolanaVault](https://github.com/cryptuon/solanavault): a research prototype of a storage network for Solana block history. Its [`vault-core`](https://github.com/cryptuon/solanavault/blob/main/crates/vault-core/Cargo.toml) crate uses this library as a Git dependency with the `zstd` feature.

## Next Steps

- [Getting Started](getting-started.md) -- install and run your first compression
- [Presets](presets.md) -- choose the right preset for your data
- [API Reference](api-reference.md) -- full trait and type documentation
