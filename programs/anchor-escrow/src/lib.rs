pub mod constants;
pub mod error;
pub mod instructions;
pub mod state;

use anchor_lang::prelude::*;

pub use constants::*;
pub use instructions::make::*;
pub use instructions::take::*;
pub use instructions::refund::*;
pub use state::*;

declare_id!("8FchkHxpkMguXWBThfz9dxBnrgBNCN69jGtBysEmFUKN");

#[program]
pub mod anchor_escrow {
    use super::*;

    pub fn make(ctx: Context<Make>, receive: u64,amount: u64, id: u64) -> Result<()> {
        ctx.accounts.handler(ctx.bumps.escrow, receive, amount, id)
    }
    
    pub fn take(ctx: Context<Take>, id: u64) -> Result<()> {
        ctx.accounts.handler(id)
    }
    
    pub fn refund(ctx: Context<Refund>, id: u64) -> Result<()> {
        ctx.accounts.handler(id)
    }
}
