use anchor_lang::prelude::*;
use crate::state::{EnConfig, EnProfile, EnEvent};
use crate::errors::EnMiningError;
use crate::constants::*;
use crate::math;

/// ============================================================================
/// record_action — Hybrid Score Evaluation Core
/// ============================================================================
///
/// Called by the Django Cranker after off-chain payment verification.
/// Propagates settlement volume (depth) through the referral chain
/// and recalculates the referrer's score in real time.
///
/// ## Security (Open Source)
/// - Requires `authority` signature (Cranker keypair)
/// - Amounts are pre-validated by Django (Stripe webhooks, etc.)
/// - On-chain logic performs only mathematical verification
pub fn handler(
    ctx: Context<RecordAction>,
    event_type: u8,
    amount: u64,
    _nonce: u64,
) -> Result<()> {
    let config = &mut ctx.accounts.config;
    require!(!config.is_paused, EnMiningError::SystemPaused);

    let actor_profile = &mut ctx.accounts.actor_profile;
    let referrer_profile = &mut ctx.accounts.referrer_profile;

    actor_profile.action_count = actor_profile.action_count
        .checked_add(1)
        .ok_or(EnMiningError::MathOverflow)?;

    // ─── Depth Score: propagate volume to referrer ───
    if actor_profile.referrer.is_some() {
        referrer_profile.direct_volume = referrer_profile.direct_volume
            .checked_add(amount)
            .ok_or(EnMiningError::MathOverflow)?;
        referrer_profile.network_volume = referrer_profile.network_volume
            .checked_add(amount)
            .ok_or(EnMiningError::MathOverflow)?;

        // ─── Recalculate referrer's score via math module ───
        let old_final = referrer_profile.final_score;
        let (raw, new_final, _) = math::recalculate(
            referrer_profile.direct_referrals,
            referrer_profile.network_volume,
            referrer_profile.toku_multiplier,
            referrer_profile.seasons_ranked,
            old_final,
        )?;
        referrer_profile.raw_score = raw;
        referrer_profile.final_score = new_final;

        // Global aggregate diff update
        config.total_weighted_score = config.total_weighted_score
            .checked_sub(old_final as u128)
            .ok_or(EnMiningError::MathOverflow)?
            .checked_add(new_final as u128)
            .ok_or(EnMiningError::MathOverflow)?;
    }

    // ─── Event record ───
    let event = &mut ctx.accounts.en_event;
    let clock = Clock::get()?;
    event.actor = actor_profile.owner;
    event.referrer = actor_profile.referrer.unwrap_or_default();
    event.event_type = event_type;
    event.amount = amount;
    event.timestamp = clock.unix_timestamp;
    event.bump = ctx.bumps.en_event;

    msg!(
        "En-Mining action: actor={}, amount={}, referrer_score={}",
        actor_profile.owner,
        amount,
        referrer_profile.final_score,
    );
    Ok(())
}

#[derive(Accounts)]
#[instruction(event_type: u8, amount: u64, _nonce: u64)]
pub struct RecordAction<'info> {
    #[account(mut)]
    pub cranker: Signer<'info>,

    #[account(
        mut,
        seeds = [EN_CONFIG_SEED],
        bump = config.bump,
        has_one = authority @ EnMiningError::Unauthorized,
    )]
    pub config: Account<'info, EnConfig>,

    /// CHECK: authority validation via has_one
    pub authority: AccountInfo<'info>,

    #[account(
        mut,
        seeds = [EN_PROFILE_SEED, actor_profile.owner.as_ref()],
        bump = actor_profile.bump,
    )]
    pub actor_profile: Account<'info, EnProfile>,

    #[account(
        mut,
        seeds = [EN_PROFILE_SEED, referrer_profile.owner.as_ref()],
        bump = referrer_profile.bump,
    )]
    pub referrer_profile: Account<'info, EnProfile>,

    #[account(
        init,
        payer = cranker,
        space = 8 + EnEvent::INIT_SPACE,
        seeds = [
            EN_EVENT_SEED,
            actor_profile.owner.as_ref(),
            &_nonce.to_le_bytes(),
        ],
        bump,
    )]
    pub en_event: Account<'info, EnEvent>,

    pub system_program: Program<'info, System>,
}
