<div align="center">

# ⛩️ Matsuri Protocol — Design-Reference Contracts (Public Mirror)

### On-Chain Cultural Infrastructure for the Real World

[![License: Apache-2.0](https://img.shields.io/badge/License-Apache%202.0-blue.svg)](https://opensource.org/licenses/Apache-2.0)
[![Status](https://img.shields.io/badge/status-design--reference-yellow)](#status--scope)
[![Anchor](https://img.shields.io/badge/Anchor-0.32.1-teal)](https://www.anchor-lang.com)
[![Rust](https://img.shields.io/badge/Rust-1.93.0-orange?logo=rust)](https://www.rust-lang.org)

**Open, auditable reward logic, referral trees, halving schedules, and worship routing.**

</div>

---

## Status & scope

> ⚠️ **Read this first.** This public repository is a **design-reference mirror** of three
> earlier Matsuri Protocol contracts. **These contracts are NOT deployed to mainnet and are
> NOT the current audit target.** They are preserved here, open-source, as the canonical
> design reference for the protocol's **Phase 2** architecture.

Matsuri Protocol's smart-contract security work is a **staged audit** with Hashlock:

| Phase | Contracts | Where | Status |
|---|---|---|---|
| **Phase 1** (Aug 2026) | `matsuri-buyback` | private audit repo (shared with auditors on engagement) | **audit target** |
| **Phase 1.5** (Q1 2027) | `matsuri-vesting` + `matsuri-distribution` | private audit repo | planned |
| **Phase 2** (TBD) | Distribution Router + Buyback Splitter | to be designed, inheriting the patterns in this mirror | design |

The three contracts in **this** repo (`matsuri-referral`, `matsuri-worship`,
`matsuri-distribution`) are the Phase 2 design reference. `matsuri-distribution` will be
**un-archived, polished, and audited in Phase 1.5**; `matsuri-referral` and `matsuri-worship`
are Phase 2 reference only. The Phase 1 / Phase 1.5 audit code (`matsuri-buyback`,
`matsuri-vesting`) lives in the private engagement repository and is not mirrored here.

---

## What is Matsuri Protocol?

Matsuri Protocol is a set of Solana smart contracts that power a **real-world cultural
engagement economy** — transforming physical visits to sacred sites, community participation,
and cultural tourism into quantifiable, rewarded actions verified and settled on-chain.

### The three contracts in this mirror

| Program | Purpose | Key idea |
|---------|---------|----------|
| **📣 matsuri-referral** | En-Mining (縁マイニング) | Hybrid scoring: breadth × depth × staking multiplier |
| **⛩️ matsuri-worship** | Worship Routing Engine | Anti-overtourism: dynamic multipliers route visitors to hidden gems |
| **📊 matsuri-distribution** | Halving Distribution | Bitcoin-inspired halving with epoch-based reward pools |

### Why open source?

Security through transparency, not obscurity. Every reward calculation, every referral-tree
mutation, every halving schedule is auditable by anyone. The math modules are pure functions
with zero side effects — designed to be reviewable and testable in isolation.

---

## Architecture (design reference — not deployed)

```
┌─────────────────────────────────────────────────────┐
│        Phase 2 design reference (NOT deployed)        │
│                                                       │
│  ┌──────────────────┐  ┌──────────────────┐          │
│  │ matsuri-referral  │  │ matsuri-worship   │          │
│  │ • register_profile│  │ • register_site   │          │
│  │ • record_action   │  │ • check_in        │          │
│  │ • register_referral│ │ • update_multiplier│         │
│  │ • stake_toku      │  │ • claim_rewards   │          │
│  └────────┬─────────┘  └────────┬─────────┘          │
│           └──────────┬───────────┘                     │
│                      ▼                                 │
│           ┌──────────────────┐                         │
│           │matsuri-distribution│  (→ Phase 1.5 target) │
│           │ • advance_epoch   │                        │
│           │ • register_miner  │                        │
│           │ • claim_distribution│                      │
│           └──────────────────┘                         │
└─────────────────────────────────────────────────────┘
```

The live MTC SPL token (mint `DRENpzmRWM4TwECrCPCfS1k5VBPmanhQg9bcCWP8EZXF`, 900M fixed
supply, mint + freeze authority **revoked**) is a standard SPL Token — no custom on-chain code.

---

## Getting started

### Prerequisites

- [Rust](https://rustup.rs/) **1.93.0** (pinned via `rust-toolchain.toml`)
- [Solana CLI](https://docs.solanalabs.com/cli/install) 1.18+
- [Anchor](https://www.anchor-lang.com/docs/installation) **0.32.1**
- [Node.js](https://nodejs.org/) 18+ (for tests)

### Build & test

```bash
git clone https://github.com/Cootakahashi/matsuri-contracts.git
cd matsuri-contracts
cargo build --release --workspace
cargo test --workspace
anchor build        # requires Solana CLI
```

These are design-reference contracts; **do not deploy to mainnet.**

---

## Program details

### 📣 En-Mining (`matsuri-referral`)

A hybrid growth engine that rewards both *breadth* (referral network) and *depth* (economic impact).

**Scoring formula:**
```
S_final = S_raw × M_toku × B_title

where:
  S_raw   = 0.30 × referrals + 0.70 × (volume / 10^9)
  M_toku  = f(staked_mtc) ∈ [1.0×, 10.0×]
  B_title = 1.0 + min(seasons_ranked × 0.05, 0.50)
```

**Instructions:** `initialize`, `register_profile`, `register_referral`, `record_action`, `set_verified`, `stake_toku`, `unstake_toku`, `recalculate_score`, `submit_leaderboard`, `start_season`, `finalize_season`, `claim_rewards`

### ⛩️ Worship Routing Engine (`matsuri-worship`)

Solves overtourism by dynamically adjusting mining rewards. Popular sites yield less; hidden gems yield more — naturally distributing visitors.

**Reward formula:**
```
Reward = (daily_pool / visit_order) × dynamic_multiplier × tier_multiplier

tier_multiplier = { Major: 1×, Regional: 2×, Rural: 5×, Hidden: 10× }
```

**Instructions:** `initialize`, `register_site`, `check_in`, `update_multiplier`, `claim_mining_rewards`, `deposit_beacon`

### 📊 Halving Distribution (`matsuri-distribution`)

Bitcoin-inspired halving schedule for sustainable token economics. **Phase 1.5 audit target** —
will be un-archived and polished before its audit.

**Instructions:** `initialize`, `register_miner`, `update_score`, `advance_epoch`, `claim_distribution`

---

## Security

| Principle | Implementation |
|-----------|---------------|
| **PDA-only vaults** | Token vaults controlled by Program Derived Addresses — no human key can drain them |
| **Checked arithmetic** | Every computation uses `checked_*` operations — overflow returns an error |
| **Authority separation** | Admin (multisig) ≠ Cranker (limited ops) ≠ User (self-custody) |
| **Emergency pause** | Admin can pause instantly; cannot steal funds |
| **Immutable tokenomics** | Halving factor, total pool, epoch duration set once — immutable |
| **Pure math modules** | Reward/scoring logic in isolated, testable `math.rs` — zero side effects |

### Audit status

> 🔍 **Staged Hashlock audit.** Phase 1 (`matsuri-buyback`): Aug 2026.
> Phase 1.5 (`matsuri-vesting` + `matsuri-distribution`): Q1 2027.
> The contracts in this mirror are Phase 2 design reference (and, for `matsuri-distribution`,
> a Phase 1.5 target). They have not yet been independently audited.

---

## Repository structure

```
matsuri-contracts/                  (this public mirror)
├── programs/
│   ├── matsuri-referral/           # Phase 2 design reference
│   ├── matsuri-worship/            # Phase 2 design reference
│   └── matsuri-distribution/       # Phase 1.5 audit target (to be polished)
├── tests/
├── docs/                           # protocol documentation
├── Anchor.toml
├── Cargo.toml
└── README.md                       # this file
```

---

## License

Licensed under [Apache License 2.0](LICENSE).

---

<div align="center">

**Built by Jon&Coo Inc. · Powered by [Solana](https://solana.com)**

⛩️ Where tradition meets technology.

</div>
