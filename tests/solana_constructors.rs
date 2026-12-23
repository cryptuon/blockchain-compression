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

#[cfg(feature = "zstd")]
#[test]
fn decompress_rejects_output_over_the_limit() {
    let mut compressor = SolanaCompressor::without_dictionary(SolanaPreset::Mixed);
    let data = vec![7u8; 2 * 1024 * 1024];
    let compressed = compressor.compress(&data).unwrap();
    let limited = SolanaCompressor::without_dictionary(SolanaPreset::Mixed)
        .with_max_decompressed_size(1024 * 1024);
    assert!(limited.decompress(&compressed).is_err());
    let roomy = SolanaCompressor::without_dictionary(SolanaPreset::Mixed)
        .with_max_decompressed_size(data.len());
    assert_eq!(roomy.decompress(&compressed).unwrap(), data);
}
