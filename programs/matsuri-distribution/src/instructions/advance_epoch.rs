use anchor_lang::prelude::*;
use crate::state::{DistributionConfig, EpochState};
use crate::constants::*;
use crate::errors::DistributionError;

/// エポック遷移（Permissionless Crank）
/// 誰でも呼び出し可能。条件を満たしていれば自動的に次のエポックに遷移。
/// これによりシステムの信頼性が人間の介入に依存しない。
///
/// ## 半減期計算 (公開・検証可能)
/// ```
/// epoch_budget = total_pool × halving_factor^epoch_number / 10000^epoch_number
///
/// Epoch 0: 550M × 50% = 275M
/// Epoch 1: 550M × 25% = 137.5M
/// Epoch 2: 550M × 12.5% = 68.75M
/// ...
/// ```
pub fn handler(ctx: Context<AdvanceEpoch>) -> Result<()> {
    let config = &mut ctx.accounts.config;
    let clock = Clock::get()?;

    require!(!config.is_paused, DistributionError::SystemPaused);
    require!(
        clock.unix_timestamp >= config.genesis_timestamp,
        DistributionError::BeforeGenesis
    );
    require!(
        config.current_epoch < MAX_EPOCHS,
        DistributionError::MaxEpochReached
    );

    // エポック遷移条件チェック
    let expected_epoch_start = config.genesis_timestamp
        .checked_add(
            config.epoch_duration_seconds
                .checked_mul(config.current_epoch as i64)
                .ok_or(DistributionError::MathOverflow)?
        )
        .ok_or(DistributionError::MathOverflow)?;

    let next_epoch_start = expected_epoch_start
        .checked_add(config.epoch_duration_seconds)
        .ok_or(DistributionError::MathOverflow)?;

    // 最初のエポック or 現エポックが終了している場合のみ遷移
    let is_first_epoch = config.current_epoch == 0 && config.total_distributed == 0;
    let is_epoch_expired = clock.unix_timestamp >= next_epoch_start;

    require!(
        is_first_epoch || is_epoch_expired,
        DistributionError::EpochNotReady
    );

    // エポック予算計算（半減期ロジック）
    // budget = total_pool × (halving_factor / 10000) ^ epoch
    // 整数演算で精密に計算
    let epoch_number = if is_first_epoch { 0u8 } else { config.current_epoch + 1 };
    let epoch_budget = calculate_epoch_budget(
        config.total_pool,
        config.halving_factor,
        epoch_number,
    )?;

    // EpochState アカウントの初期化
    let epoch_state = &mut ctx.accounts.epoch_state;
    epoch_state.epoch_number = epoch_number;
    epoch_state.start_timestamp = if is_first_epoch {
        config.genesis_timestamp
    } else {
        next_epoch_start
    };
    epoch_state.end_timestamp = epoch_state.start_timestamp
        .checked_add(config.epoch_duration_seconds)
        .ok_or(DistributionError::MathOverflow)?;
    epoch_state.epoch_budget = epoch_budget;
    epoch_state.distributed_in_epoch = 0;
    epoch_state.bump = ctx.bumps.epoch_state;

    // Config更新
    if !is_first_epoch {
        config.current_epoch = epoch_number;
    }
    // 全マイナーの現エポックスコアをリセット（合計のみ。個別はupdate_scoreで処理）
    config.total_score = 0;

    msg!(
        "Epoch {} started. Budget: {} MTC lamports. Duration: {} -> {}",
        epoch_number,
        epoch_budget,
        epoch_state.start_timestamp,
        epoch_state.end_timestamp,
    );
    Ok(())
}

/// 半減期予算計算（純粋関数 - テスト可能）
///
/// budget = total_pool × (halving_factor / 10000) ^ (epoch + 1)
///        - total_pool × (halving_factor / 10000) ^ (epoch + 2)
///
/// 簡略化: budget = total_pool × halving_factor^epoch × (10000 - halving_factor) / 10000^(epoch+1)
///
/// 実装: 128bit演算でステップバイステップ計算
pub fn calculate_epoch_budget(
    total_pool: u64,
    halving_factor: u16,
    epoch: u8,
) -> Result<u64> {
    // remaining_after_epoch = total_pool × (halving_factor/10000) ^ (epoch+1)
    // budget = remaining_before - remaining_after
    //        = total_pool × (hf/10000)^epoch - total_pool × (hf/10000)^(epoch+1)
    //        = total_pool × (hf/10000)^epoch × (1 - hf/10000)
    //        = total_pool × (hf/10000)^epoch × (10000 - hf) / 10000

    let hf = halving_factor as u128;
    let base = 10000u128;

    // (hf/base)^epoch を計算（分子と分母を分離）
    let mut numerator = 1u128;
    let mut denominator = 1u128;
    for _ in 0..epoch {
        numerator = numerator.checked_mul(hf)
            .ok_or(DistributionError::MathOverflow)?;
        denominator = denominator.checked_mul(base)
            .ok_or(DistributionError::MathOverflow)?;
    }

    // budget = total_pool × numerator × (base - hf) / (denominator × base)
    let budget = (total_pool as u128)
        .checked_mul(numerator)
        .ok_or(DistributionError::MathOverflow)?
        .checked_mul(base.checked_sub(hf).ok_or(DistributionError::MathOverflow)?)
        .ok_or(DistributionError::MathOverflow)?
        .checked_div(
            denominator.checked_mul(base).ok_or(DistributionError::MathOverflow)?
        )
        .ok_or(DistributionError::MathOverflow)?;

    Ok(budget as u64)
}

#[derive(Accounts)]
pub struct AdvanceEpoch<'info> {
    /// 誰でも呼び出し可能（permissionless crank）
    #[account(mut)]
    pub payer: Signer<'info>,

    #[account(
        mut,
        seeds = [DISTRIBUTION_CONFIG_SEED],
        bump = config.bump,
    )]
    pub config: Account<'info, DistributionConfig>,

    /// 新エポックの状態アカウント
    #[account(
        init,
        payer = payer,
        space = 8 + EpochState::INIT_SPACE,
        seeds = [EPOCH_SEED, &[if config.total_distributed == 0 { 0u8 } else { config.current_epoch + 1 }]],
        bump,
    )]
    pub epoch_state: Account<'info, EpochState>,

    pub system_program: Program<'info, System>,
}
