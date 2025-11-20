use anchor_lang::prelude::*;
use anchor_spl::token::{Mint, Token, TokenAccount};
use anchor_spl::associated_token::AssociatedToken;
use crate::state::vault::Vault; // Import your state struct
use crate::constants::*;

#[derive(Accounts)]
pub struct InitializeVault<'info> {
    #[account(mut)]
    pub signer: Signer<'info>,
    // 2. The Token we are initializing this vault for (e.g., USDC or Wrapped SOL)
    pub token_mint: Account<'info, Mint>,

    // 3. The Vault State PDA
    // We include token_mint in seeds so we can have one vault per token type.
    #[account(
        init,
        payer = signer,
        space = VAULT_LEN, 
        seeds = [VAULT_SEED, token_mint.key().as_ref()],
        bump
    )]
    pub vault: Account<'info, Vault>,

    // 4. The Vault's Treasury (where funds will be stored)
    // This creates a standard Associated Token Account (ATA) owned by the Vault PDA.
    #[account(
        init,
        payer = signer,
        associated_token::mint = token_mint,
        associated_token::authority = vault, // <--- The Vault PDA owns the funds!
    )]
    pub treasury: Account<'info, TokenAccount>,

    // 5. System Programs
    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub rent: Sysvar<'info, Rent>,
}

pub fn handler(
    ctx: Context<InitializeVault>, 
    ai_authority: Pubkey, 
    management_fee_bps: u64
) -> Result<()> {
    let vault = &mut ctx.accounts.vault;

    // Set the initial state
    vault.authority = ctx.accounts.signer.key();
    vault.ai_authority = ai_authority; // The off-chain bot's address
    vault.token_mint = ctx.accounts.token_mint.key();
    vault.treasury = ctx.accounts.treasury.key();
    
    vault.total_shares = 0;
    vault.total_assets = 0;
    vault.management_fees_bps = management_fee_bps;
    vault.is_paused = false;
    vault.bump = ctx.bumps.vault; // Store bump to sign future transactions automatically

    msg!("Vault initialized for mint: {}", ctx.accounts.token_mint.key());
    Ok(())
}