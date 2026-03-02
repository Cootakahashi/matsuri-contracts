use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer};
use crate::state::{EnConfig, EnProfile, TokuStake};
use crate::errors::EnMiningError;
use crate::constants::*;
use crate::math;

/// Unstake MTC after lock period expires.
pub fn handler(ctx: Context<UnstakeToku>, amount: u64) -> Result<()> {
    let clock = Clock::get()?;
    let stake = &mut ctx.accounts.toku_stake;

    require!(clock.unix_timestamp >= stake.unlock_at, EnMiningError::StakeLocked);
    require!(amount <= stake.amount, EnMiningError::InsufficientStake);

    // Copy bump before CPI (borrow checker)
    let config_bump = ctx.accounts.config.bump;

    // PDA-signed transfer from vault to user
    let seeds = &[EN_CONFIG_SEED, &[config_bump]];
    let signer_seeds = &[&seeds[..]];

    let transfer_ctx = CpiContext::new_with_signer(
        ctx.accounts.token_program.to_account_info(),
        Transfer {
            from: ctx.accounts.stake_vault.to_account_info(),
            to: ctx.accounts.user_token_account.to_account_info(),
            authority: ctx.accounts.config.to_account_info(),
        },
        signer_seeds,
    );
    token::transfer(transfer_ctx, amount)?;

    // Update stake
    stake.amount = stake.amount
        .checked_sub(amount)
        .ok_or(EnMiningError::MathOverflow)?;
    let new_multiplier = math::toku_multiplier(stake.amount);
    stake.multiplier = new_multiplier;

    // Recalculate profile score
    let profile = &mut ctx.accounts.profile;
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

    let config = &mut ctx.accounts.config;
    config.total_weighted_score = config.total_weighted_score
        .checked_sub(old_final as u128)
        .ok_or(EnMiningError::MathOverflow)?
        .checked_add(new_final as u128)
        .ok_or(EnMiningError::MathOverflow)?;

    msg!("Toku unstaked: {} MTC", amount);
    Ok(())
}

#[derive(Accounts)]
pub struct UnstakeToku<'info> {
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
        mut,
        seeds = [TOKU_STAKE_SEED, owner.key().as_ref()],
        bump = toku_stake.bump,
        constraint = toku_stake.owner == owner.key(),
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
}
