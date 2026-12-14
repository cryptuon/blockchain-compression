//! Measures every preset, and plain zstd at the same level, on a directory of your own files.
//!
//! Prints one TSV row per file and codec and exits non-zero if any roundtrip fails.

use blockchain_compression::core::traits::CompressionStrategy;
use blockchain_compression::presets::solana::{SolanaCompressor, SolanaPreset};
use std::fs;
use std::time::Instant;

const PRESETS: [SolanaPreset; 6] = [
    SolanaPreset::FastCompression,
    SolanaPreset::Transactions,
    SolanaPreset::Instructions,
    SolanaPreset::Accounts,
    SolanaPreset::Mixed,
    SolanaPreset::MaxCompression,
];

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let Some(dir) = std::env::args().nth(1) else {
        eprintln!("usage: measure_dir <directory>");
        std::process::exit(2);
    };

    let mut entries: Vec<_> = fs::read_dir(&dir)?.collect::<Result<_, _>>()?;
    entries.sort_by_key(|entry| entry.file_name());

    println!(
        "file\tbytes\tcodec\tlevel\tcompressed_bytes\tratio\tcompress_MiB_s\tdecompress_MiB_s"
    );

    for entry in entries {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }

        let data = fs::read(&path)?;
        if data.is_empty() {
            eprintln!("skipping empty file {}", path.display());
            continue;
        }
        let file = entry.file_name().to_string_lossy().into_owned();

        for preset in PRESETS {
            let codec = format!("{preset:?}");
            let mut compressor = SolanaCompressor::new(preset);
            let level = compressor.compression_level();

            let start = Instant::now();
            let compressed = compressor.compress(&data)?;
            let compress_secs = start.elapsed().as_secs_f64();

            let start = Instant::now();
            let decompressed = compressor.decompress(&compressed)?;
            let decompress_secs = start.elapsed().as_secs_f64();

            assert_eq!(
                data, decompressed,
                "roundtrip failed for {file} with {codec}"
            );
            print_row(
                &file,
                data.len(),
                &codec,
                level,
                compressed.len(),
                compress_secs,
                decompress_secs,
            );

            let start = Instant::now();
            let plain = zstd::bulk::compress(&data, level)?;
            let compress_secs = start.elapsed().as_secs_f64();

            let start = Instant::now();
            let plain_back = zstd::bulk::decompress(&plain, data.len())?;
            let decompress_secs = start.elapsed().as_secs_f64();

            assert_eq!(
                data, plain_back,
                "roundtrip failed for {file} with zstd at level {level}"
            );
            print_row(
                &file,
                data.len(),
                "zstd",
                level,
                plain.len(),
                compress_secs,
                decompress_secs,
            );
        }
    }

    Ok(())
}

fn print_row(
    file: &str,
    bytes: usize,
    codec: &str,
    level: i32,
    compressed_bytes: usize,
    compress_secs: f64,
    decompress_secs: f64,
) {
    let mib = bytes as f64 / (1024.0 * 1024.0);
    println!(
        "{file}\t{bytes}\t{codec}\t{level}\t{compressed_bytes}\t{:.2}\t{:.1}\t{:.1}",
        bytes as f64 / compressed_bytes as f64,
        mib / compress_secs,
        mib / decompress_secs,
    );
}
