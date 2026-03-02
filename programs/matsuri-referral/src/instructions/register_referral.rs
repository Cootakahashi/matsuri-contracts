use anchor_lang::prelude::*;
use crate::state::{EnConfig, EnProfile};
use crate::errors::EnMiningError;
use crate::constants::*;

/// 紹介コードを使って紹介関係を登録（ユーザー実行）
pub fn handler(ctx: Context<RegisterReferral>, referral_code: [u8; 8]) -> Result<()> {
    let config = &ctx.accounts.config;
    require!(!config.is_paused, EnMiningError::SystemPaused);

    let referrer_profile = &mut ctx.accounts.referrer_profile;
    let referee_profile = &mut ctx.accounts.referee_profile;

    // 検証
    require!(
        referrer_profile.owner != referee_profile.owner,
        EnMiningError::SelfReferral
    );
    require!(
        referrer_profile.referral_code == referral_code,
        EnMiningError::InvalidReferralCode
    );
    require!(referrer_profile.is_verified, EnMiningError::NotVerified);
    require!(referee_profile.referrer.is_none(), EnMiningError::AlreadyReferred);

    // 紹介関係の記録
    referee_profile.referrer = Some(referrer_profile.owner);
    referrer_profile.direct_referrals = referrer_profile.direct_referrals
        .checked_add(1)
        .ok_or(EnMiningError::MathOverflow)?;
    referrer_profile.network_size = referrer_profile.network_size
        .checked_add(1)
        .ok_or(EnMiningError::MathOverflow)?;

    msg!(
        "En relationship forged: {} → {}",
        referrer_profile.owner,
        referee_profile.owner
    );
    Ok(())
}

#[derive(Accounts)]
#[instruction(referral_code: [u8; 8])]
pub struct RegisterReferral<'info> {
    #[account(mut)]
    pub referee: Signer<'info>,

    #[account(
        seeds = [EN_CONFIG_SEED],
        bump = config.bump,
    )]
    pub config: Account<'info, EnConfig>,

    #[account(
        mut,
        seeds = [EN_PROFILE_SEED, referrer_profile.owner.as_ref()],
        bump = referrer_profile.bump,
    )]
    pub referrer_profile: Account<'info, EnProfile>,

    #[account(
        mut,
        seeds = [EN_PROFILE_SEED, referee.key().as_ref()],
        bump = referee_profile.bump,
        constraint = referee_profile.owner == referee.key(),
    )]
    pub referee_profile: Account<'info, EnProfile>,
}
