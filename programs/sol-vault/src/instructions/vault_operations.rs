//! # Vault Operations Module
//! 
//! This module contains the core vault functionality for depositing and
//! withdrawing SOL. It handles SOL transfers between user wallets and
//! vault PDAs using Cross-Program Invocations (CPIs).

use anchor_lang::prelude::*;
use anchor_lang::system_program::{transfer, Transfer};
use crate::instructions::VaultState;

/// Accounts required for vault deposit and withdrawal operations
/// 
/// This context is used by both deposit_sol and withdraw_sol instructions.
/// It validates that the user owns the vault and provides access to all
/// necessary accounts for SOL transfers.
#[derive(Accounts)]
pub struct VaultOperations<'info> {
    /// The vault owner performing the operation (must sign transactions)
    #[account(mut)]
    pub user: Signer<'info>,

    /// The vault state PDA containing vault metadata and bump seeds
    /// 
    /// Validated to ensure it belongs to the signing user and contains
    /// the correct bump seeds for PDA derivation.
    #[account(
        seeds = [b"state", user.key().as_ref()],
        bump = vault_state.state_bump,
    )]
    pub vault_state: Account<'info, VaultState>,

    /// The vault PDA that holds the deposited SOL
    /// 
    /// This account receives SOL during deposits and sends SOL during withdrawals.
    /// Must be mutable for balance changes.
    #[account(
        mut,
        seeds = [b"vault", vault_state.key().as_ref()],
        bump = vault_state.vault_bump,
    )]
    pub vault: SystemAccount<'info>,

    /// The Solana System Program (required for SOL transfers)
    pub system_program: Program<'info, System>,
}

/// Deposits SOL from the user's wallet into the vault
/// 
/// This function transfers SOL from the user to the vault PDA using
/// a Cross-Program Invocation (CPI) to the System Program. After the
/// deposit, it checks if the target vault amount has been reached.
/// 
/// # Arguments
/// * `ctx` - The vault operations context containing all required accounts
/// * `amount` - The amount of SOL to deposit (in lamports)
/// 
/// # Returns
/// * `Result<()>` - Success or an error if the deposit fails
pub fn deposit_sol(ctx: Context<VaultOperations>, amount: u64) -> Result<()> {
    let program_id = ctx.accounts.system_program.to_account_info();
    let from_pubkey = ctx.accounts.user.to_account_info();
    let to_pubkey = ctx.accounts.vault.to_account_info();

    // Create CPI context for the SOL transfer
    let cpi_context = CpiContext::new(
        program_id,
        Transfer {
            from: from_pubkey,
            to: to_pubkey,
        },
    );

    // Execute the SOL transfer
    transfer(cpi_context, amount)?;

    // Check if target amount has been reached (may trigger automatic withdrawal)
    check_balance(ctx)?;

    Ok(())
}

/// Withdraws SOL from the vault back to the user's wallet
/// 
/// This function transfers SOL from the vault PDA to the user's wallet.
/// Since the vault is a PDA, it uses PDA signing authority to authorize
/// the transfer through a Cross-Program Invocation with signer seeds.
/// 
/// # Arguments
/// * `ctx` - The vault operations context containing all required accounts
/// * `amount` - The amount of SOL to withdraw (in lamports)
/// 
/// # Returns
/// * `Result<()>` - Success or an error if the withdrawal fails
pub fn withdraw_sol(ctx: Context<VaultOperations>, amount: u64) -> Result<()> {
    let program_id = ctx.accounts.system_program.to_account_info();

    let from_pubkey = ctx.accounts.vault.to_account_info();
    let to_pubkey = ctx.accounts.user.to_account_info();

    // Create signer seeds for PDA authorization
    let seeds = &[
        b"vault".as_ref(),
        ctx.accounts.vault_state.to_account_info().key.as_ref(),
        &[ctx.accounts.vault_state.vault_bump],
    ];
    let signer_seeds = &[&seeds[..]];
    
    // Create CPI context with PDA signer
    let cpi_context = CpiContext::new_with_signer(
        program_id,
        Transfer {
            from: from_pubkey,
            to: to_pubkey,
        },
        signer_seeds,
    );

    // Execute the SOL transfer using PDA authority
    transfer(cpi_context, amount)?;

    Ok(())
}

/// Checks the vault balance and triggers automatic withdrawal if target reached
/// 
/// This internal function compares the vault's current SOL balance against
/// the target amount stored in vault state. If the target is reached or exceeded,
/// it automatically withdraws the target amount back to the user.
/// 
/// # Arguments
/// * `ctx` - The vault operations context containing all required accounts
/// 
/// # Returns
/// * `Result<()>` - Success or an error if balance check fails
fn check_balance(ctx: Context<VaultOperations>) -> Result<()> {
    let amt = ctx.accounts.vault_state.amount;

    if amt <= **ctx.accounts.vault.lamports.borrow() {
        withdraw_sol(ctx, amt)?;
    }

    Ok(())
}