use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer};
use crate::state::{EnConfig, EnProfile, TokuStake};
use crate::errors::EnMiningError;
use crate::constants::*;
use crate::math;

/// ============================================================================
/// Toku (徳) Staking — Lock MTC to Earn Mining Multiplier
/// ============================================================================
///
/// Staking creates massive utility and hold demand for MTC.
/// The more you stake, the higher your mining multiplier (up to 10×).
///
/// ## Toku Tier Table
///
/// | Staked MTC   | Multiplier | Basis Points |
/// |:-------------|:-----------|:-------------|
/// | 0            | 1.0×       | 10,000       |
/// | 1,000+       | 1.5×       | 15,000       |
/// | 10,000+      | 3.0×       | 30,000       |
/// | 100,000+     | 5.0×       | 50,000       |
/// | 1,000,000+   | 10.0×      | 100,000      |
pub fn handler(
    ctx: Context<StakeToku>,
    amount: u64,
    lock_duration: i64,
) -> Result<()> {
    let config = &ctx.accounts.config;
    require!(!config.is_paused, EnMiningError::SystemPaused);
    require!(amount > 0, EnMiningError::InsufficientStake);

    let clock = Clock::get()?;
    let stake = &mut ctx.accounts.toku_stake;
    let profile = &mut ctx.accounts.profile;

    // Transfer user's MTC to vault
    let transfer_ctx = CpiContext::new(
        ctx.accounts.token_program.to_account_info(),
        Transfer {
            from: ctx.accounts.user_token_account.to_account_info(),
            to: ctx.accounts.stake_vault.to_account_info(),
            authority: ctx.accounts.owner.to_account_info(),
        },
    );
    token::transfer(transfer_ctx, amount)?;

    // Update stake state
    stake.owner = ctx.accounts.owner.key();
    stake.amount = stake.amount
        .checked_add(amount)
        .ok_or(EnMiningError::MathOverflow)?;
    stake.locked_at = clock.unix_timestamp;
    stake.lock_duration = lock_duration;
    stake.unlock_at = clock.unix_timestamp
        .checked_add(lock_duration)
        .ok_or(EnMiningError::MathOverflow)?;

    // Compute new multiplier via math module
    let new_multiplier = math::toku_multiplier(stake.amount);
    stake.multiplier = new_multiplier;

    // Update profile and recalculate score
    let old_final = profile.final_score;
    profile.staked_amount = stake.amount;
    profile.toku_multiplier = new_multiplier;

    let (raw, new_final, _) = math::recalculate(
        profile.direct_referrals,
        profile.network_volume,
        new_multiplier,
        profile.seasons_ranked,
        old_final,
    )?;
    profile.raw_score = raw;
    profile.final_score = new_final;

    // Global aggregate diff
    let config = &mut ctx.accounts.config;
    config.total_weighted_score = config.total_weighted_score
        .checked_sub(old_final as u128)
        .ok_or(EnMiningError::MathOverflow)?
        .checked_add(new_final as u128)
        .ok_or(EnMiningError::MathOverflow)?;

    msg!(
        "Toku staked: {} MTC, multiplier: {}bp", amount, new_multiplier,
    );
    Ok(())
}

#[derive(Accounts)]
pub struct StakeToku<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,

    #[account(
        mut,
        seeds = [EN_CONFIG_SEED],
        bump = config.bump,
    )]
    pub config: Account<'info, EnConfig>,

    #[account(
        mut,
        seeds = [EN_PROFILE_SEED, owner.key().as_ref()],
        bump = profile.bump,
        constraint = profile.owner == owner.key(),
    )]
    pub profile: Account<'info, EnProfile>,

    #[account(
        init_if_needed,
        payer = owner,
        space = 8 + TokuStake::INIT_SPACE,
        seeds = [TOKU_STAKE_SEED, owner.key().as_ref()],
        bump,
    )]
    pub toku_stake: Account<'info, TokuStake>,

    #[account(
        mut,
        token::authority = owner,
    )]
    pub user_token_account: Account<'info, TokenAccount>,

    #[account(
        mut,
        seeds = [EN_VAULT_SEED],
        bump,
    )]
    pub stake_vault: Account<'info, TokenAccount>,

    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}
