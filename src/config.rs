// Configuration management module
// Responsible for loading and parsing TOML configuration files
use anyhow;
use serde::{Deserialize, Deserializer};
use std::{env, fs::File, io::Read};

/// Main configuration structure
/// 
/// Contains all configuration information required for bot operation
#[derive(Debug, Deserialize, Clone)]
pub struct Config {
    pub bot: BotConfig,                          // Bot core configuration
    pub routing: RoutingConfig,                  // Routing configuration
    pub rpc: RpcConfig,                         // RPC node configuration
    pub spam: Option<SpamConfig>,               // Multi-node sending configuration (optional)
    pub wallet: WalletConfig,                   // Wallet configuration
    pub flashloan: Option<FlashloanConfig>,     // Flashloan configuration (optional)
}

/// Bot core configuration
/// 
/// Controls basic bot operation parameters
#[derive(Debug, Deserialize, Clone)]
pub struct BotConfig {
    pub compute_unit_limit: u32,    // Compute unit limit
}

/// Routing configuration
/// 
/// Defines token and liquidity pool routing information
#[derive(Debug, Deserialize, Clone)]
pub struct RoutingConfig {
    pub mint_config_list: Vec<MintConfig>,  // Token configuration list
}

/// Token configuration
/// 
/// Defines all related liquidity pools and processing parameters for a single token
#[derive(Debug, Deserialize, Clone)]
pub struct MintConfig {
    pub mint: String,                                       // Token mint address

    // Raydium related pools
    pub raydium_pool_list: Option<Vec<String>>,            // Raydium V4 pool list
    pub raydium_cp_pool_list: Option<Vec<String>>,         // Raydium constant product pool list
    pub raydium_clmm_pool_list: Option<Vec<String>>,       // Raydium concentrated liquidity pool list

    // Meteora related pools
    pub meteora_dlmm_pool_list: Option<Vec<String>>,       // Meteora DLMM pool list
    pub meteora_damm_pool_list: Option<Vec<String>>,       // Meteora dynamic AMM pool list
    pub meteora_damm_v2_pool_list: Option<Vec<String>>,    // Meteora DAMM V2 pool list

    // Other DEX pools
    pub pump_pool_list: Option<Vec<String>>,               // Pump.fun pool list
    pub whirlpool_pool_list: Option<Vec<String>>,          // Orca Whirlpool pool list
    pub solfi_pool_list: Option<Vec<String>>,              // SolFi pool list
    pub vertigo_pool_list: Option<Vec<String>>,            // Vertigo pool list

    pub lookup_table_accounts: Option<Vec<String>>,        // Address lookup table accounts
    pub process_delay: u64,                                // Processing delay (milliseconds)
}

/// RPC node configuration
/// 
/// Defines RPC endpoints for communicating with Solana network
#[derive(Debug, Deserialize, Clone)]
pub struct RpcConfig {
    #[serde(deserialize_with = "deserialize_string_or_env")]
    pub url: String,    // RPC node URL (supports environment variables)
}

/// Multi-node concurrent sending configuration
/// 
/// Configures concurrent transaction sending through multiple RPC nodes to improve success rate
#[derive(Debug, Deserialize, Clone)]
pub struct SpamConfig {
    pub enabled: bool,                          // Whether to enable multi-node sending
    pub sending_rpc_urls: Vec<String>,         // RPC node URL list for sending transactions
    pub compute_unit_price: u64,               // Compute unit price
    pub max_retries: Option<u64>,              // Maximum retry count
}

/// Wallet configuration
/// 
/// Defines trading wallet private key information
#[derive(Debug, Deserialize, Clone)]
pub struct WalletConfig {
    #[serde(deserialize_with = "deserialize_string_or_env")]
    pub private_key: String,    // Wallet private key (supports environment variables)
}

/// Flashloan configuration
/// 
/// Configures Kamino flashloan functionality
#[derive(Debug, Deserialize, Clone)]
pub struct FlashloanConfig {
    pub enabled: bool,  // Whether to enable flashloan
}

/// Deserialize string or environment variable
/// 
/// Supports reading string values or environment variables (starting with $) from configuration file
/// 
/// # Arguments
/// * `deserializer` - serde deserializer
/// 
/// # Returns
/// * `Result<String, D::Error>` - Deserialized string value
fn deserialize_string_or_env<'de, D>(deserializer: D) -> Result<String, D::Error>
where
    D: Deserializer<'de>,
{
    let config_value: String = Deserialize::deserialize(deserializer)?;
    if config_value.starts_with("$") {
        let environment_variable = &config_value[1..];
        env::var(environment_variable).map_err(|_| {
            serde::de::Error::custom(format!("Environment variable {} not found", environment_variable))
        })
    } else {
        Ok(config_value)
    }
}

impl Config {
    /// Load configuration file from specified path
    /// 
    /// # Arguments
    /// * `config_file_path` - Path to the configuration file
    /// 
    /// # Returns
    /// * `Result<Self, anyhow::Error>` - Returns configuration object on success, error on failure
    pub fn load(config_file_path: &str) -> anyhow::Result<Self> {
        let mut config_file = File::open(config_file_path)?;
        let mut file_contents = String::new();
        config_file.read_to_string(&mut file_contents)?;
        let parsed_config: Config = toml::from_str(&file_contents)?;
        Ok(parsed_config)
    }

    /// Load configuration and dynamically generate MintConfig from DexScreener API
    /// 
    /// # Arguments
    /// * `config_file_path` - Path to the configuration file
    /// * `pairs_file_path` - Path to the all_pairs.json file
    /// * `min_price_change` - Minimum price change percentage (optional, default: 100.0)
    /// * `min_volume` - Minimum 24h volume in USD (optional, default: 1000000.0)
    /// 
    /// # Returns
    /// * `Result<Self, anyhow::Error>` - Returns configuration object with dynamic MintConfig
    pub async fn load_with_dynamic_mint_configs(
        config_file_path: &str,
        pairs_file_path: &str,
        min_price_change: Option<f64>,
        min_volume: Option<f64>,
    ) -> anyhow::Result<Self> {
        // Load base configuration
        let mut config = Self::load(config_file_path)?;
        
        // Generate dynamic MintConfig from DexScreener API
        let mint_configs = crate::dexscreener::generate_mint_configs(
            pairs_file_path,
            min_price_change,
            min_volume,
        ).await?;
        
        // Replace the mint_config_list with dynamically generated ones
        config.routing.mint_config_list = mint_configs;
        
        Ok(config)
    }
}
