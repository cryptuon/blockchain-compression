//! Decompression must stop at a configurable output limit.

use blockchain_compression::core::pattern_engine::{
    CompressionBackend, PatternConfig, PatternEngine,
};
use blockchain_compression::{CompressionStrategy, EnhancedCTW};

const MIB: usize = 1024 * 1024;
/// One byte past the default limit (64 MiB).
const OVER_DEFAULT: usize = 64 * MIB + 1;

fn engine(backend: CompressionBackend) -> PatternEngine {
    PatternEngine::new(PatternConfig {
        fixed_patterns: vec![],
        variable_patterns: vec![],
        max_patterns: 0,
        min_usage_threshold: 1,
        auto_optimize: false,
        backend,
    })
}

#[cfg(feature = "zstd")]
mod solana {
    use super::*;
    use blockchain_compression::presets::solana::{
        SolanaPreset, DEFAULT_MAX_DECOMPRESSED_SIZE,
    };
    use blockchain_compression::SolanaCompressor;

    #[test]
    fn default_limit_rejects_oversized_output() {
        let mut compressor = SolanaCompressor::new(SolanaPreset::FastCompression);
        let compressed = compressor.compress(&vec![0u8; OVER_DEFAULT]).unwrap();
        assert!(compressor.decompress(&compressed).is_err());
    }

    #[test]
    fn configured_limit_is_enforced() {
        let mut compressor = SolanaCompressor::new(SolanaPreset::FastCompression);
        assert_eq!(compressor.max_decompressed_size(), DEFAULT_MAX_DECOMPRESSED_SIZE);
        let data = vec![7u8; 2 * MIB];
        let compressed = compressor.compress(&data).unwrap();

        let limited = SolanaCompressor::new(SolanaPreset::FastCompression)
            .with_max_decompressed_size(MIB);
        assert!(limited.decompress(&compressed).is_err());

        let exact = SolanaCompressor::new(SolanaPreset::FastCompression)
            .with_max_decompressed_size(data.len());
        assert_eq!(exact.decompress(&compressed).unwrap(), data);
    }
}

#[cfg(feature = "deflate")]
mod deflate {
    use super::*;

    #[test]
    fn pattern_engine_default_limit_rejects_oversized_output() {
        let mut e = engine(CompressionBackend::Deflate { level: 1 });
        let compressed = e.compress(&vec![0u8; OVER_DEFAULT]).unwrap();
        assert!(e.decompress(&compressed).is_err());
    }

    #[test]
    fn pattern_engine_configured_limit_is_enforced() {
        let data = vec![7u8; 2 * MIB];
        let mut e = engine(CompressionBackend::Deflate { level: 1 });
        let compressed = e.compress(&data).unwrap();
        let e = e.with_max_decompressed_size(MIB);
        assert_eq!(e.max_decompressed_size(), MIB);
        assert!(e.decompress(&compressed).is_err());
        let e = e.with_max_decompressed_size(data.len());
        assert_eq!(e.decompress(&compressed).unwrap(), data);
    }

    #[test]
    fn enhanced_ctw_default_limit_rejects_oversized_output() {
        let mut ctw = EnhancedCTW::new();
        let compressed = ctw.compress(&vec![0u8; OVER_DEFAULT]).unwrap();
        assert!(ctw.decompress(&compressed).is_err());
    }

    #[test]
    fn enhanced_ctw_configured_limit_is_enforced() {
        let data = vec![7u8; 2 * MIB];
        let mut ctw = EnhancedCTW::new();
        let compressed = ctw.compress(&data).unwrap();
        let ctw = ctw.with_max_decompressed_size(MIB);
        assert_eq!(ctw.max_decompressed_size(), MIB);
        assert!(ctw.decompress(&compressed).is_err());
        let ctw = ctw.with_max_decompressed_size(data.len());
        assert_eq!(ctw.decompress(&compressed).unwrap(), data);
    }
}

#[cfg(feature = "lz4")]
mod lz4 {
    use super::*;

    #[test]
    fn pattern_engine_rejects_size_prefix_over_limit() {
        let data = vec![7u8; 2 * MIB];
        let mut e = engine(CompressionBackend::Lz4 { acceleration: 1 });
        let compressed = e.compress(&data).unwrap();
        let e = e.with_max_decompressed_size(MIB);
        assert!(e.decompress(&compressed).is_err());
        let e = e.with_max_decompressed_size(data.len());
        assert_eq!(e.decompress(&compressed).unwrap(), data);
    }
}
