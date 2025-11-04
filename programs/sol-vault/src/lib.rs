//! # Solana Token Vault Program
//!
//! A Solana smart contract that implements a programmable token vault system allowing users to:
//! - Initialize a vault for any SPL token with a target amount
//! - Deposit tokens into the vault
//! - Withdraw tokens from the vault
//! - Automatic withdrawal to user's wallet when target amount is reached
//!
//! ## Program Architecture
//!
//! The program uses two Program Derived Addresses (PDAs):
//! - **Vault State PDA**: Stores vault configuration, metadata, and token mint information
//! - **Vault ATA**: The associated token account holding the deposited tokens

use anchor_lang::prelude::*;

declare_id!("x2k2KFpH69ECvZTigBiEhM1jSbz3VbU86UjCYvBzZSJ");

pub mod handlers;
use handlers::*;
pub mod errors;
pub mod state;

#[program]
pub mod sol_vault {
    use super::*;

    /// Initializes a new token vault for the user
    ///
    /// This instruction creates the necessary accounts (vault state PDA and vault ATA) and
    /// sets the target token amount that should be stored in the vault.
    ///
    /// # Arguments
    /// * `ctx` - The instruction context containing all required accounts
    /// * `amount` - The target token amount (in smallest units) for the vault
    ///
    /// # Accounts Required
    /// * `user` - The vault owner (must be signer)
    /// * `token_mint` - The mint of the token to be stored in the vault
    /// * `vault_state` - PDA storing vault metadata (created)
    /// * `vault_ata` - Associated token account holding the deposited tokens (created)
    /// * `token_program` - Token program interface
    /// * `associated_token_program` - Required for ATA creation
    /// * `system_program` - Required for PDA creation
    pub fn initialize_vault(ctx: Context<InitializeVault>, amount: u64) -> Result<()> {
        initialize_vault::initialize_vault(ctx, amount)
    }

    /// Deposits tokens into the user's vault
    ///
    /// Transfers tokens from the user's associated token account to the vault ATA and checks if
    /// the target amount has been reached, triggering automatic withdrawal if so.
    ///
    /// # Arguments
    /// * `ctx` - The instruction context containing all required accounts
    /// * `amount` - The amount of tokens to deposit (in smallest units)
    ///
    /// # Accounts Required
    /// * `user` - The vault owner (must be signer)
    /// * `token_mint` - The mint of the token being deposited
    /// * `user_ata` - User's associated token account (source of tokens)
    /// * `vault_state` - The vault's state PDA
    /// * `vault_ata` - The vault's associated token account (destination)
    /// * `token_program` - Token program interface
    pub fn save_tokens(ctx: Context<TokenOperations>, amount_to_store: u64) -> Result<()> {
        vault_operations::save_tokens(ctx, amount_to_store)
    }
    
    /// Withdraws tokens from the user's vault
    ///
    /// Transfers tokens from the vault ATA back to the user's associated token account using
    /// PDA signing authority. Closes the vault ATA if it becomes empty.
    ///
    /// # Arguments
    /// * `ctx` - The instruction context containing all required accounts
    /// * `amount_to_withdraw` - The amount of tokens to withdraw (in smallest units)
    ///
    /// # Accounts Required
    /// * `user` - The vault owner (must be signer)
    /// * `token_mint` - The mint of the token being withdrawn
    /// * `user_ata` - User's associated token account (destination)
    /// * `vault_state` - The vault's state PDA
    /// * `vault_ata` - The vault's associated token account (source)
    /// * `token_program` - Token program interface
    pub fn withdraw_tokens(ctx: Context<TokenOperations>, amount_to_withdraw: u64) -> Result<()> {
        vault_operations::withdraw_tokens(ctx, amount_to_withdraw)
    }
}
