#![cfg(feature = "zstd")]

use blockchain_compression::presets::solana::{SolanaCompressor, SolanaPreset};
use blockchain_compression::{CompressionError, CompressionStrategy};

#[test]
fn custom_level_respects_zstd_range() -> Result<(), CompressionError> {
    let (min, max) = zstd::compression_level_range().into_inner();
    for level in [min, 9, max] {
        let compressor = SolanaCompressor::with_level(SolanaPreset::Mixed, level)?;
        assert_eq!(compressor.compression_level(), level);
        assert!(compressor.metadata().memory_usage > 0);
    }
    for level in [min - 1, max + 1] {
        assert!(matches!(
            SolanaCompressor::with_level(SolanaPreset::Mixed, level),
            Err(CompressionError::Configuration { .. })
        ));
    }
    Ok(())
}

#[test]
fn plain_zstd_roundtrips_four_mib() -> Result<(), CompressionError> {
    let mut compressor = SolanaCompressor::without_dictionary(SolanaPreset::Mixed);
    let input = vec![42; 4 * 1024 * 1024];
    let compressed = compressor.compress(&input)?;
    assert_eq!(compressor.decompress(&compressed)?, input);
    assert_eq!(compressed, zstd::bulk::compress(&input, 6).unwrap());
    Ok(())
}

#[test]
fn wrong_raw_dictionary_silently_changes_output() -> Result<(), CompressionError> {
    // Force a dictionary match at an offset also present in the built-in dictionary.
    let dictionary: Vec<u8> = (0..=255).collect();
    let input = dictionary[64..192].to_vec();
    let mut custom = SolanaCompressor::with_dictionary(SolanaPreset::Mixed, dictionary);
    let compressed = custom.compress(&input)?;
    assert_eq!(custom.decompress(&compressed)?, input);

    let builtin = SolanaCompressor::new(SolanaPreset::Mixed);
    assert_ne!(builtin.decompress(&compressed)?, input);
    Ok(())
}

#[test]
fn custom_level_is_used_for_dictionary_compression() -> Result<(), CompressionError> {
    let input: Vec<u8> = (0..64 * 1024u32).map(|i| ((i % 251) ^ (i / 7)) as u8).collect();
    let mut fast = SolanaCompressor::with_level(SolanaPreset::Mixed, 1)?;
    let mut max = SolanaCompressor::with_level(SolanaPreset::Mixed, 19)?;
    let fast_out = fast.compress(&input)?;
    let max_out = max.compress(&input)?;
    assert_ne!(fast_out, max_out);
    assert_eq!(fast.decompress(&fast_out)?, input);
    assert_eq!(max.decompress(&max_out)?, input);
    Ok(())
}

#[test]
fn plain_zstd_respects_the_decompression_cap() -> Result<(), CompressionError> {
    let data = vec![7u8; 2 * 1024 * 1024];
    let compressed = SolanaCompressor::without_dictionary(SolanaPreset::Mixed).compress(&data)?;
    let limited = SolanaCompressor::without_dictionary(SolanaPreset::Mixed)
        .with_max_decompressed_size(1024 * 1024);
    assert!(limited.decompress(&compressed).is_err());
    let exact = SolanaCompressor::without_dictionary(SolanaPreset::Mixed)
        .with_max_decompressed_size(data.len());
    assert_eq!(exact.decompress(&compressed)?, data);
    Ok(())
}
