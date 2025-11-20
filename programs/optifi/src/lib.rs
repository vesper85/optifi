use anchor_lang::prelude::*;

// modules
pub mod constants;
pub mod instructions;
pub mod interface;
pub mod state;

use instructions::*;

declare_id!("CDDb5F916pWjevQ97tMEM5Zs5XCAfacZjqQXuaCtdFGL");

/// CHECK:asdfasd
#[program]
pub mod optifi {

    use super::*;

    // Phase 2: Vault Initialization
    pub fn initialize_vault(
        ctx: Context<InitializeVault>,
        ai_authority: Pubkey,
        management_fee_bps: u64,
    ) -> Result<()> {
        initialize_vault::handler(ctx, ai_authority, management_fee_bps)
    }

    // Phase 2: Deposit
    pub fn deposit(ctx: Context<Deposit>, amount: u64) -> Result<()> {
        deposit::handler(ctx, amount)
    }

    // Phase 3: Withdraw
    pub fn withdraw(ctx: Context<Withdraw>, share_amount: u64) -> Result<()> {
        withdraw::handler(ctx, share_amount)
    }

    pub fn rebalance(ctx: Context<Rebalance>, fake_profit_amount: u64) -> Result<()> {
        rebalance::handler(ctx, fake_profit_amount)
    }

    pub fn pause(ctx: Context<PauseVault>) -> Result<()> {
        admin::pause_handler(ctx)
    }

    pub fn resume(ctx: Context<PauseVault>) -> Result<()> {
        admin::resume_handler(ctx)
    }
}

#[error_code]
pub enum ErrorCode {
    #[msg("Deposit amount must be greater than zero.")]
    DepositAmountZero,
    #[msg("The calculated share amount is too small. Deposit more funds.")]
    DepositTooSmall,
    #[msg("The vault is currently paused by the administrator.")]
    VaultPaused,
    #[msg("The withdrawal lock period has not elapsed.")]
    LockPeriodNotElapsed,
    #[msg("You are not authorized to perform this action.")]
    UnauthorizedAdmin,
    #[msg("Only the authorized AI Agent can call this function.")]
    UnauthorizedAI,
    #[msg("You are not authorized to perform this action.")]
    UnauthorizedUser,
}
