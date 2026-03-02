use anchor_lang::prelude::*;
use crate::state::EnConfig;
use crate::errors::EnMiningError;
use crate::constants::*;

/// 緊急停止
pub fn pause(ctx: Context<AdminAction>) -> Result<()> {
    ctx.accounts.config.is_paused = true;
    msg!("En-Mining PAUSED");
    Ok(())
}

/// 再開
pub fn unpause(ctx: Context<AdminAction>) -> Result<()> {
    ctx.accounts.config.is_paused = false;
    msg!("En-Mining UNPAUSED");
    Ok(())
}

/// Layer rates 更新
pub fn update_layer_rates(ctx: Context<AdminAction>, new_rates: [u16; 8]) -> Result<()> {
    ctx.accounts.config.layer_rates = new_rates;
    msg!("Layer rates updated");
    Ok(())
}

/// Score weights 更新
pub fn update_weights(
    ctx: Context<AdminAction>,
    breadth_weight: u64,
    depth_weight: u64,
) -> Result<()> {
    ctx.accounts.config.breadth_weight = breadth_weight;
    ctx.accounts.config.depth_weight = depth_weight;
    msg!("Weights updated: breadth={}bp, depth={}bp", breadth_weight, depth_weight);
    Ok(())
}

/// エポック同期（distribution program のエポックと合わせる）
pub fn sync_epoch(ctx: Context<AdminAction>, epoch: u8) -> Result<()> {
    ctx.accounts.config.current_epoch = epoch;
    msg!("Epoch synced to: {}", epoch);
    Ok(())
}

#[derive(Accounts)]
pub struct AdminAction<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(
        mut,
        seeds = [EN_CONFIG_SEED],
        bump = config.bump,
        has_one = authority @ EnMiningError::Unauthorized,
    )]
    pub config: Account<'info, EnConfig>,
}
