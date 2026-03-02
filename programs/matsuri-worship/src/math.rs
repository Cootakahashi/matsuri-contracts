//! # Worship Routing Engine — Mining Math
//!
//! Pure mathematical library for the Worship Routing Engine.
//! Implements the Pioneer Bonus decay curve, dynamic multiplier composition,
//! streak bonuses, and omikuji probability resolution.
//!
//! ## Reward Formula
//!
//! ```text
//! R_final = R_pioneer × M_dynamic × M_regional × M_streak × M_omikuji
//!
//! where:
//!   R_pioneer  = daily_pool / visit_order       (harmonic decay)
//!   M_dynamic  = dynamic_multiplier / 10_000    ∈ [0.001, 50.0]
//!   M_regional = TIER_TABLE[tier] / 10_000      ∈ {1.0, 2.0, 5.0, 10.0}
//!   M_streak   = 1.0 + min(days × 0.02, 0.50)
//!   M_omikuji  = OMIKUJI_TABLE[result] / 10_000 ∈ {1.0, 1.2, 1.5, 3.0}
//! ```
//!
//! ## Pioneer Bonus — The Harmonic Decay Curve
//!
//! The Pioneer Bonus follows a harmonic series: `reward(n) = pool / n`.
//!
//! This curve has a remarkable property: the sum of all rewards for N visitors
//! converges to `pool × H(N)` where H(N) is the N-th harmonic number
//! (≈ ln(N) + γ, where γ ≈ 0.5772 is the Euler-Mascheroni constant).
//!
//! For 100 daily visitors: total ≈ pool × 5.19 (effectively 5.2× the base pool).
//! This slight "inflation" is by design — it rewards early adopters while still
//! giving meaningful rewards to later visitors.
//!
//! | Visit Order |  % of Pool | Cumulative % |
//! |:-----------:|:----------:|:------------:|
//! |      1      |   100.0%   |    100.0%    |
//! |      2      |    50.0%   |    150.0%    |
//! |      5      |    20.0%   |    228.3%    |
//! |     10      |    10.0%   |    292.9%    |
//! |     50      |     2.0%   |    449.2%    |
//! |    100      |     1.0%   |    518.7%    |

use crate::constants::*;
use crate::errors::WorshipError;
use anchor_lang::prelude::*;

// ─── Type Aliases ────────────────────────────────────────────────────────────

type Reward128 = u128;
const BP: Reward128 = 10_000;
const BP_SQ: Reward128 = BP * BP; // 100_000_000

// ─── Pioneer Bonus ───────────────────────────────────────────────────────────

/// Calculate the Pioneer Bonus for the n-th visitor of the day.
///
/// # Formula
/// ```text
/// pioneer_reward = daily_pool / visit_order
/// ```
///
/// # Arguments
/// - `daily_pool`: The site's configured daily mining pool (MTC lamports).
/// - `visit_order`: 1-indexed position of this visitor today.
///
/// # Panics
/// Never. Returns 0 if `visit_order` is 0 (should not happen).
#[inline]
pub fn pioneer_reward(daily_pool: u64, visit_order: u32) -> u64 {
    if visit_order == 0 { return 0; }
    (daily_pool as Reward128 / visit_order as Reward128) as u64
}

// ─── Dynamic Multiplier ─────────────────────────────────────────────────────

/// Apply the dynamic congestion-routing multiplier.
///
/// This is the "reverse Uber surge": crowded sites get penalized (0.1×),
/// while frontier sites get boosted (up to 50×).
///
/// # Arguments
/// - `base_reward`: The reward before dynamic adjustment.
/// - `multiplier_bp`: Basis points (10_000 = 1.0×).
#[inline]
pub fn apply_dynamic(base_reward: u64, multiplier_bp: u16) -> Reward128 {
    (base_reward as Reward128) * (multiplier_bp as Reward128)
    // Note: caller must divide by BP at the appropriate point in the chain.
}

// ─── Regional Tier ───────────────────────────────────────────────────────────

/// Look up the regional tier multiplier.
///
/// # Tier Table
/// | Tier | Label   | Multiplier | Examples                    |
/// |:----:|:--------|:----------:|:----------------------------|
/// |  0   | メジャー |    1.0×    | 浅草寺、清水寺、伏見稲荷    |
/// |  1   | 中規模   |    2.0×    | 地方県庁所在地の一宮        |
/// |  2   | 地方     |    5.0×    | 田舎の歴史ある古社          |
/// |  3   | 秘境     |   10.0×    | 山奥の霊場、離島の御嶽      |
#[inline]
pub fn regional_multiplier(tier: u8) -> u32 {
    let idx = core::cmp::min(tier as usize, REGIONAL_TIER_MULTIPLIERS.len() - 1);
    REGIONAL_TIER_MULTIPLIERS[idx]
}

// ─── Streak ──────────────────────────────────────────────────────────────────

/// Calculate the streak bonus multiplier in basis points.
///
/// +2% per consecutive day, capped at +50%.
///
/// # Formula
/// ```text
/// streak_bp = 10_000 + min(streak_days × 200, 5_000)
/// ```
#[inline]
pub fn streak_multiplier_bp(streak_days: u16) -> Reward128 {
    let bonus = core::cmp::min(
        (streak_days as u16).saturating_mul(STREAK_BONUS_PER_DAY_BP),
        MAX_STREAK_BONUS_BP,
    );
    BP + bonus as Reward128
}

// ─── Omikuji ─────────────────────────────────────────────────────────────────

/// Resolve an omikuji result from a pseudo-random value and probability table.
///
/// # Arguments
/// - `random_value`: A value in [0, 10_000), derived from visitor pubkey × slot.
/// - `probabilities`: Cumulative probability buckets summing to 10_000.
///
/// # Returns
/// Index into the result table: 0=大吉, 1=吉, 2=小吉, 3=末吉, 4=凶
#[inline]
pub fn resolve_omikuji(random_value: u16, probabilities: &[u16; 5]) -> u8 {
    let mut cumulative = 0u16;
    for (i, &p) in probabilities.iter().enumerate() {
        cumulative = cumulative.saturating_add(p);
        if random_value < cumulative {
            return i as u8;
        }
    }
    4 // fallback: 凶
}

/// Get the multiplier for an omikuji result.
#[inline]
pub fn omikuji_multiplier(result: u8) -> Reward128 {
    let idx = core::cmp::min(result as usize, OMIKUJI_MULTIPLIERS.len() - 1);
    OMIKUJI_MULTIPLIERS[idx] as Reward128
}

// ─── Composite Reward ────────────────────────────────────────────────────────

/// Compose the final worship mining reward from all components.
///
/// # Formula
/// ```text
/// final = pioneer × dynamic × regional × streak × omikuji / BP^4
/// ```
///
/// # Overflow Analysis
/// - pioneer   ≤ 10^15 (max daily pool in lamports)
/// - dynamic   ≤ 50_000 (50×)
/// - regional  ≤ 100_000 (10×)
/// - streak    ≤ 15_000 (1.5×)
/// - omikuji   ≤ 30_000 (3×)
/// - Product   ≤ ~2.25 × 10^33, within u128 range.
///
/// We split the division into two `BP_SQ` divisions to avoid loss of precision
/// on intermediate values.
pub fn compose_reward(
    daily_pool: u64,
    visit_order: u32,
    dynamic_bp: u16,
    regional_tier: u8,
    streak_days: u16,
    omikuji_result: u8,
) -> Result<u64> {
    let pioneer = pioneer_reward(daily_pool, visit_order);

    // Phase 1: pioneer × dynamic × regional / BP²
    let phase1 = (pioneer as Reward128)
        .checked_mul(dynamic_bp as Reward128)
        .ok_or(WorshipError::MathOverflow)?
        .checked_mul(regional_multiplier(regional_tier) as Reward128)
        .ok_or(WorshipError::MathOverflow)?
        .checked_div(BP_SQ)
        .ok_or(WorshipError::MathOverflow)?;

    // Phase 2: × streak × omikuji / BP²
    let phase2 = phase1
        .checked_mul(streak_multiplier_bp(streak_days))
        .ok_or(WorshipError::MathOverflow)?
        .checked_mul(omikuji_multiplier(omikuji_result))
        .ok_or(WorshipError::MathOverflow)?
        .checked_div(BP_SQ)
        .ok_or(WorshipError::MathOverflow)?;

    Ok(phase2 as u64)
}

// ─── Pseudo-Random Generation ────────────────────────────────────────────────

/// Generate a pseudo-random value for omikuji from visitor pubkey and slot.
///
/// Uses a simple multiplicative hash that is NOT cryptographically secure,
/// but sufficient for on-chain lottery where the slot is the entropy source.
///
/// # Algorithm
/// ```text
/// hash = ((key[0] ⊕ slot_lo) × 257 + (key[1] ⊕ slot_hi) × 251) mod 10_000
/// ```
#[inline]
pub fn pseudo_random(visitor_key_bytes: &[u8; 32], slot: u64) -> u16 {
    let a = (visitor_key_bytes[0] as u16) ^ ((slot & 0xFF) as u16);
    let b = (visitor_key_bytes[1] as u16) ^ (((slot >> 8) & 0xFF) as u16);
    a.wrapping_mul(257).wrapping_add(b.wrapping_mul(251)) % 10_000
}

// ─── Tests ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pioneer_reward_first_visitor() {
        assert_eq!(pioneer_reward(1_000_000, 1), 1_000_000);
    }

    #[test]
    fn test_pioneer_reward_tenth_visitor() {
        assert_eq!(pioneer_reward(1_000_000, 10), 100_000);
    }

    #[test]
    fn test_pioneer_reward_hundredth_visitor() {
        assert_eq!(pioneer_reward(1_000_000, 100), 10_000);
    }

    #[test]
    fn test_pioneer_decay_ratio() {
        // Verify harmonic decay: reward(n) / reward(1) = 1/n
        let pool = 1_000_000_000u64;
        let r1 = pioneer_reward(pool, 1);
        let r10 = pioneer_reward(pool, 10);
        let r100 = pioneer_reward(pool, 100);
        assert_eq!(r1 / r10, 10);
        assert_eq!(r1 / r100, 100);
    }

    #[test]
    fn test_streak_cap() {
        assert_eq!(streak_multiplier_bp(0), 10_000);    // 1.0x
        assert_eq!(streak_multiplier_bp(5), 11_000);    // 1.1x
        assert_eq!(streak_multiplier_bp(25), 15_000);   // 1.5x (cap)
        assert_eq!(streak_multiplier_bp(100), 15_000);  // still capped
    }

    #[test]
    fn test_resolve_omikuji_boundaries() {
        let probs = DEFAULT_OMIKUJI_PROBS;
        assert_eq!(resolve_omikuji(0, &probs), 0);       // 大吉
        assert_eq!(resolve_omikuji(499, &probs), 0);     // 大吉 (boundary)
        assert_eq!(resolve_omikuji(500, &probs), 1);     // 吉
        assert_eq!(resolve_omikuji(9999, &probs), 4);    // 凶
    }

    #[test]
    fn test_compose_reward_no_multipliers() {
        // pool=1M, 1st visitor, 1.0x dynamic, tier 0, no streak, 末吉 (1.0x)
        let reward = compose_reward(1_000_000, 1, 10_000, 0, 0, 3).unwrap();
        assert_eq!(reward, 1_000_000);
    }

    #[test]
    fn test_compose_reward_frontier() {
        // pool=1M, 1st visitor, 50x dynamic, tier 3 (10x), 10-day streak, 大吉 (3x)
        let reward = compose_reward(1_000_000, 1, 50_000, 3, 10, 0).unwrap();
        // 1M × 5.0 × 10.0 × 1.2 × 3.0 = 180_000_000
        assert_eq!(reward, 180_000_000);
    }

    #[test]
    fn test_compose_reward_overtourism_penalty() {
        // pool=1M, 100th visitor, 0.1x dynamic, tier 0, no streak, 末吉
        let reward = compose_reward(1_000_000, 100, 100, 0, 0, 3).unwrap();
        // 10_000 × 0.01 × 1.0 × 1.0 × 1.0 = 100
        assert_eq!(reward, 100);
    }
}
