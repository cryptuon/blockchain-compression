# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- `measure_dir` example for measuring the compression ratio on your own data (#36).
- CI on GitHub Actions.
- `SolanaCompressor::with_level`, `with_dictionary` and `without_dictionary` constructors (#26).

### Changed

- The "up to 60:1" ratio claim is withdrawn; the README reports measured ratios
  on synthetic Solana-shaped data and flags the experimental types that are not lossless.

### Fixed

- Multi-pass compression evaluates each improvement against the current accepted buffer instead of a prior pass ratio (#66).
- `measure_dir` now escapes filenames so tabs and newlines preserve the TSV layout and distinct non-UTF-8 Unix names stay distinguishable (#64).
- Examples report throughput in the correct units, and the random-data case is random.
- Tests that could not pass.
- `SolanaCompressor` without a dictionary decodes frames larger than 1 MiB, up to the
  configured decompression cap.

## [0.1.0] - 2026-04-08

Published to crates.io as `blockchain-compression` 0.1.0. There is no git tag for this version.

### Added

- Lossless compression for Solana blockchain data built on Zstandard, with a
  built-in dictionary and Solana presets (`SolanaCompressor`).
- Experimental pattern engine, multi-pass and "practical max" algorithms.
- Trait-based API, integration tests and examples.

[Unreleased]: https://github.com/cryptuon/blockchain-compression/commits/main
