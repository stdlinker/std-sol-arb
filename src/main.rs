// Core module imports
mod bot;           // Bot core logic
mod config;        // Configuration management
mod constants;     // Constants definition
mod dex;          // DEX exchange interfaces
mod dexscreener;  // DexScreener API integration
mod pools;        // Liquidity pool management
mod refresh;      // Data refresh module
mod transaction;  // Transaction processing

use clap::{App, Arg};
use tracing::{info, Level};
use tracing_subscriber::FmtSubscriber;

/// Main program entry point
/// 
/// Initializes logging system, parses command line arguments, and starts the arbitrage bot
#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize logger
    let log_subscriber = FmtSubscriber::builder()
        .with_max_level(Level::INFO)
        .finish();
    tracing::subscriber::set_global_default(log_subscriber)
        .expect("Failed to set global log subscriber");

    info!("Starting Solana on-chain arbitrage bot");

    // Parse command line arguments
    let cli_matches = App::new("Solana DEX Arbitrage Trading Bot")
        .version("1.0.0")
        .author("DeFi Development Team")
        .about("Intelligent Solana on-chain arbitrage trading system with dynamic DexScreener integration")
        .arg(
            Arg::with_name("config")
                .short('c')
                .long("config")
                .value_name("CONFIG_FILE")
                .help("Specify custom configuration file path")
                .takes_value(true)
                .default_value("config.toml"),
        )
        .arg(
            Arg::with_name("pairs")
                .short('p')
                .long("pairs")
                .value_name("PAIRS_FILE")
                .help("Specify trading pairs JSON file path")
                .takes_value(true)
                .default_value("all_pairs.json"),
        )
        .arg(
            Arg::with_name("min-price-change")
                .long("min-price-change")
                .value_name("PERCENTAGE")
                .help("Minimum price change percentage for filtering pairs")
                .takes_value(true)
                .default_value("100.0"),
        )
        .arg(
            Arg::with_name("min-volume")
                .long("min-volume")
                .value_name("USD_AMOUNT")
                .help("Minimum 24h volume in USD for filtering pairs")
                .takes_value(true)
                .default_value("1000000.0"),
        )
        .get_matches();

    let configuration_file_path = cli_matches.value_of("config").unwrap();
    let pairs_file_path = cli_matches.value_of("pairs").unwrap();
    let min_price_change: f64 = cli_matches.value_of("min-price-change").unwrap().parse()?;
    let min_volume: f64 = cli_matches.value_of("min-volume").unwrap().parse()?;

    info!("Using configuration file: {}", configuration_file_path);
    info!("Using trading pairs file: {}", pairs_file_path);
    info!("Minimum price change: {}%", min_price_change);
    info!("Minimum volume: ${}", min_volume);

    // Start bot main program
    bot::execute_arbitrage_bot(
        configuration_file_path,
        Some(pairs_file_path),
        Some(min_price_change),
        Some(min_volume),
    ).await?;

    Ok(())
}
