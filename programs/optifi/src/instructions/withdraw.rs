use crate::constants::{USER_SHARE_SEED, VAULT_SEED};
use crate::state::{UserShare, Vault};
use crate::ErrorCode;
use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer};

// TBD: Lock duration. Using 30 days (30 * 24 * 60 * 60 seconds) as an example.
const LOCK_DURATION_SECONDS: i64 = 30 * 24 * 60 * 60;
// TBD: Early withdrawal fee. Using 50 basis points (0.5%)
const EARLY_WITHDRAWAL_FEE_BPS: u64 = 50;

#[derive(Accounts)]
#[instruction(share_amount: u64)]
pub struct Withdraw<'info> {
    // 1. User/Signer Accounts
    #[account(mut)]
    pub user: Signer<'info>,

    // The user's ATA where tokens will be sent back
    #[account(mut)]
    /// CHECK: The user's destination account is validated by CPI constraints
    pub user_token_account: Account<'info, TokenAccount>,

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

    // 3. User Share Account
    #[account(
        mut,
        seeds = [USER_SHARE_SEED, vault.key().as_ref(), user.key().as_ref()],
        bump = user_share_account.bump,
        constraint = user_share_account.owner == user.key() @ ErrorCode::UnauthorizedUser
    )]
    pub user_share_account: Account<'info, UserShare>,

    // 4. Fee Account (Dedicated TBD Fee Address)
    // This is the account where the management fees and early withdrawal fees will be collected.
    // Assuming a separate token account exists and is initialized.
    #[account(mut)]
    /// CHECK: This account is managed by the admin/protocol for fee collection.
    pub fee_treasury: Account<'info, TokenAccount>,

    // 5. CPI Programs
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
    // Clock is needed to check the lock duration
    pub clock: Sysvar<'info, Clock>,
}

pub fn handler(ctx: Context<Withdraw>, share_amount: u64) -> Result<()> {
    let vault = &mut ctx.accounts.vault;
    let user_share = &mut ctx.accounts.user_share_account;

    // --- 1. Basic Checks ---
    require_gt!(share_amount, 0, ErrorCode::DepositAmountZero); // Using DepositAmountZero generically for now
    require_gte!(
        user_share.share_balance,
        share_amount,
        ErrorCode::DepositTooSmall
    ); // Shares must be >= requested amount

    // Calculate the current share price (Assets per Share)
    // Note: We use checked_div to handle potential overflow and avoid runtime errors.
    let share_price = vault
        .total_assets
        .checked_div(vault.total_shares)
        .unwrap_or(0); // If total_shares is 0, price is 0 (shouldn't happen here)

    // Calculate the gross token amount to withdraw (before fees)
    let mut gross_token_amount = share_amount.checked_mul(share_price).unwrap_or(0);

    // --- 2. Lockup and Early Fee Calculation ---
    let time_since_deposit = ctx
        .accounts
        .clock
        .unix_timestamp
        .checked_sub(user_share.deposit_ts)
        .unwrap();

    let mut early_withdrawal_fee: u64 = 0;
    let lockup_elapsed = time_since_deposit >= LOCK_DURATION_SECONDS;

    if !lockup_elapsed {
        msg!("Lock period not elapsed. Charging early withdrawal fee.");
        // Fee = Gross Amount * Fee BPS / 10,000
        early_withdrawal_fee = (gross_token_amount as u128)
            .checked_mul(EARLY_WITHDRAWAL_FEE_BPS as u128)
            .and_then(|v| v.checked_div(10_000))
            .unwrap_or(0) as u64;

        require_gt!(early_withdrawal_fee, 0, ErrorCode::DepositTooSmall);
    }

    // --- 3. Fee Deduction and Final Amounts ---
    let net_transfer_amount = gross_token_amount
        .checked_sub(early_withdrawal_fee)
        .unwrap();

    // --- 4. Prepare CPI Signer Seeds (Vault PDA) ---
    // The vault PDA is the authority of the treasury account and must sign the transfer out.
    let vault_seeds = &[VAULT_SEED, vault.token_mint.as_ref(), &[vault.bump]];
    let signer_seeds = &[&vault_seeds[..]];

    // --- 5. CPI: Transfer tokens from Vault treasury to user and fee account ---

    // A. Transfer to Fee Account (if fee > 0)
    if early_withdrawal_fee > 0 {
        let fee_cpi_accounts = Transfer {
            from: ctx.accounts.treasury.to_account_info(),
            to: ctx.accounts.fee_treasury.to_account_info(),
            authority: vault.to_account_info(), // Vault PDA is the authority
        };
        let fee_cpi_ctx = CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            fee_cpi_accounts,
            signer_seeds, // PDA Signs the Fee transfer
        );
        token::transfer(fee_cpi_ctx, early_withdrawal_fee)?;
        msg!(
            "Transferred {} tokens to fee treasury.",
            early_withdrawal_fee
        );
    }

    // B. Transfer Net amount to User
    let user_cpi_accounts = Transfer {
        from: ctx.accounts.treasury.to_account_info(),
        to: ctx.accounts.user_token_account.to_account_info(),
        authority: vault.to_account_info(), // Vault PDA is the authority
    };
    let user_cpi_ctx = CpiContext::new_with_signer(
        ctx.accounts.token_program.to_account_info(),
        user_cpi_accounts,
        signer_seeds, // PDA Signs the Net transfer
    );
    token::transfer(user_cpi_ctx, net_transfer_amount)?;

    msg!("Transferred {} net tokens to user.", net_transfer_amount);

    // --- 6. Update State ---

    // Update UserShare account
    user_share.share_balance = user_share.share_balance.checked_sub(share_amount).unwrap();

    // Update Vault state
    vault.total_shares = vault.total_shares.checked_sub(share_amount).unwrap();
    vault.total_assets = vault.total_assets.checked_sub(gross_token_amount).unwrap(); // Deduct gross amount

    // If user share balance is zero, you might want to close the account and refund rent
    // For now, we will leave this step out for simplicity, but it's good practice.

    Ok(())
}
