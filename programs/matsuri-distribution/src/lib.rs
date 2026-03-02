use anchor_lang::prelude::*;

pub mod constants;
pub mod errors;
pub mod instructions;
pub mod state;

use instructions::*;

declare_id!("GE9pzsfCySEcgaSR2o4DmsBZY6ow5kpbBeTYubrT7bUT");

/// Matsuri Halving Distribution
/// 半減期分配コントラクト: 550M MTC を2年周期で半減しながらパフォーマンスに基づき分配
///
/// セキュリティモデル（オープンソース前提）:
/// - 全ての分配計算はオンチェーンで検証可能
/// - Vault authority は PDA のみ（人間の秘密鍵ではない）
/// - 数値演算は全て checked_* を使用（オーバーフロー防止）
/// - エポック遷移は数学的に決定論的（タイムスタンプベース）
#[program]
pub mod matsuri_distribution {
    use super::*;

    /// 分配設定の初期化（1回のみ、イミュータブルなパラメータをセット）
    pub fn initialize(
        ctx: Context<Initialize>,
        genesis_timestamp: i64,
        epoch_duration_seconds: i64,
    ) -> Result<()> {
        instructions::initialize::handler(ctx, genesis_timestamp, epoch_duration_seconds)
    }

    /// 新しいエポックの開始（誰でも呼び出し可能 = permissionless crank）
    pub fn advance_epoch(ctx: Context<AdvanceEpoch>) -> Result<()> {
        instructions::advance_epoch::handler(ctx)
    }

    /// マイナー登録
    pub fn register_miner(ctx: Context<RegisterMiner>) -> Result<()> {
        instructions::register_miner::handler(ctx)
    }

    /// パフォーマンススコア更新（Cranker経由）
    pub fn update_score(
        ctx: Context<UpdateScore>,
        score_delta: u64,
    ) -> Result<()> {
        instructions::update_score::handler(ctx, score_delta)
    }

    /// 報酬請求（ユーザーが直接実行）
    pub fn claim_distribution(ctx: Context<ClaimDistribution>) -> Result<()> {
        instructions::claim_distribution::handler(ctx)
    }

    /// 緊急停止 / 再開
    pub fn pause(ctx: Context<AdminAction>) -> Result<()> {
        instructions::admin::pause(ctx)
    }

    pub fn unpause(ctx: Context<AdminAction>) -> Result<()> {
        instructions::admin::unpause(ctx)
    }
}
