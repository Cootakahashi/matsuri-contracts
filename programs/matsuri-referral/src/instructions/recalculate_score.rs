use anchor_lang::prelude::*;
use crate::state::{EnConfig, EnProfile};
use crate::errors::EnMiningError;
use crate::constants::*;
use crate::math;

/// Permissionless score refresh. Anyone can trigger a recalculation for any profile.
pub fn handler(ctx: Context<RecalculateScore>) -> Result<()> {
    let config = &mut ctx.accounts.config;
    let profile = &mut ctx.accounts.profile;

    let old_final = profile.final_score;
    let (raw, new_final, _) = math::recalculate(
        profile.direct_referrals,
        profile.network_volume,
        profile.toku_multiplier,
        profile.seasons_ranked,
        old_final,
    )?;
    profile.raw_score = raw;
    profile.final_score = new_final;

    config.total_weighted_score = config.total_weighted_score
        .checked_sub(old_final as u128)
        .ok_or(EnMiningError::MathOverflow)?
        .checked_add(new_final as u128)
        .ok_or(EnMiningError::MathOverflow)?;

    msg!("Score recalculated: raw={}, final={}", raw, new_final);
    Ok(())
}

#[derive(Accounts)]
pub struct RecalculateScore<'info> {
    pub caller: Signer<'info>,

    #[account(
        mut,
        seeds = [EN_CONFIG_SEED],
        bump = config.bump,
    )]
    pub config: Account<'info, EnConfig>,

    #[account(
        mut,
        seeds = [EN_PROFILE_SEED, profile.owner.as_ref()],
        bump = profile.bump,
    )]
    pub profile: Account<'info, EnProfile>,
}
