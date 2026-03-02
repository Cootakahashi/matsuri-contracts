use anchor_lang::prelude::*;

#[error_code]
pub enum WorshipError {
    #[msg("巡礼エンジンは一時停止中です")]
    SystemPaused,
    #[msg("権限がありません")]
    Unauthorized,
    #[msg("数値演算エラー")]
    MathOverflow,
    #[msg("訪問間隔が短すぎます")]
    VisitTooSoon,
    #[msg("このサイトは現在無効です")]
    SiteInactive,
    #[msg("1日のマイニング上限に達しました")]
    DailyCapReached,
    #[msg("プロファイルが検証されていません")]
    NotVerified,
    #[msg("請求可能な報酬がありません")]
    NoPendingRewards,
    #[msg("Vault残高不足")]
    InsufficientVaultBalance,
    #[msg("乗数が範囲外です")]
    MultiplierOutOfRange,
    #[msg("ビーコン期間が無効です")]
    InvalidBeaconDuration,
    #[msg("ビーコンの資金が不足しています")]
    InsufficientBeaconFunding,
    #[msg("ビーコンの有効期限が切れています")]
    BeaconExpired,
    #[msg("スポンサー入金額が不足しています")]
    InsufficientDeposit,
}
