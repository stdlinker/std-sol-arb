# Solana Arbitrage Bot

A high-performance arbitrage trading bot for the Solana blockchain that identifies and executes profitable trading opportunities across multiple decentralized exchanges (DEXs). Now featuring **dynamic configuration generation** through DexScreener API integration.

## Features

- **🚀 Dynamic Configuration**: Automatically generates trading configurations from DexScreener API based on real-time market data
- **📊 Smart Filtering**: Filters trading pairs by price change and volume criteria to identify high-potential opportunities
- **🔄 Multi-DEX Support**: Supports trading across Raydium, Pump.fun, Meteora, Whirlpool, Solfi, and Vertigo
- **⚡ Real-time Monitoring**: Continuously monitors liquidity pools for arbitrage opportunities
- **🎯 Optimized Execution**: Uses address lookup tables and compute budget optimization for efficient transactions
- **⚙️ Configurable Parameters**: Flexible configuration for trading parameters, RPC endpoints, and filtering criteria
- **🌐 Multi-RPC Support**: Supports multiple RPC endpoints for improved reliability and transaction broadcasting

## Supported DEXs

- Raydium V4 AMM
- Raydium Constant Product (CP)
- Pump.fun
- Meteora DLMM
- Whirlpool
- Raydium CLMM
- Meteora DAMM
- Solfi
- Meteora DAMM V2
- Vertigo

## Prerequisites

- Rust 1.70 or higher
- Solana CLI tools
- A funded Solana wallet

## Installation

1. Clone the repository:
```bash
git clone <repository-url>
cd std-sol-arb
```

2. Build the project:
```bash
cargo build --release
```

## Configuration

### Dynamic Configuration (Recommended)

The bot now supports dynamic configuration generation through DexScreener API integration. This method automatically discovers and configures trading opportunities based on real-time market data.

1. **Create a base configuration file** (e.g., `config.toml`):

```toml
[bot]
compute_unit_limit = 1400000

[routing]
mint_config_list = []  # Will be dynamically generated

[rpc]
url = "https://api.mainnet-beta.solana.com"

[wallet]
private_key = "$WALLET_PRIVATE_KEY"  # Use environment variable
```

2. **Create a trading pairs file** (`all_pairs.json`):

```json
[
    "BONK/SOL",
    "JUP/SOL", 
    "RAY/SOL",
    "BOSS/SOL"
]
```

3. **Set environment variables**:

```bash
export WALLET_PRIVATE_KEY="your_base58_encoded_private_key"
# If using proxy for API access:
export https_proxy=http://127.0.0.1:7890
export http_proxy=http://127.0.0.1:7890
```

### Static Configuration (Legacy)

For manual configuration, create a traditional config file:

```toml
[bot]
compute_unit_limit = 1400000

[routing]
[[routing.mint_config_list]]
mint = "TOKEN_MINT_ADDRESS"
process_delay = 100
raydium_pool_list = ["POOL_ADDRESS_1", "POOL_ADDRESS_2"]
# Add other pool configurations as needed

[rpc]
url = "https://api.mainnet-beta.solana.com"

[wallet]
private_key = "YOUR_PRIVATE_KEY_OR_KEYPAIR_FILE_PATH"
```

## Usage

### Dynamic Configuration Mode

Run with automatic configuration generation:

```bash
# Basic usage with default filtering
cargo run --release -- --config config.toml

# Custom filtering criteria
cargo run --release -- \
  --config config.toml \
  --pairs all_pairs.json \
  --min-price-change 50.0 \
  --min-volume 500000.0

# With logging
RUST_LOG=info cargo run --release -- --config config.toml
```

### Command Line Options

| Option | Short | Default | Description |
|--------|-------|---------|-------------|
| `--config` | `-c` | `config.toml` | Configuration file path |
| `--pairs` | `-p` | `all_pairs.json` | Trading pairs JSON file |
| `--min-price-change` | - | `100.0` | Minimum 24h price change (%) |
| `--min-volume` | - | `1000000.0` | Minimum 24h volume (USD) |

### Static Configuration Mode

For traditional static configuration:

```bash
cargo run --release -- --config static_config.toml
```

## DexScreener API Integration

### How It Works

The dynamic configuration system leverages DexScreener's API to automatically discover and configure trading opportunities:

1. **Pair Discovery**: Reads trading pairs from `all_pairs.json` (e.g., "BONK/SOL", "JUP/SOL")
2. **Market Analysis**: For each pair, queries DexScreener's search API to get real-time market data
3. **Filtering**: Applies criteria to identify high-potential opportunities:
   - Price change > 100% (24h)
   - Volume > $1,000,000 (24h)
4. **Pool Discovery**: For qualifying tokens, fetches all available liquidity pools across supported DEXs
5. **Configuration Generation**: Automatically maps pools to appropriate MintConfig structures

### API Endpoints Used

- **Search API**: `https://api.dexscreener.com/latest/dex/search?q={pair}`
- **Token Pairs API**: `https://api.dexscreener.com/token-pairs/v1/solana/{tokenAddress}`

### Pool Mapping

The system intelligently maps DexScreener pool data to internal pool configurations:

| DexScreener `dexId` | Internal Pool List | Notes |
|---------------------|-------------------|-------|
| `raydium` | `raydium_pool_list` | Standard Raydium AMM pools |
| `raydium-cp` | `raydium_cp_pool_list` | Raydium Constant Product pools |
| `pumpfun` | `pumpfun_pool_list` | Pump.fun pools |
| `meteora` | `meteora_pool_list` | Standard Meteora pools |
| `meteora` (DYN2 label) | `meteora_damm_v2_pool_list` | Meteora DAMM V2 pools |
| `whirlpool` | `whirlpool_pool_list` | Orca Whirlpool pools |
| `solfi` | `solfi_pool_list` | SolFi pools |
| `vertigo` | `vertigo_pool_list` | Vertigo pools |

### Testing

Test the DexScreener integration independently:

```bash
# Test API functionality
cargo run --bin test_dexscreener

# Test with custom configuration
RUST_LOG=debug cargo run --bin test_dexscreener
```

## Architecture

The bot consists of several key components:

- **Configuration Management**: Handles loading and validation of configuration parameters (now with dynamic generation)
- **DexScreener Client**: Interfaces with DexScreener API for real-time market data
- **Pool Management**: Manages liquidity pool data and updates across multiple DEXs
- **Transaction Builder**: Constructs optimized transactions for arbitrage execution
- **Bot Engine**: Main execution loop that monitors opportunities and executes trades

## Safety Features

- Comprehensive error handling and logging
- Transaction simulation before execution
- Configurable slippage protection
- Rate limiting and delay controls

## Performance Optimizations

- Address lookup tables for reduced transaction size
- Compute budget optimization
- Parallel RPC requests
- Efficient memory management

## Contributing

1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Add tests if applicable
5. Submit a pull request

## License

This project is licensed under the MIT License - see the LICENSE file for details.

## Disclaimer

This software is provided for educational and research purposes only. Trading cryptocurrencies involves substantial risk of loss. Users are responsible for their own trading decisions and should thoroughly test the software before using it with real funds.

## Support

For questions and support, please open an issue in the repository.