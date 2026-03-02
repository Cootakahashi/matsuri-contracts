/// ============================================================================
/// En-Mining（縁マイニング）Protocol — Constants
/// ============================================================================
/// 世界初の「縁」をマイニングするプロトコル。
/// 広がり（breadth）×深さ（depth）×徳（stake）= En Score
/// ============================================================================

// ───────────────── PDA Seeds ─────────────────
pub const EN_CONFIG_SEED: &[u8] = b"en_config";
pub const EN_PROFILE_SEED: &[u8] = b"en_profile";
pub const EN_EVENT_SEED: &[u8] = b"en_event";
pub const EN_VAULT_SEED: &[u8] = b"en_vault";
pub const SEASON_SEED: &[u8] = b"season";
pub const LEADERBOARD_ENTRY_SEED: &[u8] = b"leaderboard";
pub const TOKU_STAKE_SEED: &[u8] = b"toku_stake";

// ───────────────── Referral Depth ─────────────────
pub const MAX_REFERRAL_DEPTH: u8 = 3;

// ───────────────── Hybrid Score Weights (basis points) ─────────────────
/// breadth_score = direct_referrals × BREADTH_WEIGHT_BP
pub const BREADTH_WEIGHT_BP: u64 = 3000; // 30%
/// depth_score = total_network_volume × DEPTH_WEIGHT_BP / DEPTH_NORMALIZER
pub const DEPTH_WEIGHT_BP: u64 = 7000;   // 70% — 実業経済効果を重視
/// Depth normalizer: 1 SOL (10^9 lamports) = 1 depth point
pub const DEPTH_NORMALIZER: u64 = 1_000_000_000;

// ───────────────── Layer Commission Rates (from action amount) ─────────────
/// Layer 1 (直接): 5%, Layer 2: 2%, Layer 3: 1%
pub const DEFAULT_LAYER_RATES: [u16; 8] = [500, 200, 100, 0, 0, 0, 0, 0];

// ───────────────── Toku Multiplier ─────────────────
/// ステーキング量に応じた乗数テーブル (basis points → 10000 = 1.0x)
/// 0 MTC = 1.0x, 1K = 1.5x, 10K = 3x, 100K = 5x, 1M+ = 10x
pub const TOKU_TIERS: [(u64, u32); 5] = [
    (0,                    10000),  // 0 MTC        → 1.0x
    (1_000_000_000_000,    15000),  // 1,000 MTC    → 1.5x
    (10_000_000_000_000,   30000),  // 10,000 MTC   → 3.0x
    (100_000_000_000_000,  50000),  // 100,000 MTC  → 5.0x
    (1_000_000_000_000_000, 100000), // 1,000,000 MTC → 10.0x
];

// ───────────────── Season / Leaderboard ─────────────────
/// デフォルトシーズン期間: 90日
pub const DEFAULT_SEASON_DURATION: i64 = 7_776_000;
/// 番付ボーナスプール配分 (エポック予算の何%)
pub const BANZUKE_BONUS_POOL_BP: u16 = 1000; // 10%
/// 番付上位ランク数
pub const BANZUKE_TOP_RANKS: u8 = 10;
/// 称号ブースト（永続マイニング効率UP）: 上位入り1回ごとに+5%
pub const TITLE_BOOST_PER_SEASON_BP: u16 = 500;
/// 称号ブースト上限
pub const MAX_TITLE_BOOST_BP: u16 = 5000; // 50%

// ───────────────── Rate Limits ─────────────────
pub const CLAIM_COOLDOWN_SECONDS: i64 = 86400;
pub const MIN_ACTIONS_FOR_CLAIM: u8 = 1;
