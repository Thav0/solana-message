use anchor_lang::prelude::*;

use crate::{constants::*, state::Message};

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    #[account(
        init,
        payer = payer,
        space = 8 + Message::INIT_SPACE,
        seeds = [MESSAGE_SEED, payer.key().as_ref()],
        bump
    )]
    pub message: Account<'info, Message>,
    pub system_program: Program<'info, System>,
}

pub fn handle_initialize(ctx: Context<Initialize>) -> Result<()> {
    let message = &mut ctx.accounts.message;
    message.authority = ctx.accounts.payer.key();
    message.content = String::new();
    msg!("Message account initialized for {}", message.authority);
    Ok(())
}
