use anchor_lang::prelude::*;

pub mod constants;
pub mod errors;
pub mod math;
pub mod instructions;
pub mod state;

use instructions::*;

declare_id!("2tkDYpBvamghkKbqPDqRz3P7Mc5UR2VXXGSWMnQY9E9C");

/// ============================================================================
/// Worship Routing Engine（巡礼分散エンジン）
/// ============================================================================
/// ReFi（再生金融）の究極形。
/// トークンの力で現実世界のオーバーツーリズムという社会課題を解決する
/// Culture OS のインフラレイヤー。
///
/// ## 3つの革命的メカニクス
/// 1. **Pioneer Bonus**: 先行者利益 — 1/n 減衰カーブで早い者勝ちのゲーム性
/// 2. **Dynamic Multiplier**: 混雑分散 — Uberサージの逆。人がいない場所ほど稼げる
/// 3. **Sponsored Beacon**: B2B/B2G — 自治体がMTC買って観光客を誘導 = 実需
#[program]
pub mod matsuri_worship {
    use super::*;

    // ─── Setup ───

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        instructions::initialize::handler(ctx)
    }

    pub fn register_site(
        ctx: Context<RegisterSite>,
        site_id: u32,
        latitude: i32,
        longitude: i32,
        regional_tier: u8,
        daily_pool: u64,
        dynamic_multiplier: u16,
    ) -> Result<()> {
        instructions::register_site::handler(
            ctx, site_id, latitude, longitude, regional_tier, daily_pool, dynamic_multiplier,
        )
    }

    // ─── Mining ───

    pub fn check_in(
        ctx: Context<CheckIn>,
        proof_hash: [u8; 32],
        epoch_day: u32,
    ) -> Result<()> {
        instructions::check_in::handler(ctx, proof_hash, epoch_day)
    }

    pub fn claim_mining_rewards(ctx: Context<ClaimMiningRewards>) -> Result<()> {
        instructions::claim_mining_rewards::handler(ctx)
    }

    // ─── Dynamic Routing ───

    pub fn update_multiplier(
        ctx: Context<UpdateMultiplier>,
        new_multiplier: u16,
    ) -> Result<()> {
        instructions::update_multiplier::handler(ctx, new_multiplier)
    }

    // ─── B2B/B2G Beacons ───

    pub fn deposit_beacon(
        ctx: Context<DepositBeacon>,
        deposit_amount: u64,
        bonus_per_visit: u64,
        duration_seconds: i64,
    ) -> Result<()> {
        instructions::deposit_beacon::handler(
            ctx, deposit_amount, bonus_per_visit, duration_seconds,
        )
    }

    // ─── Admin ───

    pub fn pause(ctx: Context<AdminAction>) -> Result<()> {
        instructions::admin::pause(ctx)
    }

    pub fn unpause(ctx: Context<AdminAction>) -> Result<()> {
        instructions::admin::unpause(ctx)
    }

    pub fn update_omikuji(ctx: Context<AdminAction>, probabilities: [u16; 5]) -> Result<()> {
        instructions::admin::update_omikuji(ctx, probabilities)
    }
}
