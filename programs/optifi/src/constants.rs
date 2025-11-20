use anchor_lang::prelude::*;

#[constant]
pub const VAULT_SEED: &[u8] = b"vault";

#[constant]
pub const USER_SHARE_SEED: &[u8] = b"user_share";

// discriminator(8) + Pubkey(32)*4 + u64(8)*2 + u64(8) + bool(1) + u8(1)
pub const VAULT_LEN: usize = 8 + 32 + 32 + 32 + 32 + 8 + 8 + 8 + 1 + 1;

pub const USER_SHARE_LEN: usize = 8 + 32 + 32 + 8 + 8 + 8 + 1;