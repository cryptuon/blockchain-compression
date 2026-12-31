//! Measures every preset, and plain zstd at the same level, on a directory of your own files.
//!
//! Prints one TSV row per file and codec and exits non-zero if any roundtrip fails.

use blockchain_compression::core::traits::CompressionStrategy;
use blockchain_compression::presets::solana::{SolanaCompressor, SolanaPreset};
use std::ffi::OsStr;
use std::fmt::Write as _;
use std::fs;
use std::io::{self, Write};
use std::path::Path;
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
    let Some(dir) = std::env::args_os().nth(1) else {
        eprintln!("usage: measure_dir <directory>");
        std::process::exit(2);
    };

    measure_dir(Path::new(&dir), &mut io::stdout().lock())
}

fn measure_dir(dir: &Path, out: &mut impl Write) -> Result<(), Box<dyn std::error::Error>> {
    let mut entries: Vec<_> = fs::read_dir(dir)?.collect::<Result<_, _>>()?;
    entries.sort_by_key(|entry| entry.file_name());

    writeln!(
        out,
        "file\tbytes\tcodec\tlevel\tcompressed_bytes\tratio\tcompress_MiB_s\tdecompress_MiB_s"
    )?;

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
        let file = escape_filename(&entry.file_name());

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
            writeln!(
                out,
                "{}",
                format_row(
                    &file,
                    data.len(),
                    &codec,
                    level,
                    compressed.len(),
                    compress_secs,
                    decompress_secs,
                )
            )?;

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
            writeln!(
                out,
                "{}",
                format_row(
                    &file,
                    data.len(),
                    "zstd",
                    level,
                    plain.len(),
                    compress_secs,
                    decompress_secs,
                )
            )?;
        }
    }

    Ok(())
}

// Preserve valid UTF-8 and escape only bytes that would make the field ambiguous.
fn escape_filename(name: &OsStr) -> String {
    let mut escaped = String::new();
    for chunk in name.as_encoded_bytes().utf8_chunks() {
        for ch in chunk.valid().chars() {
            match ch {
                '\\' => escaped.push_str("\\\\"),
                '\t' => escaped.push_str("\\t"),
                '\r' => escaped.push_str("\\r"),
                '\n' => escaped.push_str("\\n"),
                _ => escaped.push(ch),
            }
        }
        for byte in chunk.invalid() {
            write!(escaped, "\\x{byte:02X}").expect("writing to String cannot fail");
        }
    }
    escaped
}

fn format_row(
    file: &str,
    bytes: usize,
    codec: &str,
    level: i32,
    compressed_bytes: usize,
    compress_secs: f64,
    decompress_secs: f64,
) -> String {
    let mib = bytes as f64 / (1024.0 * 1024.0);
    format!(
        "{file}\t{bytes}\t{codec}\t{level}\t{compressed_bytes}\t{:.2}\t{:.1}\t{:.1}",
        bytes as f64 / compressed_bytes as f64,
        mib / compress_secs,
        mib / decompress_secs,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escape_readable_names_and_delimiters() {
        assert_eq!(
            escape_filename(OsStr::new("ordinary-é.json")),
            "ordinary-é.json"
        );
        assert_eq!(
            escape_filename(OsStr::new("a\tb\rc\nd\\e")),
            r"a\tb\rc\nd\\e"
        );
        assert_ne!(
            escape_filename(OsStr::new("a\tb")),
            escape_filename(OsStr::new(r"a\tb"))
        );
    }

    #[cfg(unix)]
    #[test]
    fn measure_unusual_filenames_in_non_utf8_directory() {
        use std::collections::BTreeMap;
        use std::os::unix::ffi::OsStrExt;

        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path().join(OsStr::from_bytes(b"dir-\xff"));
        fs::create_dir(&dir).unwrap();
        let names = [
            (b"ordinary.json".as_slice(), "ordinary.json"),
            ("é.json".as_bytes(), "é.json"),
            (b"tab\trow", r"tab\trow"),
            (b"line\ncr\r", r"line\ncr\r"),
            (br"tab\trow", r"tab\\trow"),
            (b"invalid-\xff", r"invalid-\xFF"),
            (b"invalid-\xfe", r"invalid-\xFE"),
            ("invalid-�".as_bytes(), "invalid-�"),
        ];
        for (name, _) in names {
            fs::write(dir.join(OsStr::from_bytes(name)), b"sample data").unwrap();
        }
        fs::write(dir.join("empty"), []).unwrap();
        fs::create_dir(dir.join("subdir")).unwrap();

        let mut out = Vec::new();
        measure_dir(&dir, &mut out).unwrap();
        let report = String::from_utf8(out).unwrap();
        let mut rows = report.lines();
        assert_eq!(rows.next().unwrap().split('\t').count(), 8);
        let mut counts = BTreeMap::new();
        for row in rows {
            let fields: Vec<_> = row.split('\t').collect();
            assert_eq!(fields.len(), 8, "{row}");
            *counts.entry(fields[0]).or_insert(0) += 1;
        }
        assert_eq!(counts.len(), names.len());
        for (_, expected) in names {
            assert_eq!(counts.get(expected), Some(&(PRESETS.len() * 2)));
        }
    }
}
