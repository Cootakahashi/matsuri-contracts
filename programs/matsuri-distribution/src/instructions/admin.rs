use anchor_lang::prelude::*;
use crate::state::DistributionConfig;
use crate::errors::DistributionError;
use crate::constants::*;

pub fn pause(ctx: Context<AdminAction>) -> Result<()> {
    ctx.accounts.config.is_paused = true;
    msg!("Distribution system PAUSED");
    Ok(())
}

pub fn unpause(ctx: Context<AdminAction>) -> Result<()> {
    ctx.accounts.config.is_paused = false;
    msg!("Distribution system UNPAUSED");
    Ok(())
}

#[derive(Accounts)]
pub struct AdminAction<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(
        mut,
        seeds = [DISTRIBUTION_CONFIG_SEED],
        bump = config.bump,
        has_one = authority @ DistributionError::Unauthorized,
    )]
    pub config: Account<'info, DistributionConfig>,
}
