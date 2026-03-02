use anchor_lang::prelude::*;
use anchor_spl::token::{Mint, Token, TokenAccount};
use crate::state::{DistributionConfig, EpochState};
use crate::constants::*;
use crate::errors::DistributionError;

/// 分配設定の初期化（1回のみ）
/// genesis_timestamp 以降に advance_epoch で最初のエポックが開始される。
pub fn handler(
    ctx: Context<Initialize>,
    genesis_timestamp: i64,
    epoch_duration_seconds: i64,
) -> Result<()> {
    let config = &mut ctx.accounts.config;
    config.authority = ctx.accounts.authority.key();
    config.reward_mint = ctx.accounts.reward_mint.key();
    config.vault = ctx.accounts.vault.key();
    config.total_pool = TOTAL_MINING_POOL;
    config.epoch_duration_seconds = epoch_duration_seconds;
    config.genesis_timestamp = genesis_timestamp;
    config.halving_factor = HALVING_FACTOR_BP;
    config.current_epoch = 0;
    config.total_distributed = 0;
    config.total_score = 0;
    config.total_miners = 0;
    config.is_paused = false;
    config.bump = ctx.bumps.config;

    msg!(
        "Distribution config initialized. Genesis: {}, Pool: {} lamports",
        genesis_timestamp,
        TOTAL_MINING_POOL,
    );
    Ok(())
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(
        init,
        payer = authority,
        space = 8 + DistributionConfig::INIT_SPACE,
        seeds = [DISTRIBUTION_CONFIG_SEED],
        bump,
    )]
    pub config: Account<'info, DistributionConfig>,

    pub reward_mint: Account<'info, Mint>,

    #[account(
        init,
        payer = authority,
        token::mint = reward_mint,
        token::authority = config,
        seeds = [DISTRIBUTION_VAULT_SEED],
        bump,
    )]
    pub vault: Account<'info, TokenAccount>,

    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}
