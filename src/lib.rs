//! # blockchain-compression
//!
//! Lossless compression of Solana blockchain data, with Zstandard presets for
//! archival and indexing.
//!
//! ## Features
//!
//! - **Solana presets**: [`SolanaCompressor`] wraps Zstandard (requires the `zstd`
//!   feature) and returns the exact input bytes on decompression.
//! - **Multiple backends**: DEFLATE, LZ4 and Zstd behind feature flags.
//! - **Composable**: trait-based architecture for custom compression strategies.
//!
//! Compression ratios are workload-dependent. A reproducible benchmark on real
//! Solana data is tracked in
//! <https://github.com/cryptuon/blockchain-compression/issues/7>.
//!
//! ## Experimental types
//!
//! [`PracticalMaxCompression`], [`core::PatternEngine`], [`MultiPassCompressor`]
//! and [`EnhancedCTW`] are experimental. `PracticalMaxCompression` and
//! `PatternEngine` are **not lossless** today (decompressed bytes can differ
//! from the input, see
//! <https://github.com/cryptuon/blockchain-compression/issues/5>), and
//! `MultiPassCompressor` cannot decompress. Do not use them for data you need back.
//!
//! ## Quick Start
//!
//! ```rust,no_run
//! use blockchain_compression::presets::solana::{SolanaCompressor, SolanaPreset};
//! use blockchain_compression::core::traits::CompressionStrategy;
//!
//! let mut compressor = SolanaCompressor::new(SolanaPreset::Transactions);
//! # let data = b"test";
//! let compressed = compressor.compress(data).unwrap();
//! let decompressed = compressor.decompress(&compressed).unwrap();
//! ```

pub mod algorithms;
pub mod core;
pub mod presets;

// Re-export commonly used items
pub use algorithms::{EnhancedCTW, MultiPassCompressor, PracticalMaxCompression};
pub use core::traits::{
    CompressionError, CompressionMetadata, CompressionStats, CompressionStrategy,
};

// Re-export blockchain presets when available
pub use presets::solana::SolanaCompressor;
