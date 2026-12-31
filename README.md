<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/assets/banner-dark.svg">
    <img src=".github/assets/banner-light.svg" alt="blockchain-compression: lossless compression for Solana blockchain data" width="100%">
  </picture>
</p>

<p align="center">
  <a href="https://github.com/cryptuon/blockchain-compression/actions/workflows/ci.yml"><img src="https://github.com/cryptuon/blockchain-compression/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue.svg" alt="License: MIT"></a>
  <img src="https://img.shields.io/badge/status-alpha-orange" alt="Status: alpha">
  <img src="https://img.shields.io/badge/token-none-lightgrey" alt="Token: none">
  <a href="https://crates.io/crates/blockchain-compression"><img src="https://img.shields.io/crates/v/blockchain-compression" alt="crates.io"></a>
  <a href="https://github.com/cryptuon/blockchain-compression/issues?q=is%3Aopen+label%3A%22good+first+issue%22"><img src="https://img.shields.io/github/issues/cryptuon/blockchain-compression/good%20first%20issue?label=good%20first%20issues" alt="Good first issues"></a>
  <a href="https://github.com/cryptuon/blockchain-compression/discussions"><img src="https://img.shields.io/github/discussions/cryptuon/blockchain-compression" alt="Discussions"></a>
</p>

<p align="center">
  <a href="https://docs.cryptuon.com/blockchain-compression/">Docs</a> ·
  <a href="https://blockchain-compression.cryptuon.com/">Website</a> ·
  <a href="https://github.com/orgs/cryptuon/projects/1">Roadmap board</a> ·
  <a href="https://github.com/cryptuon/blockchain-compression/discussions">Discussions</a> ·
  <a href="CONTRIBUTING.md">Contributing</a> ·
  <a href="https://github.com/cryptuon/talent">Talent hub</a>
</p>

**Rust library for lossless compression of Solana blockchain data, with Zstandard presets for archival and indexing.**

Archival nodes, indexers, RPC providers and DePIN storage networks all pay to store and move chain history, and that
bill only grows. Blockchain data is full of repeated structures (program IDs, public keys, signatures, common lamport
amounts) that general-purpose compressors don't know about. This crate wraps Zstandard in Solana-oriented presets and a
built-in dictionary behind a small trait-based API, with exact lossless round trips for `SolanaCompressor`. The shape of
the data is changing too: since Alpenglow (Votor) activated on Solana mainnet in epoch 1064 on 21 October 2026, votes
are off-chain BLS messages rather than vote transactions in blocks
([solana.com/upgrades/alpenglow](https://solana.com/upgrades/alpenglow)), so ratios measured on older, vote-heavy
blocks will not carry over.

<p align="center"><img src=".github/assets/terminal.svg" alt="Terminal session: generating a synthetic Solana-shaped sample, measuring every preset against plain zstd with measure_dir, and running the round-trip tests" width="860"></p>

## Status

Published on crates.io as **0.1.0**. Young crate, actively developed.

- **Works:** `SolanaCompressor` with six zstd presets, byte-exact lossless round trip, DEFLATE and LZ4 backends behind
  feature flags, the `measure_dir` example for measuring your own data.
- **In progress:** a reproducible benchmark on real, post-Alpenglow Solana data
  ([#7](https://github.com/cryptuon/blockchain-compression/issues/7)); making the built-in dictionary beat plain zstd
  on binary data ([#8](https://github.com/cryptuon/blockchain-compression/issues/8)).
- **Not lossless (experimental):** `PracticalMaxCompression`, `PatternEngine`, `MultiPassCompressor`, `EnhancedCTW`
  (see [below](#experimental-types-not-lossless)).

**Measured ratios:** on synthetic Solana-shaped binary data (random signatures, pubkeys drawn from a shared pool), the
presets measured between about **1.5:1 and 3:1** depending on how often keys repeat, roughly the same as plain zstd at
the same level. The built-in dictionary does not yet beat plain zstd on binary data; in the recording above, with keys
drawn from a larger pool, the presets at levels 3 and 6 came out below plain zstd (about 1.2:1 against 2.2:1), which is
part of the dictionary work in [#8](https://github.com/cryptuon/blockchain-compression/issues/8). Earlier "up to 60:1" figures came
from highly repetitive synthetic fixtures and **have been withdrawn**. Ratios depend entirely on your data; measure on
a sample of your own workload.

**Token:** none. This project has no token, and none is planned.

## How it works

```mermaid
flowchart LR
    IN["Your bytes: blocks, transactions, accounts"] --> SC["SolanaCompressor (src/presets/solana.rs)"]
    P["SolanaPreset: zstd level 3, 6 or 19"] --> SC
    D["Built-in Solana dictionary (experimental)"] --> SC
    SC --> Z["zstd backend (feature zstd)"]
    Z --> OUT["Compressed bytes"]
    OUT --> DEC["SolanaCompressor::decompress"]
    DEC --> RT["Exact input bytes"]
    T["CompressionStrategy trait (src/core/traits.rs)"] --- SC
    T -.- EXP["Experimental, not lossless (src/algorithms, src/core/pattern_engine.rs)"]
```

`SolanaCompressor` picks a zstd level from the preset and compresses with zstd plus the built-in dictionary;
decompression uses the same dictionary and returns the exact input. Every strategy implements the `CompressionStrategy` trait, so you can plug in your own.

## Features

| Feature | Status | Link |
|---|---|---|
| `SolanaCompressor`, lossless zstd round trip | ✅ works | [`src/presets/solana.rs`](src/presets/solana.rs) |
| Six presets, zstd level 3 to 19 | ✅ works | [Presets](#presets) |
| DEFLATE and LZ4 backends behind feature flags | ✅ works | [Installation](#installation) |
| `Send` + `Sync` types (one compressor per thread; `compress` takes `&mut self`) | ✅ works | [docs.rs](https://docs.rs/blockchain-compression) |
| Trait-based `CompressionStrategy` for custom implementations | ✅ works | [`src/core/traits.rs`](src/core/traits.rs) |
| `measure_dir`: measure every preset against plain zstd on your files | ✅ works | [`examples/measure_dir.rs`](examples/measure_dir.rs) |
| Built-in Solana dictionary that beats plain zstd | 🚧 in progress | [#8](https://github.com/cryptuon/blockchain-compression/issues/8) |
| Reproducible benchmark on post-Alpenglow mainnet data | 🚧 in progress | [#7](https://github.com/cryptuon/blockchain-compression/issues/7) |
| Criterion benchmark (`cargo bench`) | 📋 planned | [#7](https://github.com/cryptuon/blockchain-compression/issues/7) |
| Custom level / custom dictionary constructors | 📋 planned | [#26](https://github.com/cryptuon/blockchain-compression/issues/26) |

## Quick start

Requires stable Rust (edition 2021). Add the crate with the zstd backend:

```toml
[dependencies]
blockchain-compression = { version = "0.1", features = ["zstd"] }
```

Compress and decompress:

```rust
use blockchain_compression::presets::solana::{SolanaCompressor, SolanaPreset};
use blockchain_compression::core::traits::CompressionStrategy;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let data: &[u8] = b"your Solana block, transaction or account bytes";

    let mut compressor = SolanaCompressor::new(SolanaPreset::Transactions);

    let compressed = compressor.compress(data)?;
    let decompressed = compressor.decompress(&compressed)?;
    assert_eq!(data, decompressed.as_slice()); // byte-exact

    Ok(())
}
```

### Measure on your data

`measure_dir` runs every preset, and plain zstd at the same level, over the files in a directory, checks each round
trip and prints one TSV row per file and codec:

```bash
cargo run --release --example measure_dir --features zstd -- path/to/your/sample
```

The filename column preserves readable UTF-8. Decode `\\` as a literal backslash,
`\t`, `\r` and `\n` as tab, carriage return and newline, and `\xHH` as
one byte (two uppercase hexadecimal digits) for non-UTF-8 filename bytes.
Interpret escapes from left to right; on Unix this recovers the original filename
bytes without adding TSV delimiters or records.

### Build and test from source

These mirror [`.github/workflows/ci.yml`](.github/workflows/ci.yml); no network access is needed for tests.

```bash
git clone https://github.com/cryptuon/blockchain-compression
cd blockchain-compression
cargo test --features zstd          # main test run (SolanaCompressor needs zstd)
cargo test --all-features           # all backends
cargo build --examples --features zstd

# Examples (the benchmark example uses synthetic data)
cargo run --example basic_usage --features zstd
cargo run --example performance_benchmark --features zstd
```

## Presets

| Preset | Zstd level | Best for |
|--------|-----------|----------|
| `FastCompression` | 3 | Real-time processing |
| `Transactions` | 3 | Transaction data |
| `Instructions` | 6 | Program instructions |
| `Accounts` | 6 | Account state snapshots |
| `Mixed` | 6 | General-purpose |
| `MaxCompression` | 19 | Archival storage |

Ratios depend entirely on your data. Measure on a sample of your own workload; a reproducible cross-workload benchmark
is tracked in [#7](https://github.com/cryptuon/blockchain-compression/issues/7).

With the `zstd` feature, `SolanaCompressor::with_level(preset, level)` overrides the level and keeps the built-in dictionary.
Use `with_dictionary(preset, bytes)` or `without_dictionary(preset)` to keep the preset level with a custom dictionary or
plain zstd. Save the exact dictionary for decoding. Using the wrong raw dictionary can silently corrupt the output.

## Installation

Enable the compression backend you need (the default feature set is `deflate` only):

```toml
# Zstandard (recommended; required for SolanaCompressor)
blockchain-compression = { version = "0.1", features = ["zstd"] }

# DEFLATE
blockchain-compression = { version = "0.1", features = ["deflate"] }

# LZ4
blockchain-compression = { version = "0.1", features = ["lz4"] }
```

## Experimental types: not lossless

`PracticalMaxCompression`, `PatternEngine`, `MultiPassCompressor` and `EnhancedCTW` are exported but are
**experimental and must not be used for data you need back**. `PracticalMaxCompression` and `PatternEngine` do not
round-trip (decompressed bytes differ from the input, see
[#5](https://github.com/cryptuon/blockchain-compression/issues/5)), `MultiPassCompressor` has no decompressor, and
`EnhancedCTW` is currently a DEFLATE wrapper. Their future is open for discussion in
[this RFC](https://github.com/cryptuon/blockchain-compression/discussions/3).

## How it compares

Run both encoders on a sample of *your* data; the ratio you measure on your workload is the only one that matters. As a
starting point:

| Approach | Dictionary support | Chain-data ratio | Tradeoff | Maturity |
|----------|-------------------|------------------|----------|----------|
| **blockchain-compression** | Built-in Solana dictionary (experimental) | About the same as plain zstd at the same level today; benchmark in progress ([#7](https://github.com/cryptuon/blockchain-compression/issues/7)) | Presets and a small API on top of zstd; dictionary tuning still to come ([#8](https://github.com/cryptuon/blockchain-compression/issues/8)) | Young crate, actively developed |
| Raw Zstandard | Generic dictionaries only | Strong general-purpose; no chain-specific priors | Excellent all-rounder; leaves chain-pattern ratio on the table | Mature, battle-tested |
| gzip / DEFLATE | None; small history window | Weakest of the three on chain data | Ubiquitous, tiny footprint, decades of track record | Very mature (shipped here behind the `deflate` flag) |
| No compression | n/a | 1:1 | Zero CPU, maximum storage and egress cost | N/A |

On arbitrary, non-chain data you get vanilla Zstandard. Any gain from chain-specific dictionaries will be concentrated
where chain workloads are repetitive (account snapshots, batched transactions, archival history), and is not yet
demonstrated.

## Project layout

```text
src/
  lib.rs              crate docs and re-exports
  core/               CompressionStrategy trait, errors, stats; PatternEngine (experimental)
  presets/solana.rs   SolanaCompressor and SolanaPreset (the supported, lossless path)
  algorithms/         PracticalMaxCompression, MultiPassCompressor, EnhancedCTW (experimental)
tests/                integration tests; roundtrip_regressions.rs holds ignored tests for known bugs
examples/             basic_usage, performance_benchmark, solanavault_integration, measure_dir
docs/API.md           in-repo API notes
documentation/        MkDocs site published at docs.cryptuon.com/blockchain-compression
```

## Documentation

- [Roadmap](ROADMAP.md): vision, milestones, and the cheapest path to production
- [API reference](https://docs.rs/blockchain-compression): full Rustdoc on docs.rs
- [User guide](https://docs.cryptuon.com/blockchain-compression/) (source in [`documentation/`](documentation/))
- [API details](docs/API.md): in-repo API documentation
- [Examples](examples/): runnable code examples

## Used by

- [SolanaVault](https://github.com/cryptuon/solanavault): a research prototype of a storage network for Solana block history. Its [`vault-core`](https://github.com/cryptuon/solanavault/blob/main/crates/vault-core/Cargo.toml) crate uses this library as a Git dependency with the `zstd` feature.

## Contributing

New contributors are very welcome, and the work is well scoped:

- Start with an issue labelled [`good first issue`](https://github.com/cryptuon/blockchain-compression/issues?q=is%3Aopen+label%3A%22good+first+issue%22)
  or [`agent-ready`](https://github.com/cryptuon/blockchain-compression/issues?q=is%3Aissue+is%3Aopen+label%3Aagent-ready)
  (each names the files involved and has "Done when" criteria).
- See everything that is planned on the [roadmap board](https://github.com/orgs/cryptuon/projects/1).
- Ask questions or propose ideas in [Discussions](https://github.com/cryptuon/blockchain-compression/discussions).
- Read [CONTRIBUTING.md](CONTRIBUTING.md) for the PR flow and [AGENTS.md](AGENTS.md) for commands, layout and
  conventions (for coding agents and humans alike).
- Looking for a longer-term role? See the [Cryptuon talent hub](https://github.com/cryptuon/talent).

Cryptuon Research is community-driven, with no company behind it; mainnet launches and tokens happen only by community
consensus (see the [charter](https://github.com/cryptuon/.github/blob/main/CHARTER.md)).

## Contributors

Thanks to everyone who has contributed. Pick an issue labelled [`good first issue`](https://github.com/cryptuon/blockchain-compression/issues?q=is%3Aopen+label%3A%22good+first+issue%22)
or browse the [roadmap board](https://github.com/orgs/cryptuon/projects/1) to join them.

[![Contributors](https://contrib.rocks/image?repo=cryptuon/blockchain-compression)](https://github.com/cryptuon/blockchain-compression/graphs/contributors)

See the [org-wide contributors wall](https://github.com/cryptuon/.github/blob/main/CONTRIBUTORS.md).

## License

MIT

---

## Part of Cryptuon Research

`blockchain-compression` is one of [20 open-source blockchain-infrastructure projects](https://www.cryptuon.com/projects) from **[Cryptuon Research](https://www.cryptuon.com)**: blockchain theory, shipped as protocols.

**Related projects:** [commit-reveal](https://commit-reveal.cryptuon.com/) · [SolanaVault](https://solanavault.cryptuon.com/) · [Zig-EVM](https://zig-evm.cryptuon.com/)

Docs: [docs.cryptuon.com/blockchain-compression](https://docs.cryptuon.com/blockchain-compression/) · Contact: [contact@cryptuon.com](mailto:contact@cryptuon.com)

## Works with

- [Yellowstone](https://github.com/rpcpool/yellowstone-grpc) (Solana gRPC streaming)

