/// ============================================================================
/// Worship Routing Engine（巡礼分散エンジン）— Constants
/// ============================================================================
/// ReFi（再生金融）の究極形。トークンの力で現実世界のオーバーツーリズムを解決する。
/// Culture OS のインフラレイヤー。

// ───────────────── PDA Seeds ─────────────────
pub const WORSHIP_CONFIG_SEED: &[u8] = b"worship_config";
pub const SACRED_SITE_SEED: &[u8] = b"sacred_site";
pub const VISIT_RECORD_SEED: &[u8] = b"visit_record";
pub const PILGRIM_SEED: &[u8] = b"pilgrim";
pub const WORSHIP_VAULT_SEED: &[u8] = b"worship_vault";
pub const DAILY_SITE_STATE_SEED: &[u8] = b"daily_state";
pub const SPONSORED_BEACON_SEED: &[u8] = b"beacon";

// ───────────────── Pioneer Bonus Curve ─────────────────
/// 1番目 = 100%, n番目 = PIONEER_BASE / (n + PIONEER_DECAY_OFFSET)
/// 結果として: 1番目≈100%, 5番目≈33%, 10番目≈18%, 50番目≈4%, 100番目≈2%
pub const PIONEER_BASE_BP: u64 = 10000;       // 100% base
pub const PIONEER_DECAY_OFFSET: u64 = 0;      // floor(BASE / (n + OFFSET))

// ───────────────── Dynamic Multiplier ─────────────────
/// Admin がリアルタイムにセットできる倍率範囲
pub const MIN_DYNAMIC_MULTIPLIER: u16 = 10;      // 0.1x (オーバーツーリズム警戒)
pub const MAX_DYNAMIC_MULTIPLIER: u16 = 50000;   // 50x  (フロンティアボーナス)
pub const DEFAULT_DYNAMIC_MULTIPLIER: u16 = 10000; // 1.0x

// ───────────────── Regional Tiers ─────────────────
/// 地方ティア (0=メジャー, 1=中規模, 2=地方, 3=秘境)
pub const REGIONAL_TIER_MULTIPLIERS: [u32; 4] = [
    10000,  // Tier 0: 有名 (1.0x) — 浅草寺、清水寺
    20000,  // Tier 1: 中規模 (2.0x) — 地方県庁所在地
    50000,  // Tier 2: 地方 (5.0x) — 田舎の歴史的神社
    100000, // Tier 3: 秘境 (10.0x) — 山奥の霊場
];

// ───────────────── Streak Bonus ─────────────────
/// 連続参拝日数ボーナス (basis points, 10000 = 1.0x)
pub const STREAK_BONUS_PER_DAY_BP: u16 = 200;  // +2% per day
pub const MAX_STREAK_BONUS_BP: u16 = 5000;      // max +50%

// ───────────────── Omikuji ─────────────────
/// 大吉:5%, 吉:15%, 小吉:30%, 末吉:35%, 凶:15%
pub const DEFAULT_OMIKUJI_PROBS: [u16; 5] = [500, 1500, 3000, 3500, 1500];
pub const OMIKUJI_MULTIPLIERS: [u16; 5] = [30000, 15000, 12000, 10000, 10000];
// 大吉=3x, 吉=1.5x, 小吉=1.2x, 末吉=1x, 凶=1x

// ───────────────── Limits ─────────────────
pub const MIN_VISIT_INTERVAL: i64 = 14400;    // 4時間（同一スポット）
pub const SECONDS_PER_DAY: i64 = 86400;
