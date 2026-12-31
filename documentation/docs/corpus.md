# Corpus

The corpus is a sample of real Solana blocks for measuring compression ratios. Test data written by hand compresses much better than real blocks, so ratios from it say little about real use.

!!! warning "Not available yet"

    `scripts/fetch_corpus.sh` and `benches/corpus-slots.txt` are planned in [#27](https://github.com/cryptuon/blockchain-compression/issues/27). This page describes the interface from that issue. The commands work once the script is merged.

## Where the data comes from

The script downloads finalized blocks of Solana mainnet through JSON-RPC:

1. For a slot range, `getBlocks` lists the slots that produced a block, so skipped slots are not requested.
2. `getBlock` downloads each block with full transaction details in base64, without rewards.

It needs `bash`, `curl` and `jq`, and tries again when the provider answers with HTTP 429 (too many requests).

## Fetch a range of slots

```sh
./scripts/fetch_corpus.sh --start 459653000 --count 20
```

## Fetch the reference sample

Everyone who uses the reference list requests the same blocks:

```sh
./scripts/fetch_corpus.sh --slots benches/corpus-slots.txt
```

The file has one slot per line. Use `--slots` instead of `--start` and `--count`.

## Options

| Option | Default | Meaning |
|---|---|---|
| `--rpc <url>` | `https://api.mainnet-beta.solana.com` | RPC provider |
| `--start <slot>` | — | First slot of a range |
| `--count <n>` | — | Size of the range |
| `--slots <file>` | — | File with one slot per line |
| `--out <dir>` | `corpus/` | Output directory |

To use another provider and directory:

```sh
./scripts/fetch_corpus.sh --rpc https://rpc.example.com --start 459653000 --count 20 --out /tmp/corpus
```

## Use slots after Alpenglow

Alpenglow was activated on mainnet on 21 October 2026. Since then, votes are no longer transactions inside blocks, so blocks have different content. Use slots from **459653000** on. Label older samples as **pre-Alpenglow** and do not mix the two in one measurement.

## Output

Each block is the raw RPC response in `<out>/blocks/<slot>.json`. `<out>/MANIFEST.tsv` has one line per block, with six columns separated by tabs:

| Column | Meaning |
|---|---|
| `slot` | Slot number |
| `blockhash` | Hash of the block |
| `tx_count` | Number of transactions |
| `bytes` | Size of the block file |
| `sha256` | Checksum of the block file |
| `rpc_host` | Host of the RPC provider |

### Checksums depend on the provider

`sha256` covers the bytes of the JSON file, not the content of the block. Two providers can format the same block differently, for example with another order of fields, and then the checksums differ. Compare checksums only between files from the same `rpc_host`. To check that two files hold the same block, compare `blockhash`.

## What to commit

Commit the slot list `benches/corpus-slots.txt`. Keep the downloaded blocks out of Git; `corpus/` belongs in `.gitignore`.
