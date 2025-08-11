/// DexScreener API integration module
/// Handles fetching trading pairs and pool data from DexScreener API

use anyhow::{anyhow, Result};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tracing::{debug, info, warn};

use crate::config::MintConfig;

/// DexScreener API base URL
const DEXSCREENER_API_BASE: &str = "https://api.dexscreener.com";

/// Token information from DexScreener
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Token {
    pub address: String,
    pub name: String,
    pub symbol: String,
}

/// Transaction statistics
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct TxnStats {
    pub buys: u64,
    pub sells: u64,
}

/// Liquidity information
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Liquidity {
    pub usd: Option<f64>,
    pub base: Option<f64>,
    pub quote: Option<f64>,
}

/// Trading pair information from DexScreener
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TradingPair {
    pub chain_id: String,
    pub dex_id: String,
    pub url: Option<String>,
    pub pair_address: String,
    pub labels: Option<Vec<String>>,
    pub base_token: Token,
    pub quote_token: Token,
    pub price_native: Option<String>,
    pub price_usd: Option<String>,
    pub txns: Option<HashMap<String, TxnStats>>,
    pub volume: Option<HashMap<String, f64>>,
    pub price_change: Option<HashMap<String, f64>>,
    pub liquidity: Option<Liquidity>,
    pub fdv: Option<f64>,
    pub market_cap: Option<f64>,
    pub pair_created_at: Option<u64>,
}

/// DexScreener search response
#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchResponse {
    pub schema_version: Option<String>,
    pub pairs: Vec<TradingPair>,
}

/// DexScreener client for API interactions
pub struct DexScreenerClient {
    client: Client,
}

impl DexScreenerClient {
    /// Create a new DexScreener client
    pub fn new() -> Self {
        Self {
            client: Client::new(),
        }
    }

    /// Search for trading pairs by query
    /// 
    /// # Arguments
    /// * `query` - Search query (e.g., "BONK/SOL")
    /// 
    /// # Returns
    /// * `Result<Vec<TradingPair>>` - List of matching trading pairs
    pub async fn search_pairs(&self, query: &str) -> Result<Vec<TradingPair>> {
        let url = format!("{}/latest/dex/search", DEXSCREENER_API_BASE);
        
        debug!("Searching pairs with query: {}", query);
        
        let response = self
            .client
            .get(&url)
            .query(&[("q", query)])
            .send()
            .await?;

        if !response.status().is_success() {
            return Err(anyhow!(
                "DexScreener API error: {} - {}",
                response.status(),
                response.text().await.unwrap_or_default()
            ));
        }

        let search_response: SearchResponse = response.json().await?;
        Ok(search_response.pairs)
    }

    /// Get all trading pairs for a specific token
    /// 
    /// # Arguments
    /// * `chain_id` - Blockchain chain ID (e.g., "solana")
    /// * `token_address` - Token contract address
    /// 
    /// # Returns
    /// * `Result<Vec<TradingPair>>` - List of trading pairs for the token
    pub async fn get_token_pairs(&self, chain_id: &str, token_address: &str) -> Result<Vec<TradingPair>> {
        let url = format!(
            "{}/token-pairs/v1/{}/{}",
            DEXSCREENER_API_BASE, chain_id, token_address
        );
        
        debug!("Getting token pairs for: {} on {}", token_address, chain_id);
        
        let response = self.client.get(&url).send().await?;

        if !response.status().is_success() {
            return Err(anyhow!(
                "DexScreener API error: {} - {}",
                response.status(),
                response.text().await.unwrap_or_default()
            ));
        }

        let pairs: Vec<TradingPair> = response.json().await?;
        Ok(pairs)
    }

    /// Filter pairs based on price change and volume criteria
    /// 
    /// # Arguments
    /// * `pairs` - List of trading pairs to filter
    /// * `min_price_change` - Minimum price change percentage (default: 100.0)
    /// * `min_volume` - Minimum 24h volume in USD (default: 1000000.0)
    /// 
    /// # Returns
    /// * `Vec<TradingPair>` - Filtered trading pairs
    pub fn filter_pairs(
        &self,
        pairs: Vec<TradingPair>,
        min_price_change: f64,
        min_volume: f64,
    ) -> Vec<TradingPair> {
        pairs
            .into_iter()
            .filter(|pair| {
                // Check price change (24h)
                let price_change_ok = pair
                    .price_change
                    .as_ref()
                    .and_then(|pc| pc.get("h24"))
                    .map(|&change| change > min_price_change)
                    .unwrap_or(false);

                // Check volume (24h)
                let volume_ok = pair
                    .volume
                    .as_ref()
                    .and_then(|vol| vol.get("h24"))
                    .map(|&volume| volume > min_volume)
                    .unwrap_or(false);

                price_change_ok && volume_ok
            })
            .collect()
    }

    /// Convert trading pairs to MintConfig based on DEX pools
    /// 
    /// # Arguments
    /// * `token_address` - Token mint address
    /// * `pairs` - List of trading pairs for the token
    /// 
    /// # Returns
    /// * `MintConfig` - Configuration for the token mint
    pub fn pairs_to_mint_config(&self, token_address: &str, pairs: Vec<TradingPair>) -> MintConfig {
        let mut raydium_pools = Vec::new();
        let mut raydium_cp_pools = Vec::new();
        let mut raydium_clmm_pools = Vec::new();
        let mut meteora_dlmm_pools = Vec::new();
        let mut meteora_damm_pools = Vec::new();
        let mut meteora_damm_v2_pools = Vec::new();
        let mut pump_pools = Vec::new();
        let mut whirlpool_pools = Vec::new();
        let mut solfi_pools = Vec::new();
        let mut vertigo_pools = Vec::new();

        for pair in pairs {
            let pool_address = pair.pair_address;
            
            match pair.dex_id.as_str() {
                "raydium" => {
                    if let Some(labels) = &pair.labels {
                        if labels.contains(&"CLMM".to_string()) {
                            raydium_clmm_pools.push(pool_address);
                        } else if labels.contains(&"CP".to_string()) {
                            raydium_cp_pools.push(pool_address);
                        } else {
                            raydium_pools.push(pool_address);
                        }
                    } else {
                        raydium_pools.push(pool_address);
                    }
                }
                "meteora" => {
                    if let Some(labels) = &pair.labels {
                        if labels.contains(&"DLMM".to_string()) {
                            meteora_dlmm_pools.push(pool_address);
                        } else if labels.contains(&"DYN2".to_string()) {
                            meteora_damm_v2_pools.push(pool_address);
                        } else {
                            meteora_damm_pools.push(pool_address);
                        }
                    } else {
                        meteora_damm_pools.push(pool_address);
                    }
                }
                "pump" => pump_pools.push(pool_address),
                "whirlpool" => whirlpool_pools.push(pool_address),
                "solfi" => solfi_pools.push(pool_address),
                "vertigo" => vertigo_pools.push(pool_address),
                _ => {
                    debug!("Unknown DEX ID: {} for pair {}", pair.dex_id, pool_address);
                }
            }
        }

        MintConfig {
            mint: token_address.to_string(),
            raydium_pool_list: if raydium_pools.is_empty() { None } else { Some(raydium_pools) },
            raydium_cp_pool_list: if raydium_cp_pools.is_empty() { None } else { Some(raydium_cp_pools) },
            raydium_clmm_pool_list: if raydium_clmm_pools.is_empty() { None } else { Some(raydium_clmm_pools) },
            meteora_dlmm_pool_list: if meteora_dlmm_pools.is_empty() { None } else { Some(meteora_dlmm_pools) },
            meteora_damm_pool_list: if meteora_damm_pools.is_empty() { None } else { Some(meteora_damm_pools) },
            meteora_damm_v2_pool_list: if meteora_damm_v2_pools.is_empty() { None } else { Some(meteora_damm_v2_pools) },
            pump_pool_list: if pump_pools.is_empty() { None } else { Some(pump_pools) },
            whirlpool_pool_list: if whirlpool_pools.is_empty() { None } else { Some(whirlpool_pools) },
            solfi_pool_list: if solfi_pools.is_empty() { None } else { Some(solfi_pools) },
            vertigo_pool_list: if vertigo_pools.is_empty() { None } else { Some(vertigo_pools) },
            lookup_table_accounts: None,
            process_delay: 100, // Default delay
        }
    }
}

/// Load trading pairs from all_pairs.json file
/// 
/// # Arguments
/// * `file_path` - Path to the all_pairs.json file
/// 
/// # Returns
/// * `Result<Vec<String>>` - List of trading pair queries
pub async fn load_trading_pairs(file_path: &str) -> Result<Vec<String>> {
    let content = tokio::fs::read_to_string(file_path).await?;
    let pairs: Vec<String> = serde_json::from_str(&content)?;
    Ok(pairs)
}

/// Generate MintConfig list from DexScreener API
/// 
/// # Arguments
/// * `pairs_file_path` - Path to all_pairs.json file
/// * `min_price_change` - Minimum price change percentage (default: 100.0)
/// * `min_volume` - Minimum 24h volume in USD (default: 1000000.0)
/// 
/// # Returns
/// * `Result<Vec<MintConfig>>` - List of generated MintConfig
pub async fn generate_mint_configs(
    pairs_file_path: &str,
    min_price_change: Option<f64>,
    min_volume: Option<f64>,
) -> Result<Vec<MintConfig>> {
    let min_price_change = min_price_change.unwrap_or(100.0);
    let min_volume = min_volume.unwrap_or(1_000_000.0);
    
    info!("Loading trading pairs from: {}", pairs_file_path);
    let trading_pairs = load_trading_pairs(pairs_file_path).await?;
    
    let client = DexScreenerClient::new();
    let mut mint_configs = Vec::new();
    
    for pair_query in trading_pairs {
        info!("Processing trading pair: {}", pair_query);
        
        // Search for pairs matching the query
        match client.search_pairs(&pair_query).await {
            Ok(pairs) => {
                // Filter pairs based on criteria
                let filtered_pairs = client.filter_pairs(pairs, min_price_change, min_volume);
                
                if filtered_pairs.is_empty() {
                    warn!("No pairs found matching criteria for: {}", pair_query);
                    continue;
                }
                
                // Group pairs by base token address
                let mut token_pairs: HashMap<String, Vec<TradingPair>> = HashMap::new();
                for pair in filtered_pairs {
                    token_pairs
                        .entry(pair.base_token.address.clone())
                        .or_insert_with(Vec::new)
                        .push(pair);
                }
                
                // Generate MintConfig for each unique token
                for (token_address, pairs) in token_pairs {
                    info!("Fetching additional pools for token: {}", token_address);
                    
                    // Get all pools for this token
                    match client.get_token_pairs("solana", &token_address).await {
                        Ok(all_pairs) => {
                            let mint_config = client.pairs_to_mint_config(&token_address, all_pairs);
                            mint_configs.push(mint_config);
                            info!("Generated MintConfig for token: {}", token_address);
                        }
                        Err(e) => {
                            warn!("Failed to fetch pools for token {}: {}", token_address, e);
                        }
                    }
                }
            }
            Err(e) => {
                warn!("Failed to search pairs for {}: {}", pair_query, e);
            }
        }
    }
    
    info!("Generated {} MintConfig entries", mint_configs.len());
    Ok(mint_configs)
}