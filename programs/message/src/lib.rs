pub mod constants;
pub mod error;
pub mod instructions;
pub mod state;

use anchor_lang::prelude::*;

pub use constants::*;
pub use instructions::*;
pub use state::*;

declare_id!("99ov6ZRYrY3c7Bcsogd2WYjwygaF2cDikg6Hw26DxvL4");

#[program]
pub mod message {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        crate::instructions::initialize::handle_initialize(ctx)
    }

    pub fn set_message(ctx: Context<SetMessage>, content: String) -> Result<()> {
        crate::instructions::set_message::handle_set_message(ctx, content)
    }
}
