use anchor_lang::prelude::*;
use crate::state::{EnConfig, EnProfile};
use crate::errors::EnMiningError;
use crate::constants::*;

/// ユーザーの「縁」プロファイル作成
pub fn handler(ctx: Context<RegisterProfile>) -> Result<()> {
    let config = &mut ctx.accounts.config;
    require!(!config.is_paused, EnMiningError::SystemPaused);

    let profile = &mut ctx.accounts.profile;
    let clock = Clock::get()?;

    profile.owner = ctx.accounts.owner.key();
    profile.referrer = None;

    // 紹介コード: pubkey先頭8バイト
    let key_bytes = ctx.accounts.owner.key().to_bytes();
    profile.referral_code.copy_from_slice(&key_bytes[..8]);

    // Breadth
    profile.direct_referrals = 0;
    profile.network_size = 0;
    // Depth
    profile.network_volume = 0;
    profile.direct_volume = 0;
    // Scores
    profile.raw_score = 0;
    profile.final_score = 0;
    profile.last_score_epoch = 0;
    // Toku
    profile.staked_amount = 0;
    profile.toku_multiplier = 10000; // 1.0x default
    // Title
    profile.seasons_ranked = 0;
    profile.best_rank = u16::MAX; // 未ランクイン
    profile.title_boost_bp = 0;
    profile.has_evangelist_title = false;
    // Rewards
    profile.total_earned = 0;
    profile.pending_rewards = 0;
    profile.action_count = 0;
    // Meta
    profile.is_verified = false;
    profile.registered_at = clock.unix_timestamp;
    profile.last_claim_at = 0;
    profile.bump = ctx.bumps.profile;

    config.total_users = config.total_users
        .checked_add(1)
        .ok_or(EnMiningError::MathOverflow)?;

    msg!("En-Mining profile created: {}", ctx.accounts.owner.key());
    Ok(())
}

#[derive(Accounts)]
pub struct RegisterProfile<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,

    #[account(
        mut,
        seeds = [EN_CONFIG_SEED],
        bump = config.bump,
    )]
    pub config: Account<'info, EnConfig>,

    #[account(
        init,
        payer = owner,
        space = 8 + EnProfile::INIT_SPACE,
        seeds = [EN_PROFILE_SEED, owner.key().as_ref()],
        bump,
    )]
    pub profile: Account<'info, EnProfile>,

    pub system_program: Program<'info, System>,
}
