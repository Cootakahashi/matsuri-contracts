use anchor_lang::prelude::*;
use crate::state::*;
use crate::errors::WorshipError;
use crate::constants::*;
use crate::math;

/// ============================================================================
/// check_in — Worship Routing Engine Core
/// ============================================================================
///
/// Called by the Django Oracle after GPS verification + dwell-time confirmation.
/// Computes the full 6-layer reward formula via the [`math`] module.
pub fn handler(
    ctx: Context<CheckIn>,
    _proof_hash: [u8; 32],
    epoch_day: u32,
) -> Result<()> {
    let config = &mut ctx.accounts.config;
    require!(!config.is_paused, WorshipError::SystemPaused);

    let site = &mut ctx.accounts.sacred_site;
    require!(site.is_active, WorshipError::SiteInactive);

    let daily_state = &mut ctx.accounts.daily_site_state;
    let visit_record = &mut ctx.accounts.visit_record;
    let pilgrim = &mut ctx.accounts.pilgrim;
    let clock = Clock::get()?;

    // ─── Pioneer Bonus: determine visit order ───
    let visit_order = daily_state.visit_count
        .checked_add(1)
        .ok_or(WorshipError::MathOverflow)?;
    daily_state.visit_count = visit_order;
    daily_state.site_id = site.site_id;
    daily_state.epoch_day = epoch_day;

    // ─── Streak update ───
    if pilgrim.last_visit_day > 0 && epoch_day == pilgrim.last_visit_day + 1 {
        pilgrim.streak_days = pilgrim.streak_days.saturating_add(1);
    } else if epoch_day != pilgrim.last_visit_day {
        pilgrim.streak_days = 1;
    }
    pilgrim.last_visit_day = epoch_day;

    // ─── Omikuji ───
    let visitor_key = ctx.accounts.visitor.key.to_bytes();
    let random_value = math::pseudo_random(&visitor_key, clock.slot);
    let omikuji_result = math::resolve_omikuji(random_value, &config.omikuji_probabilities);

    // ─── Compose reward via math module ───
    let final_reward = math::compose_reward(
        site.daily_pool,
        visit_order,
        site.dynamic_multiplier,
        site.regional_tier,
        pilgrim.streak_days,
        omikuji_result,
    )?;

    // ─── Update all state ───
    visit_record.visitor = ctx.accounts.visitor.key();
    visit_record.site_id = site.site_id;
    visit_record.epoch_day = epoch_day;
    visit_record.visit_order = visit_order;
    visit_record.reward_earned = final_reward;
    visit_record.omikuji_result = omikuji_result;
    visit_record.timestamp = clock.unix_timestamp;
    visit_record.bump = ctx.bumps.visit_record;

    pilgrim.total_visits = pilgrim.total_visits
        .checked_add(1)
        .ok_or(WorshipError::MathOverflow)?;
    pilgrim.pending_rewards = pilgrim.pending_rewards
        .checked_add(final_reward)
        .ok_or(WorshipError::MathOverflow)?;
    if omikuji_result == 0 {
        pilgrim.daikichi_count = pilgrim.daikichi_count.saturating_add(1);
    }

    site.total_visits = site.total_visits
        .checked_add(1)
        .ok_or(WorshipError::MathOverflow)?;

    daily_state.distributed_today = daily_state.distributed_today
        .checked_add(final_reward)
        .ok_or(WorshipError::MathOverflow)?;

    config.total_visits = config.total_visits
        .checked_add(1)
        .ok_or(WorshipError::MathOverflow)?;

    msg!(
        "Pilgrim #{} at site {}. Order: #{}, Omikuji: {}, Reward: {}",
        pilgrim.total_visits,
        site.site_id,
        visit_order,
        ["大吉","吉","小吉","末吉","凶"][omikuji_result as usize],
        final_reward,
    );
    Ok(())
}

#[derive(Accounts)]
#[instruction(_proof_hash: [u8; 32], epoch_day: u32)]
pub struct CheckIn<'info> {
    #[account(mut)]
    pub cranker: Signer<'info>,

    #[account(
        mut,
        seeds = [WORSHIP_CONFIG_SEED],
        bump = config.bump,
        has_one = authority @ WorshipError::Unauthorized,
    )]
    pub config: Account<'info, WorshipConfig>,

    /// CHECK: authority validation via has_one
    pub authority: AccountInfo<'info>,

    /// CHECK: visitor wallet — validated off-chain by the Oracle
    pub visitor: AccountInfo<'info>,

    #[account(
        mut,
        seeds = [SACRED_SITE_SEED, &sacred_site.site_id.to_le_bytes()],
        bump = sacred_site.bump,
    )]
    pub sacred_site: Account<'info, SacredSite>,

    #[account(
        init_if_needed,
        payer = cranker,
        space = 8 + DailySiteState::INIT_SPACE,
        seeds = [
            DAILY_SITE_STATE_SEED,
            &sacred_site.site_id.to_le_bytes(),
            &epoch_day.to_le_bytes(),
        ],
        bump,
    )]
    pub daily_site_state: Account<'info, DailySiteState>,

    #[account(
        init,
        payer = cranker,
        space = 8 + VisitRecord::INIT_SPACE,
        seeds = [
            VISIT_RECORD_SEED,
            visitor.key.as_ref(),
            &sacred_site.site_id.to_le_bytes(),
            &epoch_day.to_le_bytes(),
        ],
        bump,
    )]
    pub visit_record: Account<'info, VisitRecord>,

    #[account(
        init_if_needed,
        payer = cranker,
        space = 8 + PilgrimProfile::INIT_SPACE,
        seeds = [PILGRIM_SEED, visitor.key.as_ref()],
        bump,
    )]
    pub pilgrim: Account<'info, PilgrimProfile>,

    pub system_program: Program<'info, System>,
}
