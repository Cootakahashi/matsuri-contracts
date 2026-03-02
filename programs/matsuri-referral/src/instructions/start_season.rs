use anchor_lang::prelude::*;
use crate::state::{EnConfig, Season};
use crate::errors::EnMiningError;
use crate::constants::*;

/// ============================================================================
/// シーズン開始（Admin / Permissionless after conditions met）
/// ============================================================================
/// 新しい番付シーズンを開始する。
/// 前のシーズンが finalized であること（または最初のシーズン）が条件。
pub fn handler(ctx: Context<StartSeason>) -> Result<()> {
    let config = &mut ctx.accounts.config;
    let clock = Clock::get()?;
    let season = &mut ctx.accounts.season;

    let season_number = config.current_season;

    season.season_number = season_number;
    season.start_timestamp = clock.unix_timestamp;
    season.end_timestamp = clock.unix_timestamp
        .checked_add(config.season_duration)
        .ok_or(EnMiningError::MathOverflow)?;
    season.bonus_pool = 0; // finalize_season 時にエポック予算から割当
    season.bonus_distributed = 0;
    season.participant_count = config.total_users;
    season.is_finalized = false;
    season.bump = ctx.bumps.season;

    msg!(
        "Season {} started: {} → {}",
        season_number,
        season.start_timestamp,
        season.end_timestamp,
    );
    Ok(())
}

#[derive(Accounts)]
pub struct StartSeason<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(
        mut,
        seeds = [EN_CONFIG_SEED],
        bump = config.bump,
        has_one = authority @ EnMiningError::Unauthorized,
    )]
    pub config: Account<'info, EnConfig>,

    #[account(
        init,
        payer = authority,
        space = 8 + Season::INIT_SPACE,
        seeds = [SEASON_SEED, &config.current_season.to_le_bytes()],
        bump,
    )]
    pub season: Account<'info, Season>,

    pub system_program: Program<'info, System>,
}
