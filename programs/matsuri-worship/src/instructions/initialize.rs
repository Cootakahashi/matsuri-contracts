use anchor_lang::prelude::*;
use anchor_spl::token::{Mint, Token, TokenAccount};
use crate::state::WorshipConfig;
use crate::constants::*;

pub fn handler(ctx: Context<Initialize>) -> Result<()> {
    let config = &mut ctx.accounts.config;
    config.authority = ctx.accounts.authority.key();
    config.reward_mint = ctx.accounts.reward_mint.key();
    config.reward_vault = ctx.accounts.reward_vault.key();
    config.omikuji_probabilities = DEFAULT_OMIKUJI_PROBS;
    config.total_sites = 0;
    config.total_visits = 0;
    config.total_distributed = 0;
    config.is_paused = false;
    config.bump = ctx.bumps.config;

    msg!("Worship Routing Engine initialized");
    Ok(())
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(
        init,
        payer = authority,
        space = 8 + WorshipConfig::INIT_SPACE,
        seeds = [WORSHIP_CONFIG_SEED],
        bump,
    )]
    pub config: Account<'info, WorshipConfig>,

    pub reward_mint: Account<'info, Mint>,

    #[account(
        init,
        payer = authority,
        token::mint = reward_mint,
        token::authority = config,
        seeds = [WORSHIP_VAULT_SEED],
        bump,
    )]
    pub reward_vault: Account<'info, TokenAccount>,

    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}
