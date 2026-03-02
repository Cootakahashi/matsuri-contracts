use anchor_lang::prelude::*;
use crate::state::{WorshipConfig, SacredSite};
use crate::errors::WorshipError;
use crate::constants::*;

/// 聖地の登録（Admin）
/// GCF Admin から呼び出し。GPS座標、地方ティア、基本プール、初期倍率を設定。
pub fn handler(
    ctx: Context<RegisterSite>,
    site_id: u32,
    latitude: i32,
    longitude: i32,
    regional_tier: u8,
    daily_pool: u64,
    dynamic_multiplier: u16,
) -> Result<()> {
    let config = &mut ctx.accounts.config;
    let site = &mut ctx.accounts.sacred_site;

    require!(regional_tier <= 3, WorshipError::MultiplierOutOfRange);
    require!(
        dynamic_multiplier >= MIN_DYNAMIC_MULTIPLIER
            && dynamic_multiplier <= MAX_DYNAMIC_MULTIPLIER,
        WorshipError::MultiplierOutOfRange
    );

    site.site_id = site_id;
    site.latitude = latitude;
    site.longitude = longitude;
    site.regional_tier = regional_tier;
    site.daily_pool = daily_pool;
    site.dynamic_multiplier = dynamic_multiplier;
    site.has_active_beacon = false;
    site.is_active = true;
    site.total_visits = 0;
    site.bump = ctx.bumps.sacred_site;

    config.total_sites = config.total_sites
        .checked_add(1)
        .ok_or(WorshipError::MathOverflow)?;

    msg!(
        "Sacred site registered: id={}, tier={}, pool={}, mult={}bp",
        site_id, regional_tier, daily_pool, dynamic_multiplier,
    );
    Ok(())
}

#[derive(Accounts)]
#[instruction(site_id: u32)]
pub struct RegisterSite<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(
        mut,
        seeds = [WORSHIP_CONFIG_SEED],
        bump = config.bump,
        has_one = authority @ WorshipError::Unauthorized,
    )]
    pub config: Account<'info, WorshipConfig>,

    #[account(
        init,
        payer = authority,
        space = 8 + SacredSite::INIT_SPACE,
        seeds = [SACRED_SITE_SEED, &site_id.to_le_bytes()],
        bump,
    )]
    pub sacred_site: Account<'info, SacredSite>,

    pub system_program: Program<'info, System>,
}
