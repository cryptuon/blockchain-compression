# AGENTS.md

Notes for coding agents (and humans) working on blockchain-compression, a Rust library for lossless compression of Solana blockchain data with Zstandard presets.

## Commands

These match `.github/workflows/ci.yml`.

```sh
cargo test --features zstd                      # main test run (SolanaCompressor needs zstd)
cargo test --all-features                       # all backends
cargo check                                     # default features (deflate only)
cargo check --no-default-features               # no backend
cargo check --no-default-features --features lz4
cargo build --examples --features zstd
cargo clippy --all-targets --all-features       # informational for now; see the clippy issue
cargo test --features zstd -- --include-ignored # also runs known-failing regression tests
```

Edition 2021, stable Rust. No network access is needed for tests.

## Layout

- `src/lib.rs`: crate docs and re-exports.
- `src/core/traits.rs`: `CompressionStrategy` and related traits, `CompressionError`, `CompressionStats`.
- `src/core/pattern_engine.rs`: `PatternEngine`. Experimental, **not lossless** (issue #5).
- `src/presets/solana.rs`: `SolanaCompressor` and `SolanaPreset`. zstd plus a built-in dictionary. This is the supported, lossless path.
- `src/algorithms/`: `PracticalMaxCompression` (not lossless, #5), `MultiPassCompressor` (no decompressor), `EnhancedCTW` (DEFLATE wrapper today).
- `tests/`: integration tests. `roundtrip_regressions.rs` holds ignored tests for known bugs.
- `examples/`: `basic_usage`, `performance_benchmark` (synthetic data only), `solanavault_integration`.
- `docs/API.md`: in-repo API notes. `documentation/`: the mkdocs site published at https://docs.cryptuon.com/blockchain-compression/.

## Conventions

- `SolanaCompressor` must stay byte-exact lossless. Any change to it needs a roundtrip test that compares bytes with `assert_eq!`, not lengths.
- Backend-specific code and tests are gated with `#[cfg(feature = "zstd" | "deflate" | "lz4")]`.
- Errors go through `CompressionError` (`thiserror`). No `unwrap()` in library code.
- Changing the dictionary or the output format breaks existing archives. Treat it as a breaking change and say so in the PR (see #9).
- Keep GitHub Actions pinned by commit SHA, as in the existing workflow.

## Do not touch

- Compression-ratio or throughput figures in `README.md`, `ROADMAP.md` or `documentation/`. Do not add numbers without a reproducible benchmark in the repo (#7).
- The built-in dictionary bytes in `src/presets/solana.rs`, unless the issue is about the dictionary (#8). Changing them changes the output format.
- `Cargo.lock` beyond what your change needs. Version numbers and publishing (`cargo publish`) are maintainer-only.

## Picking work

- Look for issues labelled [`agent-ready`](https://github.com/cryptuon/blockchain-compression/issues?q=is%3Aissue+is%3Aopen+label%3Aagent-ready): they name the files involved and list "Done when" criteria.
- All open work is on the roadmap board: https://github.com/orgs/cryptuon/projects/1
- Comment on the issue to claim it, keep the PR to one issue, and link it with `Fixes #N`.
- See `CONTRIBUTING.md` for the PR flow.
