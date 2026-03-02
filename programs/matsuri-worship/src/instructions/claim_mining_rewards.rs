use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer};
use crate::state::{WorshipConfig, PilgrimProfile};
use crate::errors::WorshipError;
use crate::constants::*;

/// 巡礼報酬の請求
pub fn handler(ctx: Context<ClaimMiningRewards>) -> Result<()> {
    let config = &ctx.accounts.config;
    require!(!config.is_paused, WorshipError::SystemPaused);

    let pilgrim = &mut ctx.accounts.pilgrim;
    let reward = pilgrim.pending_rewards;
    require!(reward > 0, WorshipError::NoPendingRewards);

    let vault_balance = ctx.accounts.reward_vault.amount;
    let actual_reward = std::cmp::min(reward, vault_balance);
    require!(actual_reward > 0, WorshipError::InsufficientVaultBalance);

    // PDA 署名
    let config_bump = config.bump;
    let seeds = &[WORSHIP_CONFIG_SEED, &[config_bump]];
    let signer_seeds = &[&seeds[..]];

    let transfer_ctx = CpiContext::new_with_signer(
        ctx.accounts.token_program.to_account_info(),
        Transfer {
            from: ctx.accounts.reward_vault.to_account_info(),
            to: ctx.accounts.user_token_account.to_account_info(),
            authority: ctx.accounts.config.to_account_info(),
        },
        signer_seeds,
    );
    token::transfer(transfer_ctx, actual_reward)?;

    pilgrim.pending_rewards = 0;
    pilgrim.total_earned = pilgrim.total_earned
        .checked_add(actual_reward)
        .ok_or(WorshipError::MathOverflow)?;

    let config = &mut ctx.accounts.config;
    config.total_distributed = config.total_distributed
        .checked_add(actual_reward)
        .ok_or(WorshipError::MathOverflow)?;

    msg!("Pilgrim claimed: {} MTC", actual_reward);
    Ok(())
}

#[derive(Accounts)]
pub struct ClaimMiningRewards<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,

    #[account(
        mut,
        seeds = [WORSHIP_CONFIG_SEED],
        bump = config.bump,
    )]
    pub config: Account<'info, WorshipConfig>,

    #[account(
        mut,
        seeds = [PILGRIM_SEED, owner.key().as_ref()],
        bump = pilgrim.bump,
        constraint = pilgrim.owner == owner.key(),
    )]
    pub pilgrim: Account<'info, PilgrimProfile>,

    #[account(
        mut,
        seeds = [WORSHIP_VAULT_SEED],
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
