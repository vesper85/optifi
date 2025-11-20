use crate::constants::VAULT_SEED;
use crate::state::Vault;
use crate::ErrorCode;
use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer};

#[derive(Accounts)]
pub struct Rebalance<'info> {
    #[account(mut)]
    pub ai_agent: Signer<'info>, // The Agent paying the "profit"

    #[account(
        mut,
        seeds = [VAULT_SEED, vault.token_mint.key().as_ref()],
        bump = vault.bump,
        constraint = vault.ai_authority == ai_agent.key() @ ErrorCode::UnauthorizedAI,
        has_one = treasury
    )]
    pub vault: Account<'info, Vault>,

    #[account(mut)]
    pub treasury: Account<'info, TokenAccount>, // The Vault's holding account

    #[account(mut)]
    pub ai_token_account: Account<'info, TokenAccount>, // Source of the "Simulated Yield"

    pub token_program: Program<'info, Token>,
}

pub fn handler(ctx: Context<Rebalance>, fake_profit_amount: u64) -> Result<()> {
    // 1. Transfer the "Profit" from AI to Vault
    // This simulates the strategy returning capital + profit to the vault
    let cpi_accounts = Transfer {
        from: ctx.accounts.ai_token_account.to_account_info(),
        to: ctx.accounts.treasury.to_account_info(),
        authority: ctx.accounts.ai_agent.to_account_info(),
    };

    let cpi_ctx = CpiContext::new(ctx.accounts.token_program.to_account_info(), cpi_accounts);
    token::transfer(cpi_ctx, fake_profit_amount)?;

    // 2. Update Vault State
    // We increase total_assets. Since shares didn't change, the Share Price goes UP.
    let vault = &mut ctx.accounts.vault;
    vault.total_assets = vault.total_assets.checked_add(fake_profit_amount).unwrap();

    msg!(
        "🤖 AI Rebalance: Injected {} simulated profit. New Total Assets: {}",
        fake_profit_amount,
        vault.total_assets
    );

    Ok(())
}
