# Examples

The `examples/` directory contains four runnable examples. Run them with:

```bash
cargo run --example <name> --features zstd
```

## basic_usage

Demonstrates the core compress/decompress workflow and preset comparison.

```bash
cargo run --example basic_usage --features zstd
```

**What it covers:**

- Creating a `SolanaCompressor` with a preset
- Compressing and decompressing data
- Verifying data integrity
- Comparing compression ratios across presets
- Working with realistic Solana transaction patterns

```rust
use blockchain_compression::presets::solana::{SolanaCompressor, SolanaPreset};
use blockchain_compression::core::traits::CompressionStrategy;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut compressor = SolanaCompressor::new(SolanaPreset::Transactions);

    // Simulate Solana transaction data
    let mut data = Vec::new();
    for _ in 0..20 {
        data.extend_from_slice(
            "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA".as_bytes(),
        );
        data.extend_from_slice(
            "11111111111111111111111111111112".as_bytes(),
        );
    }

    let compressed = compressor.compress(&data)?;
    let decompressed = compressor.decompress(&compressed)?;
    assert_eq!(data, decompressed);

    println!(
        "{} bytes -> {} bytes ({:.1}:1)",
        data.len(),
        compressed.len(),
        data.len() as f64 / compressed.len() as f64
    );

    Ok(())
}
```

## performance_benchmark

Measures compression throughput, decompression speed, and how ratios scale with input size.

```bash
cargo run --example performance_benchmark --features zstd
```

**What it covers:**

- Throughput benchmarking (MB/s for compress and decompress)
- Size scaling -- how compression ratio changes with input size
- Real-world blockchain data patterns

## solanavault_integration

Shows how to use `blockchain-compression` through the `BlockchainCompressionAdapter` pattern for integration with external vault systems.

```bash
cargo run --example solanavault_integration --features zstd
```

!!! note
    This example demonstrates the adapter pattern but requires the `vault-core` crate for full compilation. It serves as a reference for integration architecture.

## measure_dir

Measures every preset, and plain zstd at the same level, on a directory of your own files.

```bash
cargo run --release --example measure_dir --features zstd -- path/to/your/sample
```

**What it covers:**

- One TSV row per file and codec: bytes, level, compressed size, ratio, compress and decompress throughput
- A roundtrip check on every row, so the run exits non-zero if a file does not decompress to its original bytes

## Archive a Yellowstone gRPC block stream

Use a provider that allows unfiltered block subscriptions. Set `ENDPOINT` to
its HTTPS gRPC URL and `X_TOKEN` to its token, then run this from the repo root.

```bash
cargo run --release --example yellowstone_archive --features yellowstone -- \
  --endpoint "$ENDPOINT" --x-token "$X_TOKEN" --preset mixed --out blocks.bin
```

For a local validator, load the [Yellowstone Geyser plugin](https://github.com/rpcpool/yellowstone-grpc)
with `--geyser-plugin-config /path/to/config.json`. With its gRPC listener on
`127.0.0.1:10000`, block subscriptions enabled and authentication disabled, run

```bash
cargo run --release --example yellowstone_archive --features yellowstone -- \
  --endpoint http://127.0.0.1:10000 --preset fast --verify-every 10 --out local.bin
```

The example requests finalized blocks with transactions, excluding account
updates and entries. Choose `mixed` (default), `fast`, `max`, `transactions`,
`accounts` or `instructions`. Every 100th block by default is decompressed
and compared byte for byte before writing. Set `--verify-every 1` to check all blocks.

Each TSV row reports totals for this run, the ratio of raw to compressed
payload bytes and mean compression time in milliseconds per block.
Each frame starts with a little-endian `u32` compressed byte count (excluded
from totals). Read that many bytes, decompress with `SolanaCompressor` and
decode the result as a protobuf `SubscribeUpdateBlock`.

Stop with Ctrl-C. The file grows until stopped. Restarting appends the live
stream without replay or deduplication. Check for an incomplete last frame
after an interruption before reusing the file.

## Running All Examples

```bash
cargo run --example basic_usage --features zstd
cargo run --example performance_benchmark --features zstd
```

## Running Benchmarks

For formal benchmarks using Criterion:

```bash
cargo bench --features zstd
```
