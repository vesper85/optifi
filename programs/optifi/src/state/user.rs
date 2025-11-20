use anchor_lang::prelude::*;

#[account]
pub struct UserShare {
    pub owner: Pubkey,           
    pub vault: Pubkey,            
    pub share_balance: u64,      
    pub deposit_ts: i64,         
    pub bump: u8,
}