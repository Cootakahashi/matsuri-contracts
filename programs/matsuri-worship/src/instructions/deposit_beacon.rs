use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer};
use crate::state::{WorshipConfig, SacredSite, SponsoredBeacon};
use crate::errors::WorshipError;
use crate::constants::*;

/// ============================================================================
/// B2B/B2G Sponsored Beacon: 実需創出の核心
/// ============================================================================
/// 自治体・企業が MTC をデポジット → 特定サイトに期間限定の高報酬ビーコンを設置
///
/// ビジネスモデル:
/// 1. 地方自治体:「うちの過疎地域に観光客を呼びたい！」→ MTC を買ってビーコン設置
/// 2. 電鉄会社:「この駅周辺の神社の訪問者数を増やしたい」→ ビーコン設置
/// 3. 商店街:「インバウンド客を商店街周辺に誘導したい」→ ビーコン設置
///
/// → MTC の実需（買い圧）が発生 → トークン価値の根本的な下支え
pub fn handler(
    ctx: Context<DepositBeacon>,
    deposit_amount: u64,
    bonus_per_visit: u64,
    duration_seconds: i64,
) -> Result<()> {
    require!(deposit_amount > 0, WorshipError::InsufficientDeposit);
    require!(duration_seconds > 0, WorshipError::InvalidBeaconDuration);
    require!(
        bonus_per_visit > 0 && bonus_per_visit <= deposit_amount,
        WorshipError::InsufficientBeaconFunding
    );

    let clock = Clock::get()?;

    // スポンサーの MTC を Vault に転送
    let transfer_ctx = CpiContext::new(
        ctx.accounts.token_program.to_account_info(),
        Transfer {
            from: ctx.accounts.sponsor_token_account.to_account_info(),
            to: ctx.accounts.reward_vault.to_account_info(),
            authority: ctx.accounts.sponsor.to_account_info(),
        },
    );
    token::transfer(transfer_ctx, deposit_amount)?;

    // Beacon PDA 初期化
    let beacon = &mut ctx.accounts.beacon;
    beacon.sponsor = ctx.accounts.sponsor.key();
    beacon.site_id = ctx.accounts.sacred_site.site_id;
    beacon.total_deposit = deposit_amount;
    beacon.remaining_balance = deposit_amount;
    beacon.bonus_per_visit = bonus_per_visit;
    beacon.start_timestamp = clock.unix_timestamp;
    beacon.end_timestamp = clock.unix_timestamp
        .checked_add(duration_seconds)
        .ok_or(WorshipError::MathOverflow)?;
    beacon.is_active = true;
    beacon.visits_generated = 0;
    beacon.bump = ctx.bumps.beacon;

    // サイトにビーコンフラグ設定
    let site = &mut ctx.accounts.sacred_site;
    site.has_active_beacon = true;

    msg!(
        "Beacon activated: site={}, sponsor={}, deposit={} MTC, bonus/visit={}, duration={}s",
        site.site_id,
        ctx.accounts.sponsor.key(),
        deposit_amount,
        bonus_per_visit,
        duration_seconds,
    );
    Ok(())
}

#[derive(Accounts)]
pub struct DepositBeacon<'info> {
    #[account(mut)]
    pub sponsor: Signer<'info>,

    #[account(
        seeds = [WORSHIP_CONFIG_SEED],
        bump = config.bump,
    )]
    pub config: Account<'info, WorshipConfig>,

    #[account(
        mut,
        seeds = [SACRED_SITE_SEED, &sacred_site.site_id.to_le_bytes()],
        bump = sacred_site.bump,
    )]
    pub sacred_site: Account<'info, SacredSite>,

    #[account(
        init,
        payer = sponsor,
        space = 8 + SponsoredBeacon::INIT_SPACE,
        seeds = [
            SPONSORED_BEACON_SEED,
            &sacred_site.site_id.to_le_bytes(),
            sponsor.key().as_ref(),
        ],
        bump,
    )]
    pub beacon: Account<'info, SponsoredBeacon>,

    #[account(
        mut,
        token::authority = sponsor,
    )]
    pub sponsor_token_account: Account<'info, TokenAccount>,

    #[account(
        mut,
        seeds = [WORSHIP_VAULT_SEED],
        bump,
    )]
    pub reward_vault: Account<'info, TokenAccount>,

    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}
