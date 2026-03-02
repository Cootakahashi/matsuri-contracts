use anchor_lang::prelude::*;

/// 分配設定（初期化後は core params はイミュータブル）
///
/// ## セキュリティノート (Open Source)
/// - `total_pool`, `epoch_duration`, `halving_factor`, `genesis_timestamp` は
///   初期化後に変更不可。コントラクトの数学的保証の根幹。
/// - `authority` のみが `is_paused` を変更可能。
/// - `vault` の authority は本アカウントの PDA であり、
///   `claim_distribution` instruction 経由でのみ引き出し可能。
#[account]
#[derive(InitSpace)]
pub struct DistributionConfig {
    /// 管理者（マルチシグ推奨）
    pub authority: Pubkey,
    /// MTC Token Mint
    pub reward_mint: Pubkey,
    /// マイニングプール Vault (PDA管理)
    pub vault: Pubkey,
    /// 総プール量: 550,000,000 × 10^9 lamports
    pub total_pool: u64,
    /// エポック期間（秒）: 2年 = 63,072,000
    pub epoch_duration_seconds: i64,
    /// 開始タイムスタンプ: 2027-06-01 UTC
    pub genesis_timestamp: i64,
    /// 半減率 (basis points): 5000 = 50%
    pub halving_factor: u16,
    /// 現在のエポック番号
    pub current_epoch: u8,
    /// 累計配布量
    pub total_distributed: u64,
    /// 全マイナーの合計スコア（現エポック）
    pub total_score: u64,
    /// 登録マイナー数
    pub total_miners: u32,
    /// 緊急停止
    pub is_paused: bool,
    /// PDA bump
    pub bump: u8,
}

/// エポック状態
/// Seeds: [b"epoch", &epoch_number.to_le_bytes()]
#[account]
#[derive(InitSpace)]
pub struct EpochState {
    pub epoch_number: u8,
    pub start_timestamp: i64,
    pub end_timestamp: i64,
    /// このエポックの配布予算
    pub epoch_budget: u64,
    /// エポック内で配布済みの量
    pub distributed_in_epoch: u64,
    pub bump: u8,
}

/// マイナーアカウント
/// Seeds: [b"miner", owner.as_ref()]
///
/// ## 報酬計算ロジック (公開・検証可能)
/// ```
/// user_reward = epoch_budget × (user_score / total_score)
/// ```
/// 全ての計算は 128bit 中間演算で実行され、オーバーフローは不可能。
#[account]
#[derive(InitSpace)]
pub struct MinerAccount {
    pub owner: Pubkey,
    /// 累計獲得報酬
    pub total_earned: u64,
    /// 未請求報酬
    pub pending_rewards: u64,
    /// パフォーマンススコア（現エポック）
    pub current_epoch_score: u64,
    /// 最終スコア更新エポック
    pub last_update_epoch: u8,
    /// PDA bump
    pub bump: u8,
}
