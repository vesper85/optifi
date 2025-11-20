use crate::constants::VAULT_SEED;
use crate::state::Vault;
use crate::ErrorCode;
use anchor_lang::prelude::*;

#[derive(Accounts)]
pub struct PauseVault<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(
        mut,
        seeds = [VAULT_SEED, vault.token_mint.key().as_ref()],
        bump = vault.bump,
        has_one = authority @ ErrorCode::UnauthorizedAdmin // Check if signer is the admin
    )]
    pub vault: Account<'info, Vault>,
}

pub fn pause_handler(ctx: Context<PauseVault>) -> Result<()> {
    let vault = &mut ctx.accounts.vault;
    vault.is_paused = true;
    msg!("⚠️ Vault has been PAUSED by admin.");
    Ok(())
}

pub fn resume_handler(ctx: Context<PauseVault>) -> Result<()> {
    let vault = &mut ctx.accounts.vault;
    vault.is_paused = false;
    msg!("✅ Vault has been RESUMED by admin.");
    Ok(())
}
