use anchor_lang::prelude::*;
use anchor_spl::token::{self, Mint, Token, TokenAccount, Transfer};
use crate::state::{Vault, UserShare};
use crate::constants::{VAULT_SEED, USER_SHARE_SEED, USER_SHARE_LEN};

use crate::ErrorCode;

#[derive(Accounts)]
#[instruction(amount: u64)]
pub struct Deposit<'info> {
    // 1. User/Signer Accounts
    #[account(mut)]
    pub user: Signer<'info>, // The user depositing funds

    #[account(mut)]
    /// CHECK: The user's token account is verified by Anchor's CPI checks
    pub user_token_account: Account<'info, TokenAccount>, // User's ATA holding the deposited token

    // 2. Vault Accounts
    #[account(
        mut,
        seeds = [VAULT_SEED, vault.token_mint.key().as_ref()],
        bump = vault.bump,
        has_one = treasury
    )]
    pub vault: Account<'info, Vault>,

    #[account(mut)]
    pub treasury: Account<'info, TokenAccount>, // The Vault's PDA-owned treasury

    // 3. UserShare PDA (Conditional Initialization)
    // Create the UserShare account if it doesn't exist. Seeds are unique per user per vault.
    #[account(
        init_if_needed,
        payer = user,
        space = 8 + USER_SHARE_LEN,
        seeds = [
            USER_SHARE_SEED, 
            vault.key().as_ref(), // Use the Vault's key as a seed
            user.key().as_ref() // Use the User's key as a seed
        ],
        bump
    )]
    pub user_share_account: Account<'info, UserShare>,

    // 4. CPI Programs
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}

pub fn handler(ctx: Context<Deposit>, amount: u64) -> Result<()> {
    // --- 1. CPI: Transfer tokens from user to vault treasury ---
    
    // Check if amount is non-zero
    require_gt!(amount, 0, ErrorCode::DepositAmountZero); 

    let cpi_accounts = Transfer {
        from: ctx.accounts.user_token_account.to_account_info(),
        to: ctx.accounts.treasury.to_account_info(),
        authority: ctx.accounts.user.to_account_info(), // User is the signer/authority
    };
    let cpi_program = ctx.accounts.token_program.to_account_info();
    let cpi_ctx = CpiContext::new(cpi_program, cpi_accounts);
    
    // Transfer the SPL tokens
    token::transfer(cpi_ctx, amount)?; //

    // --- 2. Calculate Shares to Mint ---
    let vault = &mut ctx.accounts.vault;
    let user_share = &mut ctx.accounts.user_share_account;
    let shares_to_mint: u64;

    if vault.total_shares == 0 {
        // First depositor: 1 share = 1 token
        shares_to_mint = amount;
    } else {
        // Subsequent depositors: Use the current exchange rate (Total Assets / Total Shares)
        // Shares = (Deposit Amount * Total Shares) / Total Assets
        
        // Use a safe math library for production (e.g., checked multiplication/division)
        shares_to_mint = (amount as u128)
            .checked_mul(vault.total_shares as u128)
            .and_then(|v| v.checked_div(vault.total_assets as u128))
            .unwrap_or(0) as u64;

        require_gt!(shares_to_mint, 0, ErrorCode::DepositTooSmall);
    }

    // --- 3. Update State ---

    // A. Initialize UserShare if needed
    if user_share.share_balance == 0 {
        user_share.owner = ctx.accounts.user.key();
        user_share.vault = vault.key();
        user_share.deposit_ts = Clock::get()?.unix_timestamp; // Record deposit time for lockup
        user_share.bump = ctx.bumps.user_share_account;
    }
    
    // B. Update balances
    user_share.share_balance = user_share.share_balance.checked_add(shares_to_mint).unwrap();
    vault.total_shares = vault.total_shares.checked_add(shares_to_mint).unwrap();
    vault.total_assets = vault.total_assets.checked_add(amount).unwrap();

    msg!("Deposited {} tokens, minted {} shares.", amount, shares_to_mint);

    Ok(())
}