use anchor_lang::prelude::*;
use crate::state::{EnConfig, Season};
use crate::errors::EnMiningError;
use crate::constants::*;

/// シーズン終了確定（Admin）
/// 番付ボーナスプールを確定し、次シーズンへ準備
pub fn handler(ctx: Context<FinalizeSeason>, bonus_pool_amount: u64) -> Result<()> {
    let config = &mut ctx.accounts.config;
    let season = &mut ctx.accounts.season;
    let clock = Clock::get()?;

    // シーズン終了条件
    require!(
        clock.unix_timestamp >= season.end_timestamp,
        EnMiningError::SeasonNotEnded
    );
    require!(!season.is_finalized, EnMiningError::SeasonNotActive);

    // ボーナスプール設定（Admin が指定 or エポック予算の10%）
    season.bonus_pool = bonus_pool_amount;
    season.is_finalized = true;

    // 次シーズン番号を進める
    config.current_season = config.current_season
        .checked_add(1)
        .ok_or(EnMiningError::MathOverflow)?;

    msg!(
        "Season {} finalized. Bonus pool: {} MTC. Next: Season {}",
        season.season_number,
        bonus_pool_amount,
        config.current_season,
    );
    Ok(())
}

#[derive(Accounts)]
pub struct FinalizeSeason<'info> {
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
        mut,
        seeds = [SEASON_SEED, &season.season_number.to_le_bytes()],
        bump = season.bump,
    )]
    pub season: Account<'info, Season>,
}
