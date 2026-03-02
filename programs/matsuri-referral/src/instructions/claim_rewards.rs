use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer};
use crate::state::{EnConfig, EnProfile};
use crate::errors::EnMiningError;
use crate::constants::*;
use crate::math;

/// ============================================================================
/// claim_rewards — Proportional Distribution from Epoch Budget
/// ============================================================================
///
/// ## Inflation Prevention
/// - Rewards come from the vault (deposited tokens), NOT minted.
/// - Each user's share is proportional: `vault × (score / Σ scores)`.
/// - Zero-sum game: competition drives engagement without inflation.
pub fn handler(ctx: Context<ClaimRewards>) -> Result<()> {
    let config = &ctx.accounts.config;
    require!(!config.is_paused, EnMiningError::SystemPaused);

    let profile = &mut ctx.accounts.profile;
    let clock = Clock::get()?;

    require!(profile.is_verified, EnMiningError::NotVerified);

    // Cooldown check
    if profile.last_claim_at > 0 {
        let elapsed = clock.unix_timestamp
            .checked_sub(profile.last_claim_at)
            .ok_or(EnMiningError::MathOverflow)?;
        require!(elapsed >= CLAIM_COOLDOWN_SECONDS, EnMiningError::ClaimCooldown);
    }

    // ─── Proportional share via math module ───
    let vault_balance = ctx.accounts.reward_vault.amount;
    let epoch_share = math::proportional_share(
        vault_balance,
        profile.final_score,
        config.total_weighted_score,
    );

    let total_reward = profile.pending_rewards
        .checked_add(epoch_share)
        .ok_or(EnMiningError::MathOverflow)?;
    require!(total_reward > 0, EnMiningError::NoPendingRewards);

    let actual_reward = core::cmp::min(total_reward, vault_balance);
    require!(actual_reward > 0, EnMiningError::InsufficientVaultBalance);

    // PDA-signed transfer
    let config_bump = config.bump;
    let seeds = &[EN_CONFIG_SEED, &[config_bump]];
    let signer_seeds = &[&seeds[..]];

    token::transfer(
        CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            Transfer {
                from: ctx.accounts.reward_vault.to_account_info(),
                to: ctx.accounts.user_token_account.to_account_info(),
                authority: ctx.accounts.config.to_account_info(),
            },
            signer_seeds,
        ),
        actual_reward,
    )?;

    // ─── State updates ───
    let old_final = profile.final_score;
    profile.pending_rewards = 0;
    profile.total_earned = profile.total_earned
        .checked_add(actual_reward)
        .ok_or(EnMiningError::MathOverflow)?;
    profile.last_claim_at = clock.unix_timestamp;

    // Reset depth metrics (prevents double-counting across epochs)
    profile.raw_score = 0;
    profile.final_score = 0;
    profile.network_volume = 0;
    profile.direct_volume = 0;

    let config = &mut ctx.accounts.config;
    config.total_distributed = config.total_distributed
        .checked_add(actual_reward)
        .ok_or(EnMiningError::MathOverflow)?;
    config.total_weighted_score = config.total_weighted_score
        .checked_sub(old_final as u128)
        .ok_or(EnMiningError::MathOverflow)?;

    msg!(
        "Claimed: {} MTC (epoch={}, bonus={})",
        actual_reward, epoch_share, total_reward.saturating_sub(epoch_share),
    );
    Ok(())
}

#[derive(Accounts)]
pub struct ClaimRewards<'info> {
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
        seeds = [EN_VAULT_SEED],
        bump,
        constraint = reward_vault.key() == config.reward_vault,
    )]
    pub reward_vault: Account<'info, TokenAccount>,

    #[account(
        mut,
        token::authority = owner,
    )]
    pub user_token_account: Account<'info, TokenAccount>,

    pub token_program: Program<'info, Token>,
}
