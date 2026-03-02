use anchor_lang::prelude::*;
use crate::state::{DistributionConfig, MinerAccount, EpochState};
use crate::constants::*;
use crate::errors::DistributionError;

/// パフォーマンススコア更新（Cranker経由）
/// Django Backend がユーザーの活動（ガイド回数、売上、紹介実績等）を集計し、
/// 定期的にオンチェーンスコアを更新する。
///
/// ## セキュリティノート (Open Source Safe)
/// - Cranker は config.authority の署名が必要
/// - スコアは加算のみ（減算は不可、不正操作の攻撃面を最小化）
/// - エポック境界でスコアは自動リセット
pub fn handler(ctx: Context<UpdateScore>, score_delta: u64) -> Result<()> {
    let config = &mut ctx.accounts.config;
    require!(!config.is_paused, DistributionError::SystemPaused);

    let miner = &mut ctx.accounts.miner_account;

    // エポック境界チェック: 新しいエポックならスコアリセット
    if miner.last_update_epoch != config.current_epoch {
        miner.current_epoch_score = 0;
        miner.last_update_epoch = config.current_epoch;
    }

    // スコア加算
    miner.current_epoch_score = miner.current_epoch_score
        .checked_add(score_delta)
        .ok_or(DistributionError::MathOverflow)?;

    // グローバル合計スコア更新
    config.total_score = config.total_score
        .checked_add(score_delta)
        .ok_or(DistributionError::MathOverflow)?;

    msg!(
        "Score updated: miner={}, delta={}, total_score={}",
        miner.owner,
        score_delta,
        miner.current_epoch_score,
    );
    Ok(())
}

#[derive(Accounts)]
pub struct UpdateScore<'info> {
    /// Cranker（config.authorityの署名が必要）
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(
        mut,
        seeds = [DISTRIBUTION_CONFIG_SEED],
        bump = config.bump,
        has_one = authority @ DistributionError::Unauthorized,
    )]
    pub config: Account<'info, DistributionConfig>,

    #[account(
        mut,
        seeds = [MINER_SEED, miner_account.owner.as_ref()],
        bump = miner_account.bump,
    )]
    pub miner_account: Account<'info, MinerAccount>,
}
