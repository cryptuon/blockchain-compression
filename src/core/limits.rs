//! Limits applied when decoding untrusted input.

use super::traits::CompressionError;
use std::io::Read;

/// Default upper bound on decompressed output (64 MiB).
pub const DEFAULT_MAX_DECOMPRESSED_SIZE: usize = 64 * 1024 * 1024;

/// Read `reader` to the end, failing if it yields more than `limit` bytes.
pub(crate) fn read_to_end_limited<R: Read>(
    reader: R,
    limit: usize,
) -> Result<Vec<u8>, CompressionError> {
    let mut out = Vec::new();
    reader
        .take((limit as u64).saturating_add(1))
        .read_to_end(&mut out)?;
    check_limit(out.len(), limit)?;
    Ok(out)
}

/// Fail if `size` exceeds `limit`.
pub(crate) fn check_limit(size: usize, limit: usize) -> Result<(), CompressionError> {
    if size > limit {
        return Err(CompressionError::Internal {
            message: format!("decompressed output exceeds the {limit}-byte limit"),
        });
    }
    Ok(())
}
