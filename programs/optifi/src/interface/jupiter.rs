use anchor_lang::prelude::*;

#[derive(Accounts)]
pub struct CreateIncreasePositionMarketRequest<'info> {
    /// CHECK: The User/Vault Owner (Signer)
    #[account(mut)]
    pub owner: AccountInfo<'info>,

    /// CHECK: The Funding Account (Vault Treasury)
    #[account(mut)]
    pub funding_account: AccountInfo<'info>,

    /// CHECK: The Jupiter Perpetuals Program
    pub perpetuals: AccountInfo<'info>,

    /// CHECK: The Liquidity Pool (e.g. JLP Pool)
    #[account(mut)]
    pub pool: AccountInfo<'info>,

    /// CHECK: Position Account (PDA: ["position", owner, pool, custody, side])
    #[account(mut)]
    pub position: AccountInfo<'info>,

    /// CHECK: Position Request Account (PDA: ["position_request", owner, pool, position])
    #[account(mut)]
    pub position_request: AccountInfo<'info>,

    /// CHECK: Position Request ATA (PDA)
    #[account(mut)]
    pub position_request_ata: AccountInfo<'info>,

    /// CHECK: Custody Account (Token A)
    #[account(mut)]
    pub custody: AccountInfo<'info>,

    /// CHECK: Custody Oracle (Doves)
    pub custody_doves_price_account: AccountInfo<'info>,

    /// CHECK: Custody Oracle (Pyth)
    pub custody_pythnet_price_account: AccountInfo<'info>,

    /// CHECK: Collateral Custody Account (Token B)
    #[account(mut)]
    pub collateral_custody: AccountInfo<'info>,

    /// CHECK: Collateral Custody Oracle (Doves)
    pub collateral_custody_doves_price_account: AccountInfo<'info>,

    /// CHECK: Collateral Custody Oracle (Pyth)
    pub collateral_custody_pythnet_price_account: AccountInfo<'info>,

    /// CHECK: Collateral Custody Token Account
    #[account(mut)]
    pub collateral_custody_token_account: AccountInfo<'info>,

    /// CHECK: Desired Mint (e.g. SOL Mint)
    pub desired_mint: AccountInfo<'info>,

    /// CHECK: Referral (Optional)
    pub referral: Option<AccountInfo<'info>>,

    /// CHECK: Token Program
    pub token_program: AccountInfo<'info>,

    /// CHECK: Associated Token Program
    pub associated_token_program: AccountInfo<'info>,

    /// CHECK: System Program
    pub system_program: AccountInfo<'info>,

    /// CHECK: Event Authority
    pub event_authority: AccountInfo<'info>,

    /// CHECK: The Jupiter Program itself
    pub program: AccountInfo<'info>,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub struct CreateIncreasePositionMarketRequestParams {
    pub size_usd_delta: u64,
    pub collateral_token_delta: u64,
    pub side: Side,
    pub price_slippage: u64,
    pub jupiter_minimum_out: Option<u64>,
    pub counter: u64,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, PartialEq)]
pub enum Side {
    None,
    Long,
    Short,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, PartialEq)]
pub enum RequestType {
    Market,
    Trigger,
}
