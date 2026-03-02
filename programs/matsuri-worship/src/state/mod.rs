use anchor_lang::prelude::*;

/// ============================================================================
/// Worship Routing Engine — On-Chain State
/// ============================================================================
///
/// ## アーキテクチャ: ReFi × Culture OS
/// ```
/// WorshipConfig (Global)
///     │
///     ├── SacredSite (per-site) ── DailySiteState (per-site-per-day)
///     │                                │
///     │                                └── VisitRecord (per-user-per-site-per-day)
///     │
///     ├── PilgrimProfile (per-user)
///     │
///     └── SponsoredBeacon (per-sponsor-per-site)
/// ```
///
/// ## 報酬計算式 (Open Source — 完全公開)
/// ```
/// base_pool = site.daily_pool
/// pioneer_bonus = base_pool / (visit_order + 1)     ← 先行者利益
/// dynamic_mult  = site.dynamic_multiplier / 10000   ← 混雑分散
/// regional_mult = REGIONAL_TIERS[site.tier] / 10000 ← 地方優遇
/// streak_mult   = 1.0 + streak_days × 0.02          ← 連続ボーナス
/// omikuji_mult  = OMIKUJI_MULTIPLIERS[luck] / 10000 ← おみくじ
/// beacon_bonus  = beacon.bonus_per_visit (if active) ← スポンサー報酬
///
/// final_reward = pioneer_bonus × dynamic × regional × streak × omikuji + beacon_bonus
/// ```

// ─────────────────────────────────────────────────────────────────────────────
// 1. Global Config
// ─────────────────────────────────────────────────────────────────────────────

/// 巡礼分散エンジン・グローバル設定
/// Seeds: [b"worship_config"]
#[account]
#[derive(InitSpace)]
pub struct WorshipConfig {
    pub authority: Pubkey,
    pub reward_mint: Pubkey,
    pub reward_vault: Pubkey,
    /// おみくじ確率テーブル (合計=10000bp)
    pub omikuji_probabilities: [u16; 5],
    /// 登録サイト数
    pub total_sites: u32,
    /// 累計訪問数
    pub total_visits: u64,
    /// 累計配布量
    pub total_distributed: u64,
    pub is_paused: bool,
    pub bump: u8,
}

// ─────────────────────────────────────────────────────────────────────────────
// 2. Sacred Site（聖地マスタ）
// ─────────────────────────────────────────────────────────────────────────────

/// 聖地アカウント
/// Seeds: [b"sacred_site", &site_id.to_le_bytes()]
#[account]
#[derive(InitSpace)]
pub struct SacredSite {
    pub site_id: u32,
    /// GPS座標（1e6精度: 35.681236 → 35681236）
    pub latitude: i32,
    pub longitude: i32,
    /// 地方ティア (0=メジャー, 1=中規模, 2=地方, 3=秘境)
    pub regional_tier: u8,

    // ─── Pioneer Bonus ───
    /// 1日の基本マイニングプール (MTC lamports)
    /// Admin がサイトごとにセット。人気スポットは低く、穴場は高く。
    pub daily_pool: u64,

    // ─── Dynamic Multiplier ───
    /// リアルタイム倍率 (basis points: 10000 = 1.0x)
    /// Admin/Cranker がライブ更新。混雑地は下げ、過疎地は上げる。
    pub dynamic_multiplier: u16,

    // ─── B2B/B2G Beacon ───
    /// スポンサード・ビーコンが有効か
    pub has_active_beacon: bool,

    /// サイトが有効か
    pub is_active: bool,
    /// 累計訪問数
    pub total_visits: u64,
    pub bump: u8,
}

// ─────────────────────────────────────────────────────────────────────────────
// 3. Daily Site State（日次サイト状態 — Pioneer Bonus の核心）
// ─────────────────────────────────────────────────────────────────────────────

/// その日のサイト状態
/// Seeds: [b"daily_state", &site_id.to_le_bytes(), &epoch_day.to_le_bytes()]
#[account]
#[derive(InitSpace)]
pub struct DailySiteState {
    pub site_id: u32,
    /// エポック日 (unix_timestamp / 86400)
    pub epoch_day: u32,
    /// その日の訪問者数（Pioneer Bonus 計算の基準）
    pub visit_count: u32,
    /// その日に配布された量
    pub distributed_today: u64,
    pub bump: u8,
}

// ─────────────────────────────────────────────────────────────────────────────
// 4. Visit Record（訪問記録）
// ─────────────────────────────────────────────────────────────────────────────

/// 訪問記録
/// Seeds: [b"visit_record", visitor.as_ref(), &site_id.to_le_bytes(), &epoch_day.to_le_bytes()]
#[account]
#[derive(InitSpace)]
pub struct VisitRecord {
    pub visitor: Pubkey,
    pub site_id: u32,
    pub epoch_day: u32,
    /// その日のこのサイトで何番目の訪問者だったか (1-indexed)
    pub visit_order: u32,
    /// 獲得報酬
    pub reward_earned: u64,
    /// おみくじ結果 (0=大吉, 1=吉, 2=小吉, 3=末吉, 4=凶)
    pub omikuji_result: u8,
    pub timestamp: i64,
    pub bump: u8,
}

// ─────────────────────────────────────────────────────────────────────────────
// 5. Pilgrim Profile（巡礼者プロファイル）
// ─────────────────────────────────────────────────────────────────────────────

/// 巡礼者アカウント
/// Seeds: [b"pilgrim", owner.as_ref()]
#[account]
#[derive(InitSpace)]
pub struct PilgrimProfile {
    pub owner: Pubkey,
    /// 累計訪問サイト数
    pub total_sites_visited: u32,
    /// 累計訪問回数
    pub total_visits: u32,
    /// 連続参拝ストリーク（日数）
    pub streak_days: u16,
    /// 最終参拝日 (epoch_day)
    pub last_visit_day: u32,
    /// 累計獲得報酬
    pub total_earned: u64,
    /// 未請求報酬
    pub pending_rewards: u64,
    /// 大吉の回数
    pub daikichi_count: u16,
    /// オフチェーン認証済み
    pub is_verified: bool,
    pub bump: u8,
}

// ─────────────────────────────────────────────────────────────────────────────
// 6. Sponsored Beacon（B2B/B2G スポンサード・ビーコン）
// ─────────────────────────────────────────────────────────────────────────────

/// スポンサーがデポジットした期間限定高報酬ビーコン
/// Seeds: [b"beacon", &site_id.to_le_bytes(), sponsor.as_ref()]
///
/// ## ビジネスモデル (Open Source)
/// 自治体・企業が MTC をデポジット → サイトに期間限定の高報酬ビーコンを設置
/// → 観光客が殺到 → 地域経済が活性化 → MTC の実需が増加
#[account]
#[derive(InitSpace)]
pub struct SponsoredBeacon {
    /// スポンサー（自治体、企業）のウォレット
    pub sponsor: Pubkey,
    pub site_id: u32,
    /// デポジット総額
    pub total_deposit: u64,
    /// 残高
    pub remaining_balance: u64,
    /// 1訪問あたりのボーナス報酬
    pub bonus_per_visit: u64,
    /// ビーコン開始日
    pub start_timestamp: i64,
    /// ビーコン終了日
    pub end_timestamp: i64,
    /// 有効フラグ
    pub is_active: bool,
    /// このビーコン経由の訪問者数
    pub visits_generated: u32,
    pub bump: u8,
}
