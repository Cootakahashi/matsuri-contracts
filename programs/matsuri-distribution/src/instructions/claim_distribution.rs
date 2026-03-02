use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer};
use crate::state::{DistributionConfig, MinerAccount, EpochState};
use crate::constants::*;
use crate::errors::DistributionError;

/// 報酬請求（ユーザーが直接実行）
///
/// ## 報酬計算 (公開・検証可能)
/// ```
/// user_reward = epoch_budget × (user_score / total_score)
/// ```
/// - 128bit 中間演算でオーバーフロー不可能
/// - total_score が 0 の場合は報酬なし（ゼロ除算防止）
/// - Vault authority は PDA のみ — 人間の鍵では引き出し不可能
pub fn handler(ctx: Context<ClaimDistribution>) -> Result<()> {
    let config = &ctx.accounts.config;
    require!(!config.is_paused, DistributionError::SystemPaused);

    let miner = &mut ctx.accounts.miner_account;
    let epoch_state = &mut ctx.accounts.epoch_state;

    // スコアチェック
    require!(miner.current_epoch_score > 0, DistributionError::ZeroScore);
    require!(config.total_score > 0, DistributionError::ZeroScore);

    // 報酬計算: epoch_budget × (user_score / total_score)
    let reward = (epoch_state.epoch_budget as u128)
        .checked_mul(miner.current_epoch_score as u128)
        .ok_or(DistributionError::MathOverflow)?
        .checked_div(config.total_score as u128)
        .ok_or(DistributionError::MathOverflow)? as u64;

    require!(reward > 0, DistributionError::NoPendingRewards);

    // エポック予算枯渇チェック
    let remaining = epoch_state.epoch_budget
        .checked_sub(epoch_state.distributed_in_epoch)
        .ok_or(DistributionError::MathOverflow)?;
    let actual_reward = std::cmp::min(reward, remaining);
    require!(actual_reward > 0, DistributionError::EpochBudgetExhausted);

    // Vault残高チェック
    require!(
        ctx.accounts.vault.amount >= actual_reward,
        DistributionError::InsufficientVaultBalance
    );

    // PDA署名でVaultからユーザーへ転送
    let config_bump = config.bump;
    let seeds = &[DISTRIBUTION_CONFIG_SEED, &[config_bump]];
    let signer_seeds = &[&seeds[..]];

    let transfer_ctx = CpiContext::new_with_signer(
        ctx.accounts.token_program.to_account_info(),
        Transfer {
            from: ctx.accounts.vault.to_account_info(),
            to: ctx.accounts.user_token_account.to_account_info(),
            authority: ctx.accounts.config.to_account_info(),
        },
        signer_seeds,
    );
    token::transfer(transfer_ctx, actual_reward)?;

    // 状態更新
    epoch_state.distributed_in_epoch = epoch_state.distributed_in_epoch
        .checked_add(actual_reward)
        .ok_or(DistributionError::MathOverflow)?;
    miner.pending_rewards = 0;
    miner.total_earned = miner.total_earned
        .checked_add(actual_reward)
        .ok_or(DistributionError::MathOverflow)?;
    // スコアリセット（2回請求防止）
    miner.current_epoch_score = 0;

    let config = &mut ctx.accounts.config;
    config.total_distributed = config.total_distributed
        .checked_add(actual_reward)
        .ok_or(DistributionError::MathOverflow)?;

    msg!("Claimed {} MTC distribution rewards", actual_reward);
    Ok(())
}

#[derive(Accounts)]
pub struct ClaimDistribution<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,

    #[account(
        mut,
        seeds = [DISTRIBUTION_CONFIG_SEED],
        bump = config.bump,
    )]
    pub config: Account<'info, DistributionConfig>,

    #[account(
        mut,
        seeds = [EPOCH_SEED, &[config.current_epoch]],
        bump = epoch_state.bump,
    )]
    pub epoch_state: Account<'info, EpochState>,

    #[account(
        mut,
        seeds = [MINER_SEED, owner.key().as_ref()],
        bump = miner_account.bump,
        constraint = miner_account.owner == owner.key(),
    )]
    pub miner_account: Account<'info, MinerAccount>,

    #[account(
        mut,
        seeds = [DISTRIBUTION_VAULT_SEED],
        bump,
        constraint = vault.key() == config.vault,
    )]
    pub vault: Account<'info, TokenAccount>,

    #[account(
        mut,
        token::authority = owner,
    )]
    pub user_token_account: Account<'info, TokenAccount>,

    pub token_program: Program<'info, Token>,
}
