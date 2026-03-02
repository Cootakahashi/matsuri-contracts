use anchor_lang::prelude::*;
use crate::state::{WorshipConfig, SacredSite};
use crate::errors::WorshipError;
use crate::constants::*;

/// ============================================================================
/// Dynamic Multiplier 更新: リアルタイム混雑分散
/// ============================================================================
/// Admin/Cranker が GCF Admin から呼び出し。
/// Uber のサージプライシングの逆:
/// - 混雑地 → 倍率を下げる (0.1x)
/// - 過疎地 → 倍率を上げる (50x)
pub fn handler(
    ctx: Context<UpdateMultiplier>,
    new_multiplier: u16,
) -> Result<()> {
    require!(
        new_multiplier >= MIN_DYNAMIC_MULTIPLIER
            && new_multiplier <= MAX_DYNAMIC_MULTIPLIER,
        WorshipError::MultiplierOutOfRange
    );

    let site = &mut ctx.accounts.sacred_site;
    let old = site.dynamic_multiplier;
    site.dynamic_multiplier = new_multiplier;

    msg!(
        "Site {} multiplier: {}bp → {}bp ({}x → {}x)",
        site.site_id,
        old,
        new_multiplier,
        old / 100,
        new_multiplier / 100,
    );
    Ok(())
}

#[derive(Accounts)]
pub struct UpdateMultiplier<'info> {
    pub authority: Signer<'info>,

    #[account(
        seeds = [WORSHIP_CONFIG_SEED],
        bump = config.bump,
        has_one = authority @ WorshipError::Unauthorized,
    )]
    pub config: Account<'info, WorshipConfig>,

    #[account(
        mut,
        seeds = [SACRED_SITE_SEED, &sacred_site.site_id.to_le_bytes()],
        bump = sacred_site.bump,
    )]
    pub sacred_site: Account<'info, SacredSite>,
}
