use crate::{handlers::close_token_account, state::VaultState};

use super::shared_utils::transfer_tokens;
use crate::errors::ErrorCode;
use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token_interface::{Mint, TokenAccount, TokenInterface},
};
/// Accounts required for token vault operations.
///
/// This struct defines all accounts needed for depositing tokens to and
/// withdrawing tokens from a user's vault.
#[derive(Accounts)]
pub struct TokenOperations<'info> {
    /// The Solana System Program (required for PDA creation and transfers).
    ///
    /// A Program type that wraps aroung System Program.
    pub system_program: Program<'info, System>,

    /// The Associated Token Program - used to manage associated token accounts i.e. where a
    /// wallet holds a specific type of token.
    ///
    /// A Program type that wraps aroung Associated Token Program.
    pub associated_token_program: Program<'info, AssociatedToken>,

    /// The Token Program used to interact with tokens that
    /// are not SOL.
    ///
    /// An Interface type that wraps around The Token Interdace allowing us
    /// to work with either the classic token program or the newer token
    /// extensions program.
    pub token_program: Interface<'info, TokenInterface>,

    /// The vault owner performing the token operation
    #[account(mut)]
    pub user: Signer<'info>,

    /// The token mint for the vault operations
    #[account(mint::token_program = token_program)]
    pub token_mint: InterfaceAccount<'info, Mint>,

    /// The user's associated token account (source/destination for transfers)
    #[account(
        mut,
        associated_token::mint = token_mint,
        associated_token::authority = user,
        associated_token::token_program = token_program,
    )]
    pub user_ata: InterfaceAccount<'info, TokenAccount>,

    /// The vault's associated token account (holds deposited tokens)
    #[account(
        mut,
        associated_token::mint = token_mint,
        associated_token::authority = vault_state_pda,
        associated_token::token_program = token_program,
    )]
    pub vault_ata: InterfaceAccount<'info, TokenAccount>,

    /// The vault state PDA that owns the vault ATA and authorizes transfers
    #[account(
        mut,
        has_one = user,
        has_one = token_mint,
        seeds = [b"vault", user.key().as_ref(), token_mint.key().as_ref()],
        bump = vault_state_pda.state_bump,
    )]
    pub vault_state_pda: Account<'info, VaultState>,
}

/// Deposits tokens into the vault
///
/// Transfers the specified amount of tokens from the user's associated token account
/// to the vault's associated token account. Updates the vault state with the new
/// stored amount and checks if automatic withdrawal should be triggered.
///
/// # Arguments
/// * `ctx` - The token operations context containing all required accounts
/// * `stored_amount` - The amount of tokens to deposit (in smallest units)
///
/// # Errors
/// Returns `InsufficientUserBalance` if the user doesn't have enough tokens
pub fn save_tokens(ctx: Context<TokenOperations>, amount_to_store: u64) -> Result<()> {
    if amount_to_store <= 0 {
        return  Err(ErrorCode::InvalidAmount.into());
    }

    // Transfer tokens from user's ATA to vault ATA
    // The user is a regular signer, so no PDA seeds needed
    transfer_tokens(
        &ctx.accounts.user_ata,
        &ctx.accounts.vault_ata,
        &amount_to_store,
        &ctx.accounts.token_mint,
        &ctx.accounts.user,
        &ctx.accounts.token_program,
        None, // User is a regular signer, not a PDA
    )
    .map_err(|_| ErrorCode::InsufficientUserBalance)?;

    // Update the vault state with the new stored amount
    // Keep the existing state_bump since we're using bump = vault_state_pda.state_bump
    ctx.accounts.vault_state_pda.amount = amount_to_store;

    check_balance(ctx)?;

    Ok(())
}

/// Withdraws tokens from the vault
///
/// Transfers the specified amount of tokens from the vault's associated token account
/// to the user's associated token account using PDA signing authority. If the vault
/// becomes empty after withdrawal, the vault ATA is automatically closed.
///
/// # Arguments
/// * `ctx` - The token operations context containing all required accounts
/// * `amount_to_withdraw` - The amount of tokens to withdraw (in smallest units)
///
/// # Errors
/// Returns `InvalidAmount` if trying to withdraw more than the vault balance
/// Returns `FailedWithdrawalTransfer` if the token transfer fails
/// Returns `FailedVaultClosure` if closing the empty vault ATA fails
pub fn withdraw_tokens(ctx: Context<TokenOperations>, amount_to_withdraw: u64) -> Result<()> {
    if ctx.accounts.vault_ata.amount < amount_to_withdraw {
        return Err(ErrorCode::InsufficientVaultBalance.into());
    }

    let token_mint = ctx.accounts.vault_state_pda.token_mint.key();
    let user_key = ctx.accounts.user.key();
    let bump = ctx.accounts.vault_state_pda.state_bump;
    // Signer seeds for PDA signing - must include the bump
    let vault_seeds: &[&[u8]] = &[
        b"vault",
        user_key.as_ref(),
        token_mint.as_ref(),
        &[bump],
    ];
    let signer_seeds = Some(vault_seeds);

    // Transfer tokens from vault ATA to user's ATA
    // The vault state PDA must sign this transfer
    transfer_tokens(
        &ctx.accounts.vault_ata,
        &ctx.accounts.user_ata,
        &amount_to_withdraw,
        &ctx.accounts.token_mint,
        &ctx.accounts.vault_state_pda.to_account_info(),
        &ctx.accounts.token_program,
        signer_seeds, // User is a regular signer, not a PDA
    )
    .map_err(|_| ErrorCode::FailedWithdrawalTransfer)?;

    if ctx.accounts.vault_ata.amount == 0 {
        close_token_account(
            &ctx.accounts.vault_ata,
            &ctx.accounts.user.to_account_info(),
            &ctx.accounts.vault_state_pda.to_account_info(),
            &ctx.accounts.token_program,
            signer_seeds,
        )
        .map_err(|_| ErrorCode::FailedVaultClosure)?;
    }

    Ok(())
}

/// Checks if the vault balance meets or exceeds the target amount
///
/// If the current vault balance is greater than or equal to the target amount
/// specified in the vault state, automatically triggers a withdrawal of the
/// target amount back to the user's wallet.
///
/// # Arguments
/// * `ctx` - The token operations context containing vault state and accounts
fn check_balance(ctx: Context<TokenOperations>) -> Result<()> {
    let amt = ctx.accounts.vault_state_pda.amount;

    if amt <= ctx.accounts.vault_ata.amount {
        withdraw_tokens(ctx, amt)?;
    }

    Ok(())
}
