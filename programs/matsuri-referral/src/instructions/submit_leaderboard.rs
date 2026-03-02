use anchor_lang::prelude::*;
use crate::state::{EnConfig, EnProfile, Season, LeaderboardEntry};
use crate::errors::EnMiningError;
use crate::constants::*;

/// ============================================================================
/// 番付（Banzuke）登録: ユーザーの final_score を番付エントリーとしてスナップショット
/// ============================================================================
/// Cranker がオフチェーンでランク計算後、上位ユーザーを submit する。
/// ランクインしたユーザーには:
/// - bonus_reward: ボーナスプールの proportional share
/// - title_boost_bp: 永続マイニング効率+5% / season
/// - has_evangelist_title: SBT 発行フラグ（Top 10入りで付与）
pub fn handler(
    ctx: Context<SubmitLeaderboard>,
    rank: u16,
    bonus_reward: u64,
) -> Result<()> {
    let season = &ctx.accounts.season;
    require!(season.is_finalized, EnMiningError::SeasonNotActive);

    let entry = &mut ctx.accounts.leaderboard_entry;
    let profile = &mut ctx.accounts.profile;

    // ─── 番付エントリーの記録 ───
    entry.user = profile.owner;
    entry.season_number = season.season_number;
    entry.final_score_snapshot = profile.final_score;
    entry.rank = rank;
    entry.bonus_reward = bonus_reward;
    entry.title_awarded = false;
    entry.bump = ctx.bumps.leaderboard_entry;

    // ─── プロファイル: 称号更新 ───
    profile.seasons_ranked = profile.seasons_ranked
        .checked_add(1)
        .ok_or(EnMiningError::MathOverflow)?;

    if rank < profile.best_rank {
        profile.best_rank = rank;
    }

    // 永続ブースト: +5% per season ranked (capped at 50%)
    let new_boost = std::cmp::min(
        profile.seasons_ranked
            .checked_mul(TITLE_BOOST_PER_SEASON_BP as u16)
            .ok_or(EnMiningError::MathOverflow)?,
        MAX_TITLE_BOOST_BP,
    );
    profile.title_boost_bp = new_boost;

    // Top 10 → エヴァンジェリスト称号
    if rank <= BANZUKE_TOP_RANKS as u16 {
        profile.has_evangelist_title = true;
        entry.title_awarded = true;
    }

    // ボーナス報酬を pending に追加
    profile.pending_rewards = profile.pending_rewards
        .checked_add(bonus_reward)
        .ok_or(EnMiningError::MathOverflow)?;

    msg!(
        "Banzuke: {} ranked #{} in Season {}. Boost: {}bp, Bonus: {} MTC",
        profile.owner,
        rank,
        season.season_number,
        new_boost,
        bonus_reward,
    );
    Ok(())
}

#[derive(Accounts)]
#[instruction(rank: u16)]
pub struct SubmitLeaderboard<'info> {
    /// Admin / Cranker
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(
        seeds = [EN_CONFIG_SEED],
        bump = config.bump,
        has_one = authority @ EnMiningError::Unauthorized,
    )]
    pub config: Account<'info, EnConfig>,

    #[account(
        seeds = [SEASON_SEED, &season.season_number.to_le_bytes()],
        bump = season.bump,
    )]
    pub season: Account<'info, Season>,

    #[account(
        mut,
        seeds = [EN_PROFILE_SEED, profile.owner.as_ref()],
        bump = profile.bump,
    )]
    pub profile: Account<'info, EnProfile>,

    #[account(
        init,
        payer = authority,
        space = 8 + LeaderboardEntry::INIT_SPACE,
        seeds = [
            LEADERBOARD_ENTRY_SEED,
            &season.season_number.to_le_bytes(),
            profile.owner.as_ref(),
        ],
        bump,
    )]
    pub leaderboard_entry: Account<'info, LeaderboardEntry>,

    pub system_program: Program<'info, System>,
}
