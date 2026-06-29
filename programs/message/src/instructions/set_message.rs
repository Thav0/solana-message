use anchor_lang::prelude::*;

use crate::{constants::*, error::ErrorCode, state::Message};

#[derive(Accounts)]
pub struct SetMessage<'info> {
    #[account(
        mut,
        seeds = [MESSAGE_SEED, authority.key().as_ref()],
        bump,
        has_one = authority @ ErrorCode::Unauthorized,
    )]
    pub message: Account<'info, Message>,
    pub authority: Signer<'info>,
}

pub fn handle_set_message(ctx: Context<SetMessage>, content: String) -> Result<()> {
    require!(
        content.len() as u64 <= MAX_CONTENT_LEN,
        ErrorCode::MessageTooLong,
    );

    ctx.accounts.message.content = content;
    msg!("Message updated to: {}", ctx.accounts.message.content);
    Ok(())
}
