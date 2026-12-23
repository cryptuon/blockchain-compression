//! Core compression framework
//!
//! This module contains the fundamental traits and types that define the compression
//! framework, including pattern engines and pipeline components.

pub mod pattern_engine;
pub mod traits;

pub use pattern_engine::{PatternConfig, PatternEngine, PatternUsage};
pub use traits::{
    AdaptiveCompressionStrategy, CompressionError, CompressionMetadata, CompressionStats,
    CompressionStrategy, LearningInfo, PatternCompressionStrategy, PatternInfo,
    PipelineCompressionStrategy,
};
