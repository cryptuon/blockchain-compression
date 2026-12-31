//! Configuration validation for PatternEngine.

use blockchain_compression::core::pattern_engine::{
    CompressionBackend, FixedPatternConfig, PatternConfig, PatternEngine,
};
use blockchain_compression::CompressionError;
use std::sync::mpsc;
use std::time::Duration;

fn config_with_fixed_size(size: usize) -> PatternConfig {
    PatternConfig {
        fixed_patterns: vec![FixedPatternConfig {
            name: "fixed".to_string(),
            size,
            marker: 0xFF,
            max_count: 10,
            skip_zeros: false,
            description: "fixed pattern".to_string(),
        }],
        variable_patterns: vec![],
        max_patterns: 100,
        min_usage_threshold: 1,
        auto_optimize: false,
        backend: CompressionBackend::None,
    }
}

#[test]
fn zero_size_fixed_pattern_is_rejected_at_configuration() {
    let config = config_with_fixed_size(0);
    assert!(matches!(
        config.validate(),
        Err(CompressionError::Configuration { .. })
    ));
    assert!(matches!(
        PatternEngine::try_new(config),
        Err(CompressionError::Configuration { .. })
    ));

    assert!(config_with_fixed_size(4).validate().is_ok());
    assert!(PatternEngine::try_new(config_with_fixed_size(4)).is_ok());
}

#[test]
fn compress_with_zero_size_fixed_pattern_terminates_with_error() {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let mut engine = PatternEngine::new(config_with_fixed_size(0));
        let _ = tx.send(engine.compress(&[1, 2, 3, 4]));
    });

    let result = rx
        .recv_timeout(Duration::from_secs(10))
        .expect("compress did not terminate");
    assert!(matches!(result, Err(CompressionError::Configuration { .. })));
}
