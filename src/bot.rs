// Import necessary dependencies
use crate::config::Config;
use crate::refresh::initialize_pool_data;
use crate::transaction::build_and_send_transaction;
use anyhow::Context;
use solana_client::rpc_client::RpcClient;
use solana_sdk::address_lookup_table::AddressLookupTableAccount;
use solana_sdk::hash::Hash;
use solana_sdk::pubkey::Pubkey;
use solana_sdk::signature::Keypair;
use solana_sdk::signer::Signer;
use solana_sdk::{
    address_lookup_table::state::AddressLookupTable, compute_budget::ComputeBudgetInstruction,
};
use spl_associated_token_account::{
    get_associated_token_address, get_associated_token_address_with_program_id,
};
use std::str::FromStr;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::Mutex;
use tracing::{error, info, warn};

/// Execute arbitrage bot main program
/// 
/// This function is responsible for:
/// 1. Loading configuration file and dynamically generating MintConfig from DexScreener API
/// 2. Initializing RPC client
/// 3. Setting up wallet and token accounts
/// 4. Starting arbitrage trading loop
/// 
/// # Parameters
/// * `config_file_path` - Configuration file path
/// * `pairs_file_path` - Path to all_pairs.json file (optional, defaults to "./all_pairs.json")
/// * `min_price_change` - Minimum price change percentage (optional, defaults to 100.0)
/// * `min_volume` - Minimum 24h volume in USD (optional, defaults to 1000000.0)
/// 
/// # Returns
/// * `Result<(), anyhow::Error>` - Execution result
pub async fn execute_arbitrage_bot(
    config_file_path: &str,
    pairs_file_path: Option<&str>,
    min_price_change: Option<f64>,
    min_volume: Option<f64>,
) -> anyhow::Result<()> {
    let pairs_file = pairs_file_path.unwrap_or("./all_pairs.json");
    
    // Load configuration file with dynamic MintConfig generation
    info!("Loading configuration and generating dynamic MintConfig from DexScreener API...");
    let trading_config = Config::load_with_dynamic_mint_configs(
        config_file_path,
        pairs_file,
        min_price_change,
        min_volume,
    ).await?;
    info!("Configuration loaded successfully with {} token configurations", 
          trading_config.routing.mint_config_list.len());

    // Initialize primary RPC client
    let primary_rpc_client = Arc::new(RpcClient::new(trading_config.rpc.url.clone()));

    // Setup multi-node sending clients
    let transaction_sender_clients = if let Some(spam_config) = &trading_config.spam {
        if spam_config.enabled {
            spam_config
                .sending_rpc_urls
                .iter()
                .map(|url| Arc::new(RpcClient::new(url.clone())))
                .collect::<Vec<_>>()
        } else {
            vec![primary_rpc_client.clone()]
        }
    } else {
        vec![primary_rpc_client.clone()]
    };

    // Load wallet keypair
    let trading_wallet_keypair =
        load_wallet_keypair(&trading_config.wallet.private_key).context("Failed to load wallet keypair")?;
    info!("Wallet loaded: {}", trading_wallet_keypair.pubkey());

    // Initialize block hash cache
    let initial_block_hash = primary_rpc_client.get_latest_blockhash()?;
    let cached_block_hash = Arc::new(Mutex::new(initial_block_hash));

    // Start block hash refresh task
    let hash_refresh_interval = Duration::from_secs(10);
    let hash_refresh_client = primary_rpc_client.clone();
    let hash_cache_ref = cached_block_hash.clone();
    tokio::spawn(async move {
        refresh_block_hash_periodically(hash_refresh_client, hash_cache_ref, hash_refresh_interval).await;
    });

    // Create associated token accounts for each token configuration
    for token_config in &trading_config.routing.mint_config_list {
        // Get token mint account info to check owner
        let mint_account_owner = primary_rpc_client
            .get_account(&Pubkey::from_str(&token_config.mint).unwrap())
            .unwrap()
            .owner;
        let wallet_associated_token_account = get_associated_token_address_with_program_id(
            &trading_wallet_keypair.pubkey(),
            &Pubkey::from_str(&token_config.mint).unwrap(),
            &mint_account_owner,
        );

        println!("   Token mint address: {}", token_config.mint);
        println!("   Wallet token ATA: {}", wallet_associated_token_account);
        // Check if token account exists, create if not
        println!("\n   Checking if token account exists...");
        loop {
            match primary_rpc_client.get_account(&wallet_associated_token_account) {
                Ok(_) => {
                    println!("   Token account already exists!");
                    break;
                }
                Err(_) => {
                    println!("   Token account does not exist, creating...");

                    // Create associated token account instruction
                    let create_ata_instruction =
                            spl_associated_token_account::instruction::create_associated_token_account_idempotent(
                                &trading_wallet_keypair.pubkey(), // Funding account
                                &trading_wallet_keypair.pubkey(), // Wallet account
                                &Pubkey::from_str(&token_config.mint).unwrap(),   // Token mint
                                &spl_token::ID,      // Token program
                            );

                    // Get latest block hash
                    let current_blockhash = primary_rpc_client.get_latest_blockhash()?;

                    let compute_price_instruction =
                        ComputeBudgetInstruction::set_compute_unit_price(1_000_000);
                    let compute_limit_instruction =
                        ComputeBudgetInstruction::set_compute_unit_limit(60_000);

                    // Create transaction
                    let create_ata_transaction = solana_sdk::transaction::Transaction::new_signed_with_payer(
                        &[compute_price_instruction, compute_limit_instruction, create_ata_instruction],
                        Some(&trading_wallet_keypair.pubkey()),
                        &[&trading_wallet_keypair],
                        current_blockhash,
                    );

                    // Send transaction
                    match primary_rpc_client.send_and_confirm_transaction(&create_ata_transaction) {
                        Ok(signature) => {
                            println!("   Token account created successfully! Signature: {}", signature);
                        }
                        Err(e) => {
                            println!("   Failed to create token account: {:?}", e);
                            return Err(anyhow::anyhow!("Failed to create token account"));
                        }
                    }
                }
            }
        }
    }

    // Start arbitrage processing task for each token configuration
    for token_config in &trading_config.routing.mint_config_list {
        info!("Processing token: {}", token_config.mint);

        // Initialize liquidity pool data
        let liquidity_pool_data = initialize_pool_data(
            &token_config.mint,
            &trading_wallet_keypair.pubkey().to_string(),
            token_config.raydium_pool_list.as_ref(),
            token_config.raydium_cp_pool_list.as_ref(),
            token_config.pump_pool_list.as_ref(),
            token_config.meteora_dlmm_pool_list.as_ref(),
            token_config.whirlpool_pool_list.as_ref(),
            token_config.raydium_clmm_pool_list.as_ref(),
            token_config.meteora_damm_pool_list.as_ref(),
            token_config.solfi_pool_list.as_ref(),
            token_config.meteora_damm_v2_pool_list.as_ref(),
            token_config.vertigo_pool_list.as_ref(),
            primary_rpc_client.clone(),
        )
        .await?;

        let shared_pool_data = Arc::new(Mutex::new(liquidity_pool_data));

        // TODO: Add periodic pool data refresh logic

        // Clone necessary variables for async task
        let config_copy = trading_config.clone();
        let token_config_copy = token_config.clone();
        let sender_clients_copy = transaction_sender_clients.clone();
        let block_hash_cache_copy = cached_block_hash.clone();
        let wallet_bytes = trading_wallet_keypair.to_bytes();
        let wallet_keypair_copy = Keypair::from_bytes(&wallet_bytes).unwrap();
        let mut address_lookup_tables = token_config_copy.lookup_table_accounts.unwrap_or_default();
        address_lookup_tables.push("4sKLJ1Qoudh8PJyqBeuKocYdsZvxTcRShUt9aKqwhgvC".to_string());

        let mut lookup_table_account_list = vec![];

        // Load address lookup tables
        for lookup_table_address in address_lookup_tables {
            match Pubkey::from_str(&lookup_table_address) {
                Ok(lookup_pubkey) => {
                    match primary_rpc_client.get_account(&lookup_pubkey) {
                        Ok(lookup_account) => {
                            match AddressLookupTable::deserialize(&lookup_account.data) {
                                Ok(address_lookup_table) => {
                                    let lookup_table_account = AddressLookupTableAccount {
                                        key: lookup_pubkey,
                                        addresses: address_lookup_table.addresses.into_owned(),
                                    };
                                    lookup_table_account_list.push(lookup_table_account);
                                    info!("   Successfully loaded lookup table: {}", lookup_pubkey);
                                }
                                Err(e) => {
                                    error!(
                                        "   Failed to deserialize lookup table {}: {}",
                                        lookup_pubkey, e
                                    );
                                    continue; // Skip this lookup table but continue processing others
                                }
                            }
                        }
                        Err(e) => {
                            error!("   Failed to get lookup table account {}: {}", lookup_pubkey, e);
                            continue; // Skip this lookup table but continue processing others
                        }
                    }
                }
                Err(e) => {
                    error!(
                        "   Invalid lookup table pubkey string {}: {}",
                        lookup_table_address, e
                    );
                    continue; // Skip this lookup table but continue processing others
                }
            }
        }
        if lookup_table_account_list.is_empty() {
            warn!("   Warning: No valid lookup tables loaded");
        } else {
            info!(
                "   Successfully loaded {} lookup tables",
                lookup_table_account_list.len()
            );
        }

        // Start arbitrage trading task
        tokio::spawn(async move {
            let processing_delay = Duration::from_millis(token_config_copy.process_delay);

            loop {
                let current_blockhash = {
                    let guard = block_hash_cache_copy.lock().await;
                    *guard
                };

                let pool_data_guard = shared_pool_data.lock().await;

                match build_and_send_transaction(
                    &wallet_keypair_copy,
                    &config_copy,
                    &*pool_data_guard, // Dereference guard here
                    &sender_clients_copy,
                    current_blockhash,
                    &lookup_table_account_list,
                )
                .await
                {
                    Ok(transaction_signatures) => {
                        info!(
                            "Transaction sent successfully for token {}",
                            token_config_copy.mint
                        );
                        for signature in transaction_signatures {
                            info!("  Transaction signature: {}", signature);
                        }
                    }
                    Err(e) => {
                        error!(
                            "Transaction failed for token {}: {}",
                            token_config_copy.mint, e
                        );
                    }
                }

                tokio::time::sleep(processing_delay).await;
            }
        });
    }

    // Main loop to keep program running
    loop {
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
}

/// Periodically refresh block hash
/// 
/// # Parameters
/// * `rpc_client` - RPC client
/// * `cached_blockhash` - Cached block hash
/// * `refresh_interval` - Refresh interval
async fn refresh_block_hash_periodically(
    rpc_client: Arc<RpcClient>,
    cached_blockhash: Arc<Mutex<Hash>>,
    refresh_interval: Duration,
) {
    loop {
        match rpc_client.get_latest_blockhash() {
            Ok(new_blockhash) => {
                let mut guard = cached_blockhash.lock().await;
                *guard = new_blockhash;
                info!("Block hash refreshed: {}", new_blockhash);
            }
            Err(e) => {
                error!("Failed to refresh block hash: {:?}", e);
            }
        }
        tokio::time::sleep(refresh_interval).await;
    }
}

/// Load wallet keypair
/// 
/// Supports loading keypair from base58 encoded string or file path
/// 
/// # Parameters
/// * `private_key_source` - Private key source (base58 string or file path)
/// 
/// # Returns
/// * `Result<Keypair, anyhow::Error>` - Keypair or error
fn load_wallet_keypair(private_key_source: &str) -> anyhow::Result<Keypair> {
    // Try to decode from base58 string
    if let Ok(keypair) = bs58::decode(private_key_source)
        .into_vec()
        .map_err(|e| anyhow::anyhow!("Base58 decode failed: {}", e))
        .and_then(|bytes| {
            Keypair::from_bytes(&bytes).map_err(|e| anyhow::anyhow!("Invalid keypair bytes: {}", e))
        })
    {
        return Ok(keypair);
    }

    // Try to read from file
    if let Ok(keypair) = solana_sdk::signature::read_keypair_file(private_key_source) {
        return Ok(keypair);
    }

    anyhow::bail!("Unable to load keypair from source: {}", private_key_source)
}
