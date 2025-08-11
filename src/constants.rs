// System constants definition module
// Contains Solana network related constants and helper functions
use solana_program::pubkey::Pubkey;
use std::str::FromStr;

/// SOL token mint address
/// 
/// This is the standard address for native SOL token on Solana network
pub const NATIVE_SOL_MINT_ADDRESS: &str = "So11111111111111111111111111111111111111112";

/// Get SOL token public key
/// 
/// # Returns
/// * `Pubkey` - SOL token public key object
/// 
/// # Panics
/// Function will panic if address string cannot be parsed as valid public key
pub fn get_native_sol_mint_pubkey() -> Pubkey {
    Pubkey::from_str(NATIVE_SOL_MINT_ADDRESS).unwrap()
}
