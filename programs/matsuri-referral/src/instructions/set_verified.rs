use anchor_lang::prelude::*;
use crate::state::{EnConfig, EnProfile};
use crate::errors::EnMiningError;
use crate::constants::*;

/// オフチェーン認証完了後に is_verified をセット（Admin/Cranker）
pub fn handler(ctx: Context<SetVerified>) -> Result<()> {
    let profile = &mut ctx.accounts.profile;
    profile.is_verified = true;
    msg!("En-Mining profile verified: {}", profile.owner);
    Ok(())
}

#[derive(Accounts)]
pub struct SetVerified<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(
        seeds = [EN_CONFIG_SEED],
        bump = config.bump,
        has_one = authority @ EnMiningError::Unauthorized,
    )]
    pub config: Account<'info, EnConfig>,

    #[account(
        mut,
        seeds = [EN_PROFILE_SEED, profile.owner.as_ref()],
        bump = profile.bump,
    )]
    pub profile: Account<'info, EnProfile>,
}
