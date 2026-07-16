# Roadmap

`blockchain-compression` is a Rust library for losslessly compressing blockchain
data with Zstandard plus custom dictionaries trained on Solana-specific byte
patterns. This document describes where the project is headed and, most
importantly, the cheapest credible path to a production-grade release.

## Vision

As chains grow, the cost of *storing* and *moving* their history grows with
them. Archival nodes, indexers, RPC providers, and DePIN storage networks all
pay that bill. General-purpose compressors leave ratio on the table because they
don't know that chain data is full of repeated structures — program IDs, public
keys, signatures, common lamport amounts. This library exists to close that gap:
a small, dependency-light crate that turns Solana byte patterns into
dramatically smaller archives without ever risking data integrity.

The measured headline figure is **up to 60:1 on archival workloads with the
`MaxCompression` preset**. Everything else is workload-dependent, and the roadmap
below is oriented around making that honesty verifiable and reproducible.

## Cheapest path to production

**This is a Rust library, not a service.** "Production" here means a *published,
tested, versioned crate* that downstream projects can depend on with
confidence — not a deployed system with servers to pay for.

The cheapest credible path to production is therefore near-zero-cost:

1. **Publish / refresh on crates.io.** A tagged `cargo publish` is the entire
   distribution story. No infrastructure, no hosting bill, no ongoing runtime
   cost. This is the single highest-leverage step.
2. **Make production-viability legible** so integrators can trust the crate.
   In rough priority order:
   - **Cross-workload benchmarks** — publish ratios for transactions, accounts,
     instructions, and mixed data against raw Zstandard, gzip/DEFLATE, and "no
     compression", so the 60:1 headline is understood as one point on a curve.
   - **Dictionary versioning & compatibility** — every compressed blob must
     record which dictionary produced it, with a documented compatibility
     policy so archives stay decompressible across releases.
   - **Streaming API** — chunked compress/decompress for archives too large to
     hold in memory, which is the realistic archival case.
   - **Fuzzing** — `cargo fuzz` on the decompress path; a lossless library's
     worst failure is a corrupt roundtrip, so this is non-negotiable.
   - **Semver discipline** — dictionary and format changes are breaking; treat
     them that way.
   - **Docs** — complete Rustdoc on docs.rs plus the mkdocs guide.
   - **CI** — build + test across the feature matrix (`zstd`, `deflate`, `lz4`)
     on every push.

Total marginal cost of "production" for a library like this is essentially the
crates.io publish plus the engineering time to land the checklist above.

## Why this matters in 2026

Storage and data movement are the unglamorous core of blockchain scaling. The
2026 conversation is dominated by agentic payments, verifiable/on-chain AI, RWA,
parallel EVM, and atomic composability — but every one of those produces *more*
state and *more* history that somebody has to keep. DePIN storage networks and
archival infrastructure are where that cost lands. A dictionary-aware,
lossless, dependency-light compressor is squarely in that lane: cheaper
archives, cheaper backfills, cheaper cold storage.

## Milestones

### Now — `0.1.x` (published, honest, tested)
- [x] Six Solana presets from `FastCompression` to `MaxCompression`
- [x] Zstandard / DEFLATE / LZ4 backends behind feature flags
- [x] 100% lossless roundtrip validation
- [ ] Publish / refresh on crates.io
- [ ] Cross-workload benchmark table checked into the repo
- [ ] CI matrix across feature flags

### Next — `0.2.x` (integration-grade)
- [ ] Streaming compress/decompress API for large archives
- [ ] Explicit dictionary versioning + compatibility policy
- [ ] `cargo fuzz` target on the decompress path
- [ ] Documented semver policy for format/dictionary changes

### Later — `0.3.x+` (breadth)
- [ ] Additional chain dictionaries (e.g. EVM-shaped data) behind feature flags
- [ ] Dictionary-training utilities so integrators can tune to their own data
- [ ] Benchmarks against real archival node snapshots

Ratios are and will remain workload-dependent. The roadmap optimizes for making
that dependence *measurable and documented*, not for inflating a single number.
