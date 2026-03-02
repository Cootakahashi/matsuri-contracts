use anchor_lang::prelude::*;

pub mod constants;
pub mod errors;
pub mod math;
pub mod instructions;
pub mod state;

use instructions::*;

declare_id!("6DVfJwEbYvezKnBAXFVPQ4jzuPMYj4adgprCLbvzbxSW");

/// ============================================================================
/// En-Mining（縁マイニング）Protocol
/// ============================================================================
/// 世界初の「縁」をマイニングするプロトコル。
/// 単なるアフィリエイトではなく、実業×Web3のゲーム性が融合した
/// バイラルグロースエンジン。
///
/// ## 4つの革命的メカニクス
/// 1. **ハイブリッドスコア**: 広がり(breadth) × 深さ(depth)
/// 2. **縁の番付**: シーズン・リーダーボード with 永続称号
/// 3. **徳マルチプライヤー**: MTCステーキングで最大10倍乗数
/// 4. **相対分配**: エポック予算からの proportional share (インフレ防止)
///
/// ## セキュリティモデル (Open Source)
/// - 全ての報酬ロジックはオンチェーンで検証可能
/// - Vault authority = PDA only（人間の鍵では引き出し不可）
/// - 128bit 中間演算でオーバーフロー不可能
/// - スコア計算式は完全に公開・監査可能
#[program]
pub mod matsuri_referral {
    use super::*;

    // ─── Initialization ───

    pub fn initialize(
        ctx: Context<Initialize>,
        season_duration: i64,
        distribution_program: Pubkey,
    ) -> Result<()> {
        instructions::initialize::handler(ctx, season_duration, distribution_program)
    }

    // ─── User Actions ───

    pub fn register_profile(ctx: Context<RegisterProfile>) -> Result<()> {
        instructions::register_profile::handler(ctx)
    }

    pub fn set_verified(ctx: Context<SetVerified>) -> Result<()> {
        instructions::set_verified::handler(ctx)
    }

    pub fn register_referral(ctx: Context<RegisterReferral>, referral_code: [u8; 8]) -> Result<()> {
        instructions::register_referral::handler(ctx, referral_code)
    }

    // ─── Core Mining ───

    pub fn record_action(
        ctx: Context<RecordAction>,
        event_type: u8,
        amount: u64,
        nonce: u64,
    ) -> Result<()> {
        instructions::record_action::handler(ctx, event_type, amount, nonce)
    }

    pub fn recalculate_score(ctx: Context<RecalculateScore>) -> Result<()> {
        instructions::recalculate_score::handler(ctx)
    }

    // ─── Toku (徳) Staking ───

    pub fn stake_toku(ctx: Context<StakeToku>, amount: u64, lock_duration: i64) -> Result<()> {
        instructions::stake_toku::handler(ctx, amount, lock_duration)
    }

    pub fn unstake_toku(ctx: Context<UnstakeToku>, amount: u64) -> Result<()> {
        instructions::unstake_toku::handler(ctx, amount)
    }

    // ─── Season / Banzuke (番付) ───

    pub fn start_season(ctx: Context<StartSeason>) -> Result<()> {
        instructions::start_season::handler(ctx)
    }

    pub fn finalize_season(ctx: Context<FinalizeSeason>, bonus_pool_amount: u64) -> Result<()> {
        instructions::finalize_season::handler(ctx, bonus_pool_amount)
    }

    pub fn submit_leaderboard(
        ctx: Context<SubmitLeaderboard>,
        rank: u16,
        bonus_reward: u64,
    ) -> Result<()> {
        instructions::submit_leaderboard::handler(ctx, rank, bonus_reward)
    }

    // ─── Claim ───

    pub fn claim_rewards(ctx: Context<ClaimRewards>) -> Result<()> {
        instructions::claim_rewards::handler(ctx)
    }

    // ─── Admin ───

    pub fn pause(ctx: Context<AdminAction>) -> Result<()> {
        instructions::admin::pause(ctx)
    }

    pub fn unpause(ctx: Context<AdminAction>) -> Result<()> {
        instructions::admin::unpause(ctx)
    }

    pub fn update_layer_rates(ctx: Context<AdminAction>, new_rates: [u16; 8]) -> Result<()> {
        instructions::admin::update_layer_rates(ctx, new_rates)
    }

    pub fn update_weights(
        ctx: Context<AdminAction>,
        breadth_weight: u64,
        depth_weight: u64,
    ) -> Result<()> {
        instructions::admin::update_weights(ctx, breadth_weight, depth_weight)
    }

    pub fn sync_epoch(ctx: Context<AdminAction>, epoch: u8) -> Result<()> {
        instructions::admin::sync_epoch(ctx, epoch)
    }
}
