//! Append finalized Yellowstone blocks to a length-prefixed archive.
use blockchain_compression::core::traits::CompressionStrategy;
use blockchain_compression::presets::solana::{SolanaCompressor, SolanaPreset};
use clap::Parser;
use futures::{SinkExt, StreamExt};
use std::{
    error::Error,
    fs::OpenOptions,
    io::Write,
    num::NonZeroU64,
    path::PathBuf,
    time::{Duration, Instant},
};
use tonic::transport::ClientTlsConfig;
use yellowstone_grpc_client::GeyserGrpcClient;
use yellowstone_grpc_proto::{
    prelude::{
        subscribe_update::UpdateOneof, CommitmentLevel, SubscribeRequest,
        SubscribeRequestFilterBlocks, SubscribeRequestPing, SubscribeUpdateBlock,
    },
    prost::Message,
};

#[derive(Parser)]
struct Options {
    #[arg(long)]
    endpoint: String,
    #[arg(long)]
    x_token: Option<String>,
    #[arg(long, default_value = "mixed", value_parser = parse_preset)]
    preset: SolanaPreset,
    #[arg(long)]
    out: PathBuf,
    #[arg(long, default_value = "100")]
    verify_every: NonZeroU64,
}

fn parse_preset(name: &str) -> Result<SolanaPreset, String> {
    match name.to_ascii_lowercase().as_str() {
        "mixed" => Ok(SolanaPreset::Mixed),
        "transactions" => Ok(SolanaPreset::Transactions),
        "accounts" => Ok(SolanaPreset::Accounts),
        "instructions" => Ok(SolanaPreset::Instructions),
        "fast" | "fastcompression" => Ok(SolanaPreset::FastCompression),
        "max" | "maxcompression" => Ok(SolanaPreset::MaxCompression),
        _ => Err(format!("unknown preset {name}")),
    }
}

fn append_block(
    out: &mut impl Write,
    compressor: &mut SolanaCompressor,
    block: SubscribeUpdateBlock,
    verify_every: NonZeroU64,
) -> Result<Duration, Box<dyn Error>> {
    let raw = block.encode_to_vec();
    let start = Instant::now();
    let compressed = compressor.compress(&raw)?;
    let elapsed = start.elapsed();
    if compressor
        .stats()
        .compressions
        .is_multiple_of(verify_every.get())
        && compressor.decompress(&compressed)? != raw
    {
        return Err(format!("roundtrip failed at slot {}", block.slot).into());
    }
    out.write_all(&u32::try_from(compressed.len())?.to_le_bytes())?;
    out.write_all(&compressed)?;
    Ok(elapsed)
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let opts = Options::parse();
    let mut builder = GeyserGrpcClient::build_from_shared(opts.endpoint.clone())?
        .x_token(opts.x_token)?
        .max_decoding_message_size(64 * 1024 * 1024);
    if opts.endpoint.starts_with("https://") {
        builder = builder.tls_config(ClientTlsConfig::new().with_native_roots())?;
    }
    let mut client = builder.connect().await?;
    let filter = SubscribeRequestFilterBlocks {
        include_transactions: Some(true),
        include_accounts: Some(false),
        include_entries: Some(false),
        ..Default::default()
    };
    let request = SubscribeRequest {
        blocks: [("archive".into(), filter)].into(),
        commitment: Some(CommitmentLevel::Finalized.into()),
        ..Default::default()
    };
    let (mut sink, mut stream) = client.subscribe_with_request(Some(request)).await?;
    let mut out = OpenOptions::new()
        .create(true)
        .append(true)
        .open(opts.out)?;
    let mut compressor = SolanaCompressor::new(opts.preset);
    let mut elapsed = Duration::ZERO;
    println!("blocks\traw_bytes\tcompressed_bytes\tratio\tcompress_ms_per_block");
    while let Some(update) = stream.next().await {
        match update?.update_oneof {
            Some(UpdateOneof::Block(block)) => {
                elapsed += append_block(&mut out, &mut compressor, block, opts.verify_every)?;
                let stats = compressor.stats();
                let blocks = stats.compressions;
                let raw = stats.total_input_bytes;
                let compressed = stats.total_output_bytes;
                println!(
                    "{blocks}\t{raw}\t{compressed}\t{:.2}\t{:.3}",
                    raw as f64 / compressed as f64,
                    elapsed.as_secs_f64() * 1000.0 / blocks as f64
                );
            }
            Some(UpdateOneof::Ping(_)) => {
                sink.send(SubscribeRequest {
                    ping: Some(SubscribeRequestPing { id: 1 }),
                    ..Default::default()
                })
                .await?;
            }
            _ => {}
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn appends_independently_decodable_blocks() -> Result<(), Box<dyn std::error::Error>> {
        let mut compressor = SolanaCompressor::new(SolanaPreset::Mixed);
        let mut archive = Vec::new();
        let mut raw_bytes = 0;
        for slot in 1..=3 {
            let block = SubscribeUpdateBlock {
                slot,
                ..Default::default()
            };
            raw_bytes += block.encoded_len() as u64;
            append_block(
                &mut archive,
                &mut compressor,
                block,
                NonZeroU64::new(2).unwrap(),
            )?;
        }
        let totals = compressor.stats();
        assert_eq!(totals.compressions, 3);
        assert_eq!(totals.total_input_bytes, raw_bytes);
        assert_eq!(totals.total_output_bytes + 3 * 4, archive.len() as u64);
        let mut rest = archive.as_slice();
        for slot in 1..=3 {
            let len = u32::from_le_bytes(rest[..4].try_into()?) as usize;
            let (frame, next) = rest[4..].split_at(len);
            assert_eq!(
                compressor.decompress(frame)?,
                SubscribeUpdateBlock {
                    slot,
                    ..Default::default()
                }
                .encode_to_vec()
            );
            rest = next;
        }
        assert!(rest.is_empty());
        Ok(())
    }

    #[test]
    fn local_endpoint_needs_no_token() {
        let args = [
            "archive",
            "--endpoint",
            "http://localhost:10000",
            "--out",
            "blocks.bin",
        ];
        let opts = Options::try_parse_from(args).unwrap();
        assert!(opts.x_token.is_none());
        assert!(Options::try_parse_from(args.into_iter().chain(["--verify-every", "0"])).is_err());
    }
}
