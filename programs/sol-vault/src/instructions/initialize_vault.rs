//! # Vault Initialization Module
//! 
//! This module handles the creation and initialization of new SOL vaults.
//! It defines the vault state structure and the initialization instruction logic.

use anchor_lang::prelude::*;

/// Represents the state of a SOL vault
/// 
/// This account stores the vault's configuration and metadata.
/// It's created as a PDA using seeds `["state", user_pubkey]`.
#[account]
pub struct VaultState {
    /// The target SOL amount (in lamports) that should be stored in the vault
    /// 
    /// When this amount is reached through deposits, the vault will trigger
    /// automatic withdrawal logic.
    pub amount: u64,

    /// Bump for this vault_state PDA
    pub state_bump: u8,

    /// Bump for the actual vault PDA (System program storing sol)
    pub vault_bump: u8,
}

impl Space for VaultState {
    const INIT_SPACE: usize = 8 + 8 + 1 + 1;
}

/// Accounts required for initializing a new vault
/// 
/// This context defines all the accounts needed to create and set up
/// a new SOL vault for a user.
#[derive(Accounts)]
pub struct InitializeVault<'info> {
    /// The user creating the vault (must sign the transaction)
    #[account(mut)]
    pub user: Signer<'info>,

    /// The vault state PDA that will store vault metadata
    #[account(
        init_if_needed,
        payer = user,
        seeds = [b"state", user.key().as_ref()],
        bump,
        space = VaultState::INIT_SPACE
    )]
    pub vault_state: Account<'info, VaultState>,

    /// The vault PDA that will hold the deposited SOL
    /// 
    /// This is a system account that will receive SOL transfers.
    #[account(
        seeds = [b"vault", vault_state.key().as_ref()],
        bump,
    )]
    pub vault: SystemAccount<'info>,

    /// The Solana System Program (required for PDA creation and transfers)
    pub system_program: Program<'info, System>,
}

/// Initializes a new SOL vault with the specified target amount
/// 
/// This function creates the vault state account and sets up the initial
/// vault configuration.
/// 
/// # Arguments
/// * `ctx` - The initialization context containing all required accounts
/// * `amount` - The target SOL amount (in lamports) for the vault
/// 
/// # Returns
/// * `Result<()>` - Success or an error if initialization fails
pub fn initialize_vault(ctx: Context<InitializeVault>, amount: u64) -> Result<()> {
    // Initialize the vault state with the target amount
    ctx.accounts.vault_state.amount = amount;
    
    // Store the bump seeds for future PDA derivations
    ctx.accounts.vault_state.state_bump = ctx.bumps.vault_state;
    ctx.accounts.vault_state.vault_bump = ctx.bumps.vault;

    Ok(())
}