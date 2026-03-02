use anchor_lang::prelude::*;

#[error_code]
pub enum DistributionError {
    #[msg("分配システムは一時停止中です")]
    SystemPaused,
    #[msg("権限がありません")]
    Unauthorized,
    #[msg("ジェネシスタイムスタンプに達していません")]
    BeforeGenesis,
    #[msg("エポック遷移の条件を満たしていません")]
    EpochNotReady,
    #[msg("最大エポック数に達しています")]
    MaxEpochReached,
    #[msg("数値演算エラー（オーバーフロー）")]
    MathOverflow,
    #[msg("請求可能な報酬がありません")]
    NoPendingRewards,
    #[msg("Vault残高が不足しています")]
    InsufficientVaultBalance,
    #[msg("スコアがゼロです")]
    ZeroScore,
    #[msg("エポック予算が既に枯渇しています")]
    EpochBudgetExhausted,
}
