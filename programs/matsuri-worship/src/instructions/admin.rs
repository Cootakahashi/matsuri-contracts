use anchor_lang::prelude::*;
use crate::state::WorshipConfig;
use crate::errors::WorshipError;
use crate::constants::*;

pub fn pause(ctx: Context<AdminAction>) -> Result<()> {
    ctx.accounts.config.is_paused = true;
    msg!("Worship Engine PAUSED");
    Ok(())
}

pub fn unpause(ctx: Context<AdminAction>) -> Result<()> {
    ctx.accounts.config.is_paused = false;
    msg!("Worship Engine UNPAUSED");
    Ok(())
}

pub fn update_omikuji(ctx: Context<AdminAction>, probabilities: [u16; 5]) -> Result<()> {
    ctx.accounts.config.omikuji_probabilities = probabilities;
    msg!("Omikuji probabilities updated");
    Ok(())
}

#[derive(Accounts)]
pub struct AdminAction<'info> {
    pub authority: Signer<'info>,

    #[account(
        mut,
        seeds = [WORSHIP_CONFIG_SEED],
        bump = config.bump,
        has_one = authority @ WorshipError::Unauthorized,
    )]
    pub config: Account<'info, WorshipConfig>,
}
