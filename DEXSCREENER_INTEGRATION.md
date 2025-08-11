# DexScreener API Integration Guide

## Overview

This project integrates with the DexScreener API to dynamically fetch trading pair information and automatically generate MintConfig configurations, eliminating the need to manually maintain token pool lists in configuration files.

## Features

### 1. Dynamic Configuration Generation
- Read trading pair lists from `all_pairs.json` file
- Query trading pair price changes and volume through DexScreener API
- Filter trading pairs based on specified criteria
- Automatically fetch all liquidity pools for qualifying tokens
- Generate complete MintConfig configurations

### 2. Supported DEX Platforms
- **Raydium**: V4 AMM, Constant Product, CLMM
- **Meteora**: DLMM, Dynamic AMM, DAMM V2
- **Pump.fun**: Pump pools
- **Orca**: Whirlpool
- **SolFi**: SolFi pools
- **Vertigo**: Vertigo pools

### 3. Smart Pool Classification
Automatically classify based on `dexId` and `labels` returned by DexScreener:
- `raydium` + `CLMM` → `raydium_clmm_pool_list`
- `raydium` + `CP` → `raydium_cp_pool_list`
- `raydium` (default) → `raydium_pool_list`
- `meteora` + `DLMM` → `meteora_dlmm_pool_list`
- `meteora` + `DYN2` → `meteora_damm_v2_pool_list`
- `meteora` (default) → `meteora_damm_pool_list`
- Other platforms classified by `dexId`

## Usage

### 1. Prepare Configuration File

Create a base configuration file (no need to include `mint_config_list`):

```toml
[bot]
compute_unit_limit = 1400000

[routing]
mint_config_list = []  # Will be dynamically generated

[rpc]
url = "https://api.mainnet-beta.solana.com"

[wallet]
private_key = "$WALLET_PRIVATE_KEY"
```

### 2. Prepare Trading Pairs File

Create an `all_pairs.json` file containing trading pairs to monitor:

```json
[
    "BOSS/SOL",
    "Ani/SOL",
    "BONK/SOL",
    "JUP/SOL",
    "RAY/SOL"
]
```

### 3. Run the Program

#### Basic Usage
```bash
# Use default parameters
cargo run -- --config config.toml

# Specify trading pairs file
cargo run -- --config config.toml --pairs my_pairs.json
```

#### Advanced Usage
```bash
# Custom filtering criteria
cargo run -- \
  --config config.toml \
  --pairs all_pairs.json \
  --min-price-change 50.0 \
  --min-volume 500000.0
```

### 4. Command Line Arguments

| Parameter | Short | Default | Description |
|-----------|-------|---------|-------------|
| `--config` | `-c` | `config.toml` | Configuration file path |
| `--pairs` | `-p` | `all_pairs.json` | Trading pairs file path |
| `--min-price-change` | - | `100.0` | Minimum price change percentage |
| `--min-volume` | - | `1000000.0` | Minimum 24h volume (USD) |

### 5. Environment Variables

If you need to use a proxy to access DexScreener API:

```bash
export https_proxy=http://127.0.0.1:7890
export http_proxy=http://127.0.0.1:7890
export all_proxy=socks5://127.0.0.1:7890
```

Set wallet private key:

```bash
export WALLET_PRIVATE_KEY="your_base58_encoded_private_key"
```

## API Call Flow

1. **Read Trading Pairs List**: Read trading pairs to monitor from `all_pairs.json`
2. **Search Trading Pairs**: Call `/latest/dex/search` API to search for each trading pair
3. **Filter Trading Pairs**: Filter based on price change and volume criteria
4. **Fetch Token Pools**: For qualifying tokens, call `/token-pairs/v1/{chainId}/{tokenAddress}` to get all pools
5. **Generate Configuration**: Classify pool information by DEX type to generate MintConfig

## Filtering Criteria

### Price Change Filtering
- Based on 24-hour price change percentage
- Default value: 100% (i.e., price increase of 100% or more)
- Adjustable via `--min-price-change` parameter

### Volume Filtering
- Based on 24-hour trading volume (USD)
- Default value: $1,000,000
- Adjustable via `--min-volume` parameter

## Testing Features

You can use the standalone test program to verify DexScreener API functionality:

```bash
# Run test program
RUST_LOG=info cargo run --bin test_dexscreener
```

## Important Notes

1. **Network Connection**: Ensure access to DexScreener API (may require proxy)
2. **API Limits**: DexScreener API may have rate limits, the program handles this automatically
3. **Data Real-time**: Configuration is generated at program startup and won't auto-update during runtime
4. **Error Handling**: If a trading pair query fails, the program continues processing other pairs
5. **Log Output**: Use `RUST_LOG=info` to view detailed processing information

## Sample Output

```
2025-08-11T03:52:55.830836Z  INFO solana_onchain_arbitrage_bot::dexscreener: Loading trading pairs from: ./all_pairs.json
2025-08-11T03:52:55.830879Z  INFO solana_onchain_arbitrage_bot::dexscreener: Processing trading pair: BONK/SOL
2025-08-11T03:52:55.960502Z  INFO solana_onchain_arbitrage_bot::dexscreener: Fetching additional pools for token: DezXAZ8z7PnrnRJjz3wXBoRgixCa6xjnB7YaB1pPB263
2025-08-11T03:52:55.960529Z  INFO solana_onchain_arbitrage_bot::dexscreener: Generated MintConfig for token: DezXAZ8z7PnrnRJjz3wXBoRgixCa6xjnB7YaB1pPB263
2025-08-11T03:52:56.648277Z  INFO solana_onchain_arbitrage_bot::config: Configuration loaded successfully with 5 token configurations
```

## Troubleshooting

### Common Issues

1. **Network Connection Error**
   - Check network connection
   - Confirm proxy settings are correct
   - Verify DexScreener API accessibility

2. **No Trading Pairs Found Meeting Criteria**
   - Lower filtering criteria (reduce `min-price-change` and `min-volume`)
   - Check `all_pairs.json` file format
   - Confirm trading pair names are correct

3. **Configuration File Error**
   - Check TOML file format
   - Confirm necessary configuration items exist
   - Verify environment variable settings

### Debug Mode

Use more detailed log levels for debugging:

```bash
RUST_LOG=debug cargo run -- --config config.toml
```