# blockchain-compression

**Rust library for lossless compression of Solana blockchain data, with Zstandard presets for archival and indexing.**

[![Crates.io](https://img.shields.io/crates/v/blockchain-compression)](https://crates.io/crates/blockchain-compression)
[![docs.rs](https://img.shields.io/docsrs/blockchain-compression)](https://docs.rs/blockchain-compression)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![CI](https://github.com/cryptuon/blockchain-compression/actions/workflows/ci.yml/badge.svg)](https://github.com/cryptuon/blockchain-compression/actions)

**[🌐 Site](https://blockchain-compression.cryptuon.com/) · [📚 Docs](https://docs.cryptuon.com/blockchain-compression/) · [📦 crates.io](https://crates.io/crates/blockchain-compression) · [🔬 Cryptuon Research](https://github.com/cryptuon)**

---

## Why blockchain-compression?

As chains grow, the cost of *storing* and *moving* their history grows with them. Archival nodes, indexers, RPC providers, and DePIN storage networks all pay that bill — and it only goes up. Blockchain data is full of repeated structures -- program IDs, public keys, signatures, common lamport amounts -- that general-purpose compressors don't exploit. This library wraps Zstandard in Solana-oriented presets and a built-in dictionary, behind a small trait-based API, with exact lossless roundtrip for `SolanaCompressor`.

**Current state (December 2026):** compression ratios are workload-dependent and a reproducible benchmark on real, post-Alpenglow Solana data is in progress ([#7](https://github.com/cryptuon/blockchain-compression/issues/7)). On synthetic Solana-shaped binary data (random signatures, pubkeys drawn from a shared pool), the presets measured between about 1.5:1 and 3:1 depending on how often keys repeat, roughly the same as plain zstd at the same level. The built-in dictionary does not yet beat plain zstd on binary data ([#8](https://github.com/cryptuon/blockchain-compression/issues/8)). Earlier "up to 60:1" figures came from highly repetitive synthetic fixtures and have been withdrawn.

**Token:** none. This project has no token, and none is planned.

### Why this matters in 2026

State bloat and data movement are the unglamorous core of blockchain scaling. The 2026 conversation is dominated by agentic payments, verifiable and on-chain AI, RWA, parallel EVM, and atomic composability — but every one of those produces *more* on-chain state and *more* history that somebody has to keep. DePIN storage networks and archival infrastructure are where that cost lands. A dictionary-aware, lossless, dependency-light compressor sits squarely in that lane: cheaper archives, cheaper backfills, cheaper cold storage, cheaper data egress between nodes.

The shape of the data is also changing. Since Alpenglow (Votor) activated on Solana mainnet in epoch 1064 on 21 October 2026, validator votes are BLS messages exchanged off-chain instead of vote transactions inside blocks ([solana.com/upgrades/alpenglow](https://solana.com/upgrades/alpenglow)). Compression ratios measured on older, vote-heavy blocks will not carry over to current ones, which is why the benchmark in [#7](https://github.com/cryptuon/blockchain-compression/issues/7) targets post-Alpenglow data.

See the [**Roadmap**](ROADMAP.md) for where this is headed and the cheapest path to a production-grade crate.

### How it compares

Run both encoders on a sample of *your* data — the ratio you measure on your workload is the only one that matters. As a starting point:

| Approach | Dictionary support | Chain-data ratio | Tradeoff | Maturity |
|----------|-------------------|------------------|----------|----------|
| **blockchain-compression** | Built-in Solana dictionary (experimental) | About the same as plain zstd at the same level today; benchmark in progress ([#7](https://github.com/cryptuon/blockchain-compression/issues/7)) | Presets and a small API on top of zstd; dictionary tuning still to come ([#8](https://github.com/cryptuon/blockchain-compression/issues/8)) | Young crate, actively developed |
| Raw Zstandard | Generic dictionaries only | Strong general-purpose; no chain-specific priors | Excellent all-rounder; leaves chain-pattern ratio on the table | Mature, battle-tested |
| gzip / DEFLATE | None; small history window | Weakest of the three on chain data | Ubiquitous, tiny footprint, decades of track record | Very mature (shipped here behind the `deflate` flag) |
| No compression | — | 1:1 | Zero CPU, maximum storage and egress cost | N/A |

On arbitrary, non-chain data you get vanilla Zstandard. Any gain from chain-specific dictionaries will be concentrated where chain workloads are repetitive (account snapshots, batched transactions, archival history), and is not yet demonstrated.

### Measure on your data

`measure_dir` runs every preset, and plain zstd at the same level, over the files in a directory, checks each roundtrip and prints one TSV row per file and codec:

```bash
cargo run --release --example measure_dir --features zstd -- path/to/your/sample
```

## Quick Start

Add to your `Cargo.toml`:

```toml
[dependencies]
blockchain-compression = { version = "0.1", features = ["zstd"] }
```

Compress and decompress:

```rust
use blockchain_compression::presets::solana::{SolanaCompressor, SolanaPreset};
use blockchain_compression::core::traits::CompressionStrategy;

let mut compressor = SolanaCompressor::new(SolanaPreset::Transactions);

let compressed = compressor.compress(data)?;
let decompressed = compressor.decompress(&compressed)?;
assert_eq!(data, decompressed.as_slice());
```

## Features

- **6 compression presets** -- from real-time (`FastCompression`, zstd level 3) to archival (`MaxCompression`, zstd level 19)
- **Built-in Solana dictionary** -- experimental; it does not yet improve on plain zstd for binary data ([#8](https://github.com/cryptuon/blockchain-compression/issues/8))
- **Lossless** -- `SolanaCompressor` is a zstd round trip and returns the exact input bytes
- **Multiple backends** -- Zstandard, DEFLATE, and LZ4 behind feature flags (`SolanaCompressor` needs `zstd`)
- **`Send` + `Sync` types** -- use one compressor per thread; `compress` takes `&mut self`
- **Trait-based architecture** -- composable `CompressionStrategy` trait for custom implementations

### Experimental types: not lossless

`PracticalMaxCompression`, `PatternEngine`, `MultiPassCompressor` and `EnhancedCTW` are exported but are **experimental and must not be used for data you need back**. `PracticalMaxCompression` and `PatternEngine` do not round-trip (decompressed bytes differ from the input, see [#5](https://github.com/cryptuon/blockchain-compression/issues/5)), `MultiPassCompressor` has no decompressor, and `EnhancedCTW` is currently a DEFLATE wrapper. Their future is open for discussion in [this RFC](https://github.com/cryptuon/blockchain-compression/discussions/3).

## Presets

| Preset | Zstd Level | Best For |
|--------|-----------|----------|
| `FastCompression` | 3 | Real-time processing |
| `Transactions` | 3 | Transaction data |
| `Instructions` | 6 | Program instructions |
| `Accounts` | 6 | Account state snapshots |
| `Mixed` | 6 | General-purpose |
| `MaxCompression` | 19 | Archival storage |

Ratios depend entirely on your data. Measure on a sample of your own workload; a reproducible cross-workload benchmark is tracked in [#7](https://github.com/cryptuon/blockchain-compression/issues/7).

## Installation

Enable the compression backend you need:

```toml
# Zstandard (recommended)
blockchain-compression = { version = "0.1", features = ["zstd"] }

# DEFLATE
blockchain-compression = { version = "0.1", features = ["deflate"] }

# LZ4
blockchain-compression = { version = "0.1", features = ["lz4"] }
```

## Building and Testing

```bash
# Build
cargo build --features zstd

# Run tests
cargo test --features zstd

# Run examples (the benchmark example uses synthetic data)
cargo run --example basic_usage --features zstd
cargo run --example performance_benchmark --features zstd
```

A criterion benchmark (`cargo bench`) is planned in [#7](https://github.com/cryptuon/blockchain-compression/issues/7).

## Documentation

- [Roadmap](ROADMAP.md) -- vision, milestones, and the cheapest path to production
- [API Reference](https://docs.rs/blockchain-compression) -- full Rustdoc on docs.rs
- [User Guide](documentation/) -- mkdocs-based guides and tutorials
- [API Details](docs/API.md) -- in-repo API documentation
- [Examples](examples/) -- runnable code examples

## Contributing

Open work is on the [roadmap board](https://github.com/orgs/cryptuon/projects/1) and in issues labelled [`good first issue`](https://github.com/cryptuon/blockchain-compression/labels/good%20first%20issue) and [`agent-ready`](https://github.com/cryptuon/blockchain-compression/labels/agent-ready). See [CONTRIBUTING.md](CONTRIBUTING.md) and [AGENTS.md](AGENTS.md). Questions go to [Discussions](https://github.com/cryptuon/blockchain-compression/discussions).

## Contributors

Thanks to everyone who has contributed. Pick an issue labelled [`good first issue`](https://github.com/cryptuon/blockchain-compression/issues?q=is%3Aopen+label%3A%22good+first+issue%22)
or browse the [roadmap board](https://github.com/orgs/cryptuon/projects/1) to join them.

[![Contributors](https://contrib.rocks/image?repo=cryptuon/blockchain-compression)](https://github.com/cryptuon/blockchain-compression/graphs/contributors)

See the [org-wide contributors wall](https://github.com/cryptuon/.github/blob/main/CONTRIBUTORS.md).

## License

MIT

---

## Part of Cryptuon Research

`blockchain-compression` is one of [20 open-source blockchain-infrastructure projects](https://www.cryptuon.com/projects) from **[Cryptuon Research](https://www.cryptuon.com)** — blockchain theory, shipped as protocols.

**Related projects:** [commit-reveal](https://commit-reveal.cryptuon.com/) · [SolanaVault](https://solanavault.cryptuon.com/) · [Zig-EVM](https://zig-evm.cryptuon.com/)

Docs: [docs.cryptuon.com/blockchain-compression](https://docs.cryptuon.com/blockchain-compression/) · Contact: [contact@cryptuon.com](mailto:contact@cryptuon.com)
