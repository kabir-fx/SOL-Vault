//! # SOL Vault Program
//! 
//! A Solana smart contract that implements a simple SOL vault system allowing users to:
//! - Initialize a vault with a target SOL amount
//! - Deposit SOL into the vault
//! - Withdraw SOL from the vault
//! - Automatic withdrawal to user's wallet account when target amount is reached
//! 
//! ## Program Architecture
//! 
//! The program uses two Program Derived Addresses (PDAs):
//! - **Vault State PDA**: Stores vault configuration and metadata
//! - **Vault PDA**: The actual account holding the deposited SOL

use anchor_lang::prelude::*;

declare_id!("x2k2KFpH69ECvZTigBiEhM1jSbz3VbU86UjCYvBzZSJ");

pub mod instructions;
use instructions::*;

#[program]
pub mod sol_vault {
    use super::*;
    
    /// Initializes a new SOL vault for the user
    /// 
    /// This instruction creates the necessary PDAs (vault state and vault) and
    /// sets the target amount that should be stored in the vault.
    /// 
    /// # Arguments
    /// * `ctx` - The instruction context containing all required accounts
    /// * `amount` - The target SOL amount (in lamports) for the vault
    /// 
    /// # Accounts Required
    /// * `user` - The vault owner (must be signer)
    /// * `vault_state` - PDA storing vault metadata (created)
    /// * `vault` - PDA holding the deposited SOL (created)
    /// * `system_program` - Required for PDA creation
    pub fn initialize_vault(ctx: Context<InitializeVault>, amount: u64) -> Result<()> {
        initialize_vault::initialize_vault(ctx, amount)
    }

    /// Deposits SOL into the user's vault
    /// 
    /// Transfers SOL from the user's wallet to the vault PDA and checks if
    /// the target amount has been reached, triggering automatic withdrawal if so.
    /// 
    /// # Arguments
    /// * `ctx` - The instruction context containing all required accounts
    /// * `amount` - The amount of SOL to deposit (in lamports)
    /// 
    /// # Accounts Required
    /// * `user` - The vault owner (must be signer and payer)
    /// * `vault_state` - The vault's state PDA
    /// * `vault` - The vault PDA receiving the SOL
    /// * `system_program` - Required for SOL transfer
    pub fn deposit_sol(ctx: Context<VaultOperations>, amount: u64) -> Result<()> {
        vault_operations::deposit_sol(ctx, amount)
    }

    /// Withdraws SOL from the user's vault
    /// 
    /// Transfers SOL from the vault PDA back to the user's wallet using
    /// PDA signing authority.
    /// 
    /// # Arguments
    /// * `ctx` - The instruction context containing all required accounts
    /// * `amount` - The amount of SOL to withdraw (in lamports)
    /// 
    /// # Accounts Required
    /// * `user` - The vault owner (must be signer)
    /// * `vault_state` - The vault's state PDA
    /// * `vault` - The vault PDA holding the SOL
    /// * `system_program` - Required for SOL transfer
    pub fn withdraw_sol(ctx: Context<VaultOperations>, amount: u64) -> Result<()> {
        vault_operations::withdraw_sol(ctx, amount)
    }
}
