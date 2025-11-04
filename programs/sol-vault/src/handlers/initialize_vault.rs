//! # Vault Initialization Module
//!
//! This module handles the creation and initialization of new token vaults.
//! It defines the vault state structure and the initialization instruction logic.

use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token_interface::{Mint, TokenAccount, TokenInterface},
};

use crate::state::VaultState;

/// Accounts required for initializing a new vault
///
/// This context defines all the accounts needed to create and set up
/// a new token vault for a user.
#[derive(Accounts)]
pub struct InitializeVault<'info> {
    /// The user creating the vault (must sign the transaction)
    #[account(mut)]
    pub user: Signer<'info>,

    /// The token mint for the vault
    pub token_mint: InterfaceAccount<'info, Mint>,

    /// The vault state PDA that will store vault's metadata
    #[account(
        init,
        payer = user,
        seeds = [b"vault", user.key().as_ref(), token_mint.key().as_ref()],
        bump,
        space = 8 + VaultState::INIT_SPACE
    )]
    pub vault_state_pda: Account<'info, VaultState>,

    /// The vault's associated token account that will hold the deposited tokens
    ///
    /// This ATA is owned by the vault state PDA and will receive token transfers.
    #[account(
        init_if_needed,
        payer = user,
        associated_token::mint = token_mint,
        associated_token::authority = vault_state_pda,
        associated_token::token_program = token_program,
    )]
    pub vault_ata: InterfaceAccount<'info, TokenAccount>,

    /// The Associated Token Program - used to manage associated token accounts i.e. where a
    /// wallet holds a specific type of token.
    ///
    /// A Program type that wraps aroung Associated Token Program.
    pub associated_token_program: Program<'info, AssociatedToken>,

    /// The Token Program used to interact with tokens
    pub token_program: Interface<'info, TokenInterface>,

    /// The Solana System Program (required for PDA creation and transfers)
    pub system_program: Program<'info, System>,
}

/// Initializes a new token vault with the specified target amount
///
/// This function creates the vault state account and associated token account,
/// then sets up the initial vault configuration for the specified token mint.
///
/// # Arguments
/// * `ctx` - The initialization context containing all required accounts
/// * `amount` - The target token amount (in smallest units) for the vault
///
/// # Returns
/// * `Result<()>` - Success or an error if initialization fails
pub fn initialize_vault(ctx: Context<InitializeVault>, amount: u64) -> Result<()> {
    // Initialize the vault state with the target amount
    ctx.accounts.vault_state_pda.amount = amount;

    // Store the bump seeds for future PDA derivations
    ctx.accounts.vault_state_pda.state_bump = ctx.bumps.vault_state_pda;

    // Store the token mint and user pubkeys
    ctx.accounts.vault_state_pda.token_mint = ctx.accounts.token_mint.key();
    ctx.accounts.vault_state_pda.user = ctx.accounts.user.key();

    Ok(())
}
