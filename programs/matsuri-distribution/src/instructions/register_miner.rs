use anchor_lang::prelude::*;
use crate::state::{DistributionConfig, MinerAccount};
use crate::constants::*;
use crate::errors::DistributionError;

/// マイナー登録（ウォレット署名）
pub fn handler(ctx: Context<RegisterMiner>) -> Result<()> {
    let config = &mut ctx.accounts.config;
    let miner = &mut ctx.accounts.miner_account;

    miner.owner = ctx.accounts.owner.key();
    miner.total_earned = 0;
    miner.pending_rewards = 0;
    miner.current_epoch_score = 0;
    miner.last_update_epoch = config.current_epoch;
    miner.bump = ctx.bumps.miner_account;

    config.total_miners = config.total_miners
        .checked_add(1)
        .ok_or(DistributionError::MathOverflow)?;

    msg!("Miner registered: {}", ctx.accounts.owner.key());
    Ok(())
}

#[derive(Accounts)]
pub struct RegisterMiner<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,

    #[account(
        mut,
        seeds = [DISTRIBUTION_CONFIG_SEED],
        bump = config.bump,
    )]
    pub config: Account<'info, DistributionConfig>,

    #[account(
        init,
        payer = owner,
        space = 8 + MinerAccount::INIT_SPACE,
        seeds = [MINER_SEED, owner.key().as_ref()],
        bump,
    )]
    pub miner_account: Account<'info, MinerAccount>,

    pub system_program: Program<'info, System>,
}
