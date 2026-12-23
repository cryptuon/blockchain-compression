//! Byte-exact roundtrip checks for codecs with known problems.
//!
//! These tests describe the behaviour a lossless codec must have. They are
//! ignored while the linked issue is open; run them with
//! `cargo test --features zstd -- --include-ignored`.

#![cfg(feature = "deflate")]

use blockchain_compression::algorithms::PracticalMaxCompression;
use blockchain_compression::core::traits::CompressionStrategy;

fn mixed_input() -> Vec<u8> {
    let mut data = Vec::new();
    for i in 0..64u32 {
        // Bytes that collide with the pattern engine's markers (0xFC-0xFE).
        data.extend_from_slice(&[0xFC, 0xFD, 0xFE, i as u8]);
        // A 32-byte "pubkey" that repeats, plus one that does not.
        data.extend_from_slice(&[0x5A; 32]);
        data.extend_from_slice(&[(i * 7) as u8; 32]);
        data.extend_from_slice(&(u64::from(i) * 1_234_567).to_le_bytes());
    }
    data
}

#[test]
#[ignore = "PracticalMaxCompression is not lossless yet: https://github.com/cryptuon/blockchain-compression/issues/5"]
fn practical_max_roundtrip_is_exact() {
    let input = mixed_input();
    let mut compressor = PracticalMaxCompression::new();
    let compressed = compressor.compress(&input).expect("compress");
    let decompressed = compressor.decompress(&compressed).expect("decompress");
    assert_eq!(
        input, decompressed,
        "decompressed bytes must equal the input"
    );
}
