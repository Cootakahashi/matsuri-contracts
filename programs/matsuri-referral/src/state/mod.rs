use anchor_lang::prelude::*;

/// ============================================================================
/// En-Mining（縁マイニング）Protocol — On-Chain State
/// ============================================================================
///
/// ## アーキテクチャ概要
/// ```
/// EnConfig (Global) ──────────── Season (per-season)
///     │                              │
///     └── EnProfile (per-user) ──── LeaderboardEntry (per-user-per-season)
///              │
///              └── TokuStake (per-user staking)
/// ```
///
/// ## スコア計算式 (Open Source — 完全公開)
/// ```
/// raw_score = (direct_referrals × BREADTH_WEIGHT) 
///           + (network_volume / NORMALIZER × DEPTH_WEIGHT)
///
/// toku_multiplier = f(staked_mtc)  // 1x ~ 10x
///
/// title_boost = 1.0 + (seasons_ranked × 0.05)  // 永続ブースト
///
/// final_score = raw_score × toku_multiplier × title_boost
///
/// reward = epoch_budget × (final_score / Σ all_final_scores)
/// ```

// ─────────────────────────────────────────────────────────────────────────────
// 1. Global Config
// ─────────────────────────────────────────────────────────────────────────────

/// En-Mining グローバル設定
/// Seeds: [b"en_config"]
#[account]
#[derive(InitSpace)]
pub struct EnConfig {
    /// 管理者（マルチシグ推奨）
    pub authority: Pubkey,
    /// MTC SPL Token Mint
    pub reward_mint: Pubkey,
    /// 報酬 Vault (PDA管理 — 人間の鍵では引き出し不可)
    pub reward_vault: Pubkey,

    // ─── Score Parameters ───
    /// 最大紹介深度
    pub max_depth: u8,
    /// 各層のコミッション率 (basis points)
    pub layer_rates: [u16; 8],
    /// Breadth weight (bp)
    pub breadth_weight: u64,
    /// Depth weight (bp)
    pub depth_weight: u64,

    // ─── Season ───
    /// 現在のシーズン番号
    pub current_season: u16,
    /// シーズン期間（秒）
    pub season_duration: i64,

    // ─── Distribution CPI ───
    /// matsuri-distribution program ID (CPI先)
    pub distribution_program: Pubkey,
    /// 現在のエポック番号 (distribution側と同期)
    pub current_epoch: u8,

    // ─── Aggregate Stats ───
    /// 全ユーザーの final_score 合計（現エポック）
    pub total_weighted_score: u128,
    /// 登録ユーザー数
    pub total_users: u32,
    /// 累計配布量
    pub total_distributed: u64,
    /// 緊急停止
    pub is_paused: bool,
    /// PDA bump
    pub bump: u8,
}

// ─────────────────────────────────────────────────────────────────────────────
// 2. User Profile (En-Mining の核心)
// ─────────────────────────────────────────────────────────────────────────────

/// ユーザーの「縁」プロファイル
/// Seeds: [b"en_profile", owner.key().as_ref()]
#[account]
#[derive(InitSpace)]
pub struct EnProfile {
    pub owner: Pubkey,
    /// 紹介元 (None = Organic / 自力参加)
    pub referrer: Option<Pubkey>,
    /// ユニーク紹介コード（8バイト、pubkey由来）
    pub referral_code: [u8; 8],

    // ─── Breadth (広がり) ───
    /// 直接紹介数
    pub direct_referrals: u32,
    /// ネットワーク全体の人数（2層+3層含む）
    pub network_size: u32,

    // ─── Depth (深さ: オフチェーン実業データ) ───
    /// ネットワーク内全体の累計決済額 (MTC lamports)
    /// Django Cranker が record_action 時に加算
    pub network_volume: u64,
    /// 直接紹介者の累計決済額
    pub direct_volume: u64,

    // ─── Computed Scores (現エポック) ───
    /// raw_score = breadth_component + depth_component
    pub raw_score: u64,
    /// final_score = raw_score × toku_multiplier × title_boost
    pub final_score: u128,
    /// 最終スコア計算エポック
    pub last_score_epoch: u8,

    // ─── Toku (徳) Staking ───
    /// 現在のステーク量 (MTC lamports)
    pub staked_amount: u64,
    /// Toku乗数 (basis points: 10000 = 1.0x, max 100000 = 10x)
    pub toku_multiplier: u32,

    // ─── 称号 (Title / Banzuke) ───
    /// 番付入り回数（累計）
    pub seasons_ranked: u16,
    /// 最高順位（歴代）
    pub best_rank: u16,
    /// 称号ブースト (basis points: 500 = +5%)
    pub title_boost_bp: u16,
    /// エヴァンジェリスト称号フラグ (SBT発行トリガー)
    pub has_evangelist_title: bool,

    // ─── Rewards ───
    /// 累計獲得報酬
    pub total_earned: u64,
    /// 未請求報酬
    pub pending_rewards: u64,
    /// 有効アクション数（シビル検出用）
    pub action_count: u32,

    // ─── Meta ───
    pub is_verified: bool,
    pub registered_at: i64,
    pub last_claim_at: i64,
    pub bump: u8,
}

// ─────────────────────────────────────────────────────────────────────────────
// 3. Season (シーズン / 番付期間)
// ─────────────────────────────────────────────────────────────────────────────

/// シーズン状態
/// Seeds: [b"season", &season_number.to_le_bytes()]
#[account]
#[derive(InitSpace)]
pub struct Season {
    pub season_number: u16,
    pub start_timestamp: i64,
    pub end_timestamp: i64,
    /// シーズン内のボーナスプール予算
    pub bonus_pool: u64,
    /// ボーナス配布済み
    pub bonus_distributed: u64,
    /// 参加者数
    pub participant_count: u32,
    /// シーズンが確定済みか
    pub is_finalized: bool,
    pub bump: u8,
}

// ─────────────────────────────────────────────────────────────────────────────
// 4. Leaderboard Entry (番付エントリー)
// ─────────────────────────────────────────────────────────────────────────────

/// ユーザーの番付ランク（シーズンごと）
/// Seeds: [b"leaderboard", &season_number.to_le_bytes(), user.as_ref()]
#[account]
#[derive(InitSpace)]
pub struct LeaderboardEntry {
    pub user: Pubkey,
    pub season_number: u16,
    /// シーズン終了時の final_score スナップショット
    pub final_score_snapshot: u128,
    /// 順位 (1 = 横綱)
    pub rank: u16,
    /// ボーナス報酬
    pub bonus_reward: u64,
    /// 称号付与済みか
    pub title_awarded: bool,
    pub bump: u8,
}

// ─────────────────────────────────────────────────────────────────────────────
// 5. Toku Stake (徳ステーキング)
// ─────────────────────────────────────────────────────────────────────────────

/// ユーザーのMTCステーキングポジション
/// Seeds: [b"toku_stake", owner.as_ref()]
#[account]
#[derive(InitSpace)]
pub struct TokuStake {
    pub owner: Pubkey,
    /// ステーク量 (MTC lamports)
    pub amount: u64,
    /// ロック開始タイムスタンプ
    pub locked_at: i64,
    /// ロック期間（秒）: 長期ロックほど乗数UP（将来拡張用）
    pub lock_duration: i64,
    /// アンロック可能タイムスタンプ
    pub unlock_at: i64,
    /// 現在の Toku 乗数 (basis points)
    pub multiplier: u32,
    pub bump: u8,
}

// ─────────────────────────────────────────────────────────────────────────────
// 6. En Event (紹介アクション記録)
// ─────────────────────────────────────────────────────────────────────────────

/// 紹介アクション記録（不変の監査ログ）
/// Seeds: [b"en_event", actor.as_ref(), &nonce.to_le_bytes()]
#[account]
#[derive(InitSpace)]
pub struct EnEvent {
    /// アクションを起こした人
    pub actor: Pubkey,
    /// 紹介者（Layer 1）
    pub referrer: Pubkey,
    /// イベントタイプ
    pub event_type: u8,
    /// 決済額 (MTC lamports)
    pub amount: u64,
    /// タイムスタンプ
    pub timestamp: i64,
    pub bump: u8,
}
