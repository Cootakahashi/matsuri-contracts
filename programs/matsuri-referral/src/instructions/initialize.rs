use anchor_lang::prelude::*;
use anchor_spl::token::{Mint, Token, TokenAccount};
use crate::state::EnConfig;
use crate::constants::*;

/// En-Mining グローバル設定の初期化（1回のみ）
pub fn handler(
    ctx: Context<Initialize>,
    season_duration: i64,
    distribution_program: Pubkey,
) -> Result<()> {
    let config = &mut ctx.accounts.config;
    config.authority = ctx.accounts.authority.key();
    config.reward_mint = ctx.accounts.reward_mint.key();
    config.reward_vault = ctx.accounts.reward_vault.key();
    config.max_depth = MAX_REFERRAL_DEPTH;
    config.layer_rates = DEFAULT_LAYER_RATES;
    config.breadth_weight = BREADTH_WEIGHT_BP;
    config.depth_weight = DEPTH_WEIGHT_BP;
    config.current_season = 0;
    config.season_duration = season_duration;
    config.distribution_program = distribution_program;
    config.current_epoch = 0;
    config.total_weighted_score = 0;
    config.total_users = 0;
    config.total_distributed = 0;
    config.is_paused = false;
    config.bump = ctx.bumps.config;

    msg!("En-Mining protocol initialized. Season duration: {}s", season_duration);
    Ok(())
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(
        init,
        payer = authority,
        space = 8 + EnConfig::INIT_SPACE,
        seeds = [EN_CONFIG_SEED],
        bump,
    )]
    pub config: Account<'info, EnConfig>,

    pub reward_mint: Account<'info, Mint>,

    #[account(
        init,
        payer = authority,
        token::mint = reward_mint,
        token::authority = config,
        seeds = [EN_VAULT_SEED],
        bump,
    )]
    pub reward_vault: Account<'info, TokenAccount>,

    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}
