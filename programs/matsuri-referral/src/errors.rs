use anchor_lang::prelude::*;

#[error_code]
pub enum EnMiningError {
    // ─── System ───
    #[msg("En-Miningは一時停止中です")]
    SystemPaused,
    #[msg("権限がありません")]
    Unauthorized,
    #[msg("数値演算エラー（オーバーフロー）")]
    MathOverflow,

    // ─── Profile ───
    #[msg("このウォレットは検証されていません")]
    NotVerified,
    #[msg("自分自身を紹介することはできません")]
    SelfReferral,
    #[msg("すでに紹介関係が登録されています")]
    AlreadyReferred,
    #[msg("紹介コードが無効です")]
    InvalidReferralCode,

    // ─── Scoring ───
    #[msg("スコアがゼロです")]
    ZeroScore,
    #[msg("最低アクション数に達していません")]
    InsufficientActions,

    // ─── Claim ───
    #[msg("報酬請求のクールダウン中です")]
    ClaimCooldown,
    #[msg("請求可能な報酬がありません")]
    NoPendingRewards,
    #[msg("Vault残高が不足しています")]
    InsufficientVaultBalance,
    #[msg("エポック予算が枯渇しています")]
    EpochBudgetExhausted,

    // ─── Season ───
    #[msg("シーズンがアクティブではありません")]
    SeasonNotActive,
    #[msg("シーズンがまだ終了していません")]
    SeasonNotEnded,

    // ─── Staking ───
    #[msg("ステーキング量が不足しています")]
    InsufficientStake,
    #[msg("ロック期間中です")]
    StakeLocked,

    // ─── CPI ───
    #[msg("Distribution programとの連携に失敗しました")]
    DistributionCpiError,
}
