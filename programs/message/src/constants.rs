use anchor_lang::prelude::*;

#[constant]
pub const MESSAGE_SEED: &[u8] = b"message";

#[constant]
pub const MAX_CONTENT_LEN: u64 = 200;
