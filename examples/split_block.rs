//! cargo run --example split_block --features zstd -- corpus/ out/

#[path = "common/wire.rs"]
mod wire;

use base64::{engine::general_purpose::STANDARD, Engine};
use serde::Deserialize;
use serde_json::value::RawValue;
use std::fs::{self, File};
use std::io::{self, BufWriter, Write};
use std::path::PathBuf;
use wire::Field;

#[derive(Deserialize)]
struct Response {
    result: Block,
}

#[derive(Deserialize)]
struct Block {
    transactions: Vec<Entry>,
}

#[derive(Deserialize)]
struct Entry {
    transaction: (String, String),
    meta: Box<RawValue>,
}

fn record(out: &mut impl Write, bytes: &[u8]) -> io::Result<()> {
    let size = u32::try_from(bytes.len()).map_err(|_| io::Error::other("record too large"))?;
    out.write_all(&size.to_le_bytes())?;
    out.write_all(bytes)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let [corpus, out]: [PathBuf; 2] = std::env::args_os()
        .skip(1)
        .map(PathBuf::from)
        .collect::<Vec<_>>()
        .try_into()
        .map_err(|_| "usage: split_block <corpus> <out>")?;
    let mut blocks = fs::read_dir(corpus.join("blocks"))?.collect::<Result<Vec<_>, _>>()?;
    blocks.sort_by_key(|entry| entry.file_name());

    fs::create_dir_all(&out)?;
    let create = |name| File::create(out.join(name)).map(|file| (name, BufWriter::new(file)));
    let mut streams = [
        create("transactions.bin")?,
        create("signatures.bin")?,
        create("account_keys.bin")?,
        create("blockhashes.bin")?,
        create("instruction_data.bin")?,
        create("meta.jsonl")?,
    ];
    let [(_, transactions), (_, signatures), (_, keys), (_, hashes), (_, instructions), (_, metadata)] =
        &mut streams;

    for block in blocks {
        let path = block.path();
        if path.extension().is_none_or(|ext| ext != "json") || !path.is_file() {
            continue;
        }
        let json = fs::read(&path)?;
        // Accept both a JSON-RPC envelope and its extracted result.
        let block = serde_json::from_slice::<Response>(&json)
            .map(|r| r.result)
            .or_else(|_| serde_json::from_slice::<Block>(&json))
            .map_err(|e| format!("{}: {e}", path.display()))?;
        for (i, entry) in block.transactions.into_iter().enumerate() {
            let (encoded, encoding) = entry.transaction;
            let context = |e: &str| format!("{} transaction {i}: {e}", path.display());
            if encoding != "base64" {
                return Err(context("expected base64").into());
            }
            let bytes = STANDARD
                .decode(encoded)
                .map_err(|e| context(&e.to_string()))?;
            let fields = wire::parse(&bytes).map_err(context)?;
            record(transactions, &bytes)?;
            for (kind, data) in fields {
                match kind {
                    Field::Signatures => signatures.write_all(data)?,
                    Field::AccountKeys => keys.write_all(data)?,
                    Field::Blockhash => hashes.write_all(data)?,
                    Field::InstructionData => record(instructions, data)?,
                    Field::Other => {}
                }
            }
            // Literal line breaks in valid JSON can only occur outside strings.
            writeln!(metadata, "{}", entry.meta.get().replace(['\r', '\n'], ""))?;
        }
    }
    for (name, mut stream) in streams {
        stream.flush()?;
        println!("{name}\t{} bytes", stream.get_ref().metadata()?.len());
    }
    Ok(())
}
