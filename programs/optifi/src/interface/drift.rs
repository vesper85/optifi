use anchor_lang::prelude::*;

#[derive(Accounts)]
pub struct InitializeUserStats<'info> {
    /// CHECK: Drift User Stats Account (PDA)
    #[account(mut)]
    pub user_stats: AccountInfo<'info>,

    /// CHECK: Drift State Account
    pub state: AccountInfo<'info>,

    /// CHECK: The Authority (Our Vault PDA)
    pub authority: Signer<'info>,

    /// CHECK: The Payer
    #[account(mut)]
    pub payer: Signer<'info>,

    /// CHECK: Solana Rent Sysvar
    pub rent: AccountInfo<'info>,

    /// CHECK: Solana System Program
    pub system_program: AccountInfo<'info>,
}

/// Accounts required for the `initializeUser` instruction on Drift
#[derive(Accounts)]
pub struct InitializeUser<'info> {
    /// CHECK: Drift User Account (PDA)
    #[account(mut)]
    pub user: AccountInfo<'info>,

    /// CHECK: Drift User Stats Account (PDA)
    #[account(mut)]
    pub user_stats: AccountInfo<'info>,

    /// CHECK: Drift State Account
    pub state: AccountInfo<'info>,

    /// CHECK: The Authority (Our Vault PDA)
    pub authority: Signer<'info>,

    /// CHECK: The Payer
    #[account(mut)]
    pub payer: Signer<'info>,

    /// CHECK: Solana Rent Sysvar
    pub rent: AccountInfo<'info>,

    /// CHECK: Solana System Program
    pub system_program: AccountInfo<'info>,
}

/// Accounts required for the `placePerpOrder` instruction on Drift
#[derive(Accounts)]
pub struct PlacePerpOrder<'info> {
    /// CHECK: The Drift State Account
    pub state: AccountInfo<'info>,

    /// CHECK: The Drift User Account
    #[account(mut)]
    pub user: AccountInfo<'info>,

    /// CHECK: Our Vault PDA
    pub authority: Signer<'info>,
}

// --- PARAMS STRUCTS ---

#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub struct InitializeUserParams {
    pub sub_account_id: u16,
    pub name: [u8; 32],
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub struct OrderParams {
    pub order_type: OrderType,
    pub market_type: MarketType,
    pub direction: PositionDirection,
    pub user_order_id: u8,
    pub base_asset_amount: u64,
    pub price: u64,
    pub market_index: u16,
    pub reduce_only: bool,
    pub post_only: PostOnlyParam,
    pub immediate_or_cancel: bool,
    pub max_ts: Option<i64>,
    pub trigger_price: Option<u64>,
    pub trigger_condition: OrderTriggerCondition,
    pub oracle_price_offset: Option<i32>,
    pub auction_duration: Option<u8>,
    pub auction_start_price: Option<i64>,
    pub auction_end_price: Option<i64>,
}

// --- ENUMS ---

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq)]
pub enum OrderType {
    Market,
    Limit,
    TriggerMarket,
    TriggerLimit,
    Oracle,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq)]
pub enum MarketType {
    Spot,
    Perp,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq)]
pub enum PositionDirection {
    Long,
    Short,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq)]
pub enum PostOnlyParam {
    None,
    MustPostOnly,
    TryPostOnly,
    Slide,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq)]
pub enum OrderTriggerCondition {
    Above,
    Below,
    TriggeredAbove,
    TriggeredBelow,
}

// --- HELPERS ---

impl Default for OrderParams {
    fn default() -> Self {
        Self {
            order_type: OrderType::Market,
            market_type: MarketType::Perp,
            direction: PositionDirection::Long,
            user_order_id: 0,
            base_asset_amount: 0,
            price: 0,
            market_index: 0,
            reduce_only: false,
            post_only: PostOnlyParam::None,
            immediate_or_cancel: false,
            max_ts: None,
            trigger_price: None,
            trigger_condition: OrderTriggerCondition::Above,
            oracle_price_offset: None,
            auction_duration: None,
            auction_start_price: None,
            auction_end_price: None,
        }
    }
}
