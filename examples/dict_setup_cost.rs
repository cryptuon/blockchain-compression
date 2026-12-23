//! Steady-state throughput on synthetic inputs, excluding compressor construction.
//! Run with cargo run --release --example dict_setup_cost --features zstd

use blockchain_compression::core::traits::CompressionStrategy;
use blockchain_compression::presets::solana::{SolanaCompressor, SolanaPreset};
use rand::{rngs::StdRng, RngCore, SeedableRng};
use std::hint::black_box;
use std::time::{Duration, Instant};

fn mib_per_second(size: usize, mut operation: impl FnMut() -> Vec<u8>) -> f64 {
    let start = Instant::now();
    let mut calls = 0_u64;
    while start.elapsed() < Duration::from_secs(1) {
        black_box(operation());
        calls += 1;
    }
    calls as f64 * size as f64 / 1048576.0 / start.elapsed().as_secs_f64()
}

fn main() {
    let mut compressor = SolanaCompressor::new(SolanaPreset::Transactions);
    let mut input = [0; 65536];
    StdRng::seed_from_u64(25).fill_bytes(&mut input);
    let program = b"TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA";
    for chunk in input.chunks_mut(256) {
        chunk[..program.len()].copy_from_slice(program);
    }

    println!("Bytes  Compress  Decompress (MiB/s of original data)");
    for size in [256, 1024, 65536] {
        let data = &input[..size];
        let frame = compressor.compress(data).expect("compress");
        assert_eq!(compressor.decompress(&frame).expect("decompress"), data);
        let encode = mib_per_second(size, || compressor.compress(data).expect("compress"));
        let decode = mib_per_second(size, || compressor.decompress(&frame).expect("decompress"));
        println!("{size:5}  {encode:8.2}  {decode:10.2}");
    }
}
