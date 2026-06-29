use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct Message {
    pub authority: Pubkey,
    #[max_len(200)]
    pub content: String,
}
