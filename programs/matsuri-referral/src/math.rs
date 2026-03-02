//! # En-Mining Scoring Engine
//!
//! A pure, deterministic mathematical library for the En-Mining protocol.
//! Designed for auditability — zero side effects, zero I/O, zero allocations.
//!
//! ## Scoring Formula
//!
//! The final score is the product of four independent components:
//!
//! ```text
//! S_final = S_raw × M_toku × B_title
//!
//! where:
//!   S_raw   = W_b × N_referrals + W_d × (V_network / D_norm)
//!   M_toku  = f(staked_mtc)  ∈ [1.0, 10.0]
//!   B_title = 1.0 + min(seasons_ranked × 0.05, 0.50)
//!
//!   W_b = 0.30  (breadth weight — network reach)
//!   W_d = 0.70  (depth weight — economic impact)
//!   D_norm = 10^9 (lamport normalization factor)
//! ```
//!
//! ## Design Principles
//!
//! 1. **Overflow-proof**: All intermediate computations use `u128`.
//! 2. **Deterministic**: Identical inputs always produce identical outputs.
//! 3. **Composable**: Each multiplier is an independent function.
//! 4. **Auditable**: Every formula is documented with its invariants.

use crate::constants::*;
use crate::errors::EnMiningError;
use anchor_lang::prelude::*;

// ─── Type Aliases (Semantic Clarity) ─────────────────────────────────────────

/// Score values are u128 internally to prevent overflow during multiplication.
/// They are truncated to u64 only at the final assignment to the PDA.
type Score128 = u128;

/// Basis points: 10_000 = 1.0×, 100_000 = 10.0×
type BasisPoints = u128;

/// The fixed-point denominator for one layer of basis-point math.
const BP_ONE: BasisPoints = 10_000;

/// The fixed-point denominator for two layers of basis-point multiplication.
const BP_SQUARED: BasisPoints = BP_ONE * BP_ONE; // 100_000_000

// ─── Hybrid Score ────────────────────────────────────────────────────────────

/// Compute the raw hybrid score from breadth (referral count) and depth
/// (network settlement volume).
///
/// # Formula
///
/// ```text
/// raw = (direct_referrals × BREADTH_WEIGHT_BP)
///     + (network_volume / DEPTH_NORMALIZER × DEPTH_WEIGHT_BP)
/// ```
///
/// # Invariants
/// - Returns 0 when both inputs are 0.
/// - Monotonically increasing in both dimensions.
/// - Depth is normalized by `DEPTH_NORMALIZER` to keep scores human-readable.
#[inline]
pub fn hybrid_score(direct_referrals: u32, network_volume: u64) -> Result<Score128> {
    let breadth: Score128 = (direct_referrals as Score128)
        .checked_mul(BREADTH_WEIGHT_BP as Score128)
        .ok_or(EnMiningError::MathOverflow)?;

    let depth: Score128 = (network_volume as Score128)
        .checked_div(DEPTH_NORMALIZER as Score128)
        .unwrap_or(0)
        .checked_mul(DEPTH_WEIGHT_BP as Score128)
        .ok_or(EnMiningError::MathOverflow)?;

    breadth
        .checked_add(depth)
        .ok_or_else(|| error!(EnMiningError::MathOverflow))
}

// ─── Toku Multiplier ─────────────────────────────────────────────────────────

/// Determine the Toku (徳) staking multiplier for a given staked amount.
///
/// Uses a tiered lookup table defined in [`TOKU_TIERS`].
/// The highest tier whose threshold is met determines the multiplier.
///
/// # Returns
/// Multiplier in basis points (10_000 = 1.0×, 100_000 = 10.0×).
///
/// # Complexity
/// O(T) where T = number of tiers (currently 5). Constant in practice.
#[inline]
pub fn toku_multiplier(staked_amount: u64) -> u32 {
    TOKU_TIERS
        .iter()
        .rev()
        .find(|&&(threshold, _)| staked_amount >= threshold)
        .map(|&(_, mult)| mult)
        .unwrap_or(TOKU_TIERS[0].1)
}

// ─── Title Boost ─────────────────────────────────────────────────────────────

/// Calculate the permanent title boost from Banzuke seasons ranked.
///
/// Each season ranked grants +5% (500 basis points), capped at +50% (5000 bp).
///
/// # Formula
/// ```text
/// boost_bp = min(seasons_ranked × 500, 5000)
/// total_bp = 10_000 + boost_bp   // 1.0× base + boost
/// ```
#[inline]
pub fn title_boost_bp(seasons_ranked: u16) -> BasisPoints {
    let boost = core::cmp::min(
        (seasons_ranked as BasisPoints) * (TITLE_BOOST_PER_SEASON_BP as BasisPoints),
        MAX_TITLE_BOOST_BP as BasisPoints,
    );
    BP_ONE + boost
}

// ─── Final Score Composition ─────────────────────────────────────────────────

/// Compose the final score from all four components.
///
/// # Formula
/// ```text
/// final = raw_score × toku_bp × title_bp / BP_SQUARED
/// ```
///
/// # Overflow Analysis
/// - `raw_score` ≤ ~10^15 (max realistic referrals × weight + max volume × weight)
/// - `toku_bp`   ≤ 100_000 (10×)
/// - `title_bp`  ≤  15_000 (1.5×)
/// - Product     ≤ ~1.5 × 10^24, well within u128 range (3.4 × 10^38).
#[inline]
pub fn compose_final_score(
    raw_score: Score128,
    toku_bp: u32,
    seasons_ranked: u16,
) -> Result<u128> {
    let title_bp = title_boost_bp(seasons_ranked);

    raw_score
        .checked_mul(toku_bp as Score128)
        .ok_or(EnMiningError::MathOverflow)?
        .checked_mul(title_bp)
        .ok_or(EnMiningError::MathOverflow)?
        .checked_div(BP_SQUARED)
        .ok_or_else(|| error!(EnMiningError::MathOverflow))
}

/// Recalculate a profile's scores in-place. Returns (old_final, new_final)
/// so the caller can update the global aggregate via diff.
///
/// This is a convenience wrapper around the three pure functions above.
pub fn recalculate(
    direct_referrals: u32,
    network_volume: u64,
    toku_multiplier_bp: u32,
    seasons_ranked: u16,
    old_final: u128,
) -> Result<(u64, u128, u128)> {
    let raw = hybrid_score(direct_referrals, network_volume)?;
    let raw_u64 = raw as u64;
    let new_final = compose_final_score(raw, toku_multiplier_bp, seasons_ranked)?;
    Ok((raw_u64, new_final, old_final))
}

// ─── Reward Distribution ─────────────────────────────────────────────────────

/// Calculate a user's proportional share of the vault.
///
/// # Formula
/// ```text
/// share = vault_balance × user_score / total_weighted_score
/// ```
///
/// # Safety
/// Returns 0 if `total_score` is 0 (no division by zero).
#[inline]
pub fn proportional_share(vault_balance: u64, user_score: u128, total_score: u128) -> u64 {
    if total_score == 0 || user_score == 0 {
        return 0;
    }
    (vault_balance as u128)
        .saturating_mul(user_score)
        .checked_div(total_score)
        .unwrap_or(0) as u64
}

// ─── Tests ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hybrid_score_zero_inputs() {
        assert_eq!(hybrid_score(0, 0).unwrap(), 0);
    }

    #[test]
    fn test_hybrid_score_breadth_only() {
        // 10 referrals × 3000 = 30_000
        assert_eq!(hybrid_score(10, 0).unwrap(), 30_000);
    }

    #[test]
    fn test_hybrid_score_depth_only() {
        // 10^9 volume / 10^9 normalizer × 7000 = 7000
        assert_eq!(hybrid_score(0, 1_000_000_000).unwrap(), 7_000);
    }

    #[test]
    fn test_toku_multiplier_tiers() {
        assert_eq!(toku_multiplier(0), 10000);              // 1.0x
        assert_eq!(toku_multiplier(999_999_999_999), 10000); // below tier 1
        assert_eq!(toku_multiplier(1_000_000_000_000), 15000); // 1.5x
        assert_eq!(toku_multiplier(1_000_000_000_000_000), 100000); // 10x
    }

    #[test]
    fn test_title_boost_cap() {
        assert_eq!(title_boost_bp(0), 10_000);   // 1.0x
        assert_eq!(title_boost_bp(1), 10_500);   // 1.05x
        assert_eq!(title_boost_bp(10), 15_000);  // 1.5x (cap)
        assert_eq!(title_boost_bp(100), 15_000); // still capped
    }

    #[test]
    fn test_compose_final_score_identity() {
        // raw=10000, toku=1.0x, title=1.0x → 10000
        let result = compose_final_score(10_000, 10_000, 0).unwrap();
        assert_eq!(result, 10_000u128);
    }

    #[test]
    fn test_compose_final_score_with_multipliers() {
        // raw=10000, toku=3.0x (30000), title=1.1x (2 seasons)
        let result = compose_final_score(10_000, 30_000, 2).unwrap();
        // 10000 × 30000 × 11000 / 100_000_000 = 33_000
        assert_eq!(result, 33_000u128);
    }

    #[test]
    fn test_proportional_share() {
        // 1000 vault, user 25%, total 100
        assert_eq!(proportional_share(1000, 25, 100), 250);
    }

    #[test]
    fn test_proportional_share_zero_total() {
        assert_eq!(proportional_share(1000, 50, 0), 0);
    }
}
