/// Test program for DexScreener API integration
/// This program tests the DexScreener API functionality independently

use solana_onchain_arbitrage_bot::dexscreener::{generate_mint_configs, DexScreenerClient};
use tracing::{info, Level};
use tracing_subscriber::FmtSubscriber;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize logger
    let log_subscriber = FmtSubscriber::builder()
        .with_max_level(Level::INFO)
        .finish();
    tracing::subscriber::set_global_default(log_subscriber)
        .expect("Failed to set global log subscriber");

    info!("Testing DexScreener API integration");

    // Test basic API functionality
    let client = DexScreenerClient::new();
    
    // Test search functionality
    info!("Testing search for BONK/SOL...");
    match client.search_pairs("BONK/SOL").await {
        Ok(pairs) => {
            info!("Found {} pairs for BONK/SOL", pairs.len());
            for (i, pair) in pairs.iter().take(3).enumerate() {
                info!("Pair {}: {} on {} ({})", 
                      i + 1, 
                      pair.pair_address, 
                      pair.dex_id,
                      pair.chain_id);
                if let Some(price_change) = &pair.price_change {
                    if let Some(change_24h) = price_change.get("h24") {
                        info!("  24h price change: {}%", change_24h);
                    }
                }
                if let Some(volume) = &pair.volume {
                    if let Some(vol_24h) = volume.get("h24") {
                        info!("  24h volume: ${}", vol_24h);
                    }
                }
            }
        }
        Err(e) => {
            info!("Error searching pairs: {}", e);
        }
    }

    // Test generate_mint_configs with a simple test
    info!("Testing MintConfig generation...");
    match generate_mint_configs("./all_pairs.json", Some(10.0), Some(100000.0)).await {
        Ok(configs) => {
            info!("Generated {} MintConfig entries", configs.len());
            for (i, config) in configs.iter().take(3).enumerate() {
                info!("Config {}: Token {}", i + 1, config.mint);
                if let Some(raydium_pools) = &config.raydium_pool_list {
                    info!("  Raydium pools: {}", raydium_pools.len());
                }
                if let Some(meteora_pools) = &config.meteora_dlmm_pool_list {
                    info!("  Meteora DLMM pools: {}", meteora_pools.len());
                }
            }
        }
        Err(e) => {
            info!("Error generating MintConfigs: {}", e);
        }
    }

    Ok(())
}