//! # Error Codes
//!
//! This module defines all custom error codes used by the token vault program.
//! Each error provides a descriptive message explaining what went wrong
//! during program execution.
use anchor_lang::prelude::*;

/// Custom error codes for the token vault program.
///
/// These errors cover various failure scenarios including insufficient
/// balances, invalid inputs, and token transfer failures. Each error
/// includes a user-friendly message that can be displayed to users.
#[error_code]
pub enum ErrorCode {
    #[msg("Insufficient token balance in user's account")]
    InsufficientUserBalance,

    #[msg("Insufficient token balance in vault account")]
    InsufficientVaultBalance,

    #[msg("Invalid token mint - does not match vault token mint")]
    InvalidTokenMint,

    #[msg("Amount must be greater than zero")]
    InvalidAmount,

    #[msg("Failed to transfer tokens to vault")]
    FailedDepositTransfer,

    #[msg("Failed to close vault account")]
    FailedVaultClosure,

    #[msg("Failed to transfer tokens from vault")]
    FailedWithdrawalTransfer,

    #[msg("Failed to close vault during withdrawal")]
    FailedWithdrawalClosure,
}
