use anchor_lang::prelude::*;

#[account]
pub struct Vault {
    pub authority: Pubkey,
    pub ai_authority: Pubkey,
    pub token_mint: Pubkey,
    pub treasury: Pubkey,
    pub total_assets: u64,
    pub total_shares: u64,
    pub management_fees_bps: u64,
    pub is_paused: bool,
    pub bump: u8,
}
