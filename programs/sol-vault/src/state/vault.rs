use anchor_lang::prelude::*;

/// Represents the state of a token vault
///
/// This account stores the vault's configuration, target amount, and metadata.
/// It's created as a PDA using seeds `["vault", user_pubkey, token_mint]`.
#[account]
#[derive(InitSpace)]
pub struct VaultState {
    /// The target token amount (in smallest units) that should be stored in the vault
    ///
    /// When this amount is reached through deposits, the vault will trigger
    /// automatic withdrawal back to the user's wallet.
    pub amount: u64,

    /// Bump for this vault_state PDA
    pub state_bump: u8,

    /// The mint address of the token stored in this vault
    pub token_mint: Pubkey,

    /// The vault owner who can perform deposit and withdrawal operations
    pub user: Pubkey,
}