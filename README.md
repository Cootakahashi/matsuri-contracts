<div align="center">

# ⛩️ Matsuri Protocol

### On-Chain Cultural Infrastructure for the Real World

[![License: Apache-2.0](https://img.shields.io/badge/License-Apache%202.0-blue.svg)](https://opensource.org/licenses/Apache-2.0)
[![Solana](https://img.shields.io/badge/Solana-Mainnet-9945FF?logo=solana)](https://solana.com)
[![Anchor](https://img.shields.io/badge/Anchor-0.30+-teal)](https://www.anchor-lang.com)
[![Rust](https://img.shields.io/badge/Rust-1.75+-orange?logo=rust)](https://www.rust-lang.org)

**Trustless reward logic, referral trees, halving schedules, and worship routing — all on-chain.**

[Documentation](https://matsuri-protocol.github.io/contracts) · [Architecture](#architecture) · [Getting Started](#getting-started) · [Security](#security)

</div>

---

## What is Matsuri Protocol?

Matsuri Protocol is a set of Solana smart contracts that power a **real-world cultural engagement economy**. It transforms physical visits to sacred sites, community participation, and cultural tourism into quantifiable, rewarded actions — all verified and settled on-chain.

### The Three Pillars

| Program | Purpose | Key Innovation |
|---------|---------|---------------|
| **📣 matsuri-referral** | En-Mining (縁マイニング) | Hybrid scoring: breadth × depth × staking multiplier |
| **⛩️ matsuri-worship** | Worship Routing Engine | Anti-overtourism: dynamic multipliers route visitors to hidden gems |
| **📊 matsuri-distribution** | Halving Distribution | Bitcoin-inspired halving with epoch-based reward pools |

### Why Open Source?

Security through transparency, not obscurity. Every reward calculation, every referral tree mutation, every halving schedule is auditable by anyone. Our math modules are pure functions with zero side effects — designed to be formally verifiable.

---

## Architecture

```
┌─────────────────────────────────────────────────────┐
│                  Solana Mainnet                       │
│                                                       │
│  ┌──────────────────┐  ┌──────────────────┐          │
│  │ matsuri-referral  │  │ matsuri-worship   │          │
│  │                   │  │                   │          │
│  │ • register_profile│  │ • register_site   │          │
│  │ • record_action   │  │ • check_in        │          │
│  │ • register_referral│ │ • update_multiplier│         │
│  │ • stake_toku      │  │ • claim_rewards   │          │
│  │ • claim_rewards   │  │ • deposit_beacon  │          │
│  └────────┬─────────┘  └────────┬─────────┘          │
│           │                      │                     │
│           └──────────┬───────────┘                     │
│                      ▼                                 │
│           ┌──────────────────┐                         │
│           │matsuri-distribution│                       │
│           │                   │                        │
│           │ • advance_epoch   │                        │
│           │ • register_miner  │                        │
│           │ • update_score    │                        │
│           │ • claim_distribution│                      │
│           └──────────────────┘                         │
│                      │                                 │
│                      ▼                                 │
│              ┌──────────────┐                          │
│              │  MTC (SPL)   │                          │
│              │  Token Mint  │                          │
│              └──────────────┘                          │
└─────────────────────────────────────────────────────┘
```

---

## Getting Started

### Prerequisites

- [Rust](https://rustup.rs/) 1.75+
- [Solana CLI](https://docs.solanalabs.com/cli/install) 1.18+
- [Anchor](https://www.anchor-lang.com/docs/installation) 0.30+
- [Node.js](https://nodejs.org/) 18+ (for tests)

### Build

```bash
git clone https://github.com/matsuri-protocol/contracts.git
cd contracts
anchor build
```

### Test

```bash
# Unit tests (Rust)
cargo test

# E2E tests (TypeScript)
anchor test
```

### Deploy (Devnet)

```bash
solana config set --url devnet
anchor deploy
```

---

## Program Details

### 📣 En-Mining (`matsuri-referral`)

A hybrid growth engine that rewards both *breadth* (referral network) and *depth* (economic impact).

**Scoring Formula:**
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

**Reward Formula:**
```
Reward = (daily_pool / visit_order) × dynamic_multiplier × tier_multiplier

tier_multiplier = { Major: 1×, Regional: 2×, Rural: 5×, Hidden: 10× }
```

**Instructions:** `initialize`, `register_site`, `check_in`, `update_multiplier`, `claim_mining_rewards`, `deposit_beacon`

### 📊 Halving Distribution (`matsuri-distribution`)

Bitcoin-inspired halving schedule for sustainable token economics.

**Instructions:** `initialize`, `register_miner`, `update_score`, `advance_epoch`, `claim_distribution`

---

## Security

| Principle | Implementation |
|-----------|---------------|
| **PDA-Only Vaults** | Token vaults controlled by Program Derived Addresses — no human key can drain them |
| **Checked Arithmetic** | Every computation uses `checked_*` operations — overflow is impossible |
| **Authority Separation** | Admin (multisig) ≠ Cranker (limited ops) ≠ User (self-custody) |
| **Emergency Pause** | Admin can pause all programs instantly; cannot steal funds |
| **Immutable Tokenomics** | Halving factor, total pool, epoch duration set once — immutable |
| **Pure Math Modules** | Reward/scoring logic in isolated, testable `math.rs` — zero side effects |

### Audit Status

> 🔍 Internal review complete. Third-party audit planned for Q2 2026.

---

## Repository Structure

```
contracts/
├── programs/
│   ├── matsuri-referral/
│   │   └── src/
│   │       ├── lib.rs              # Program entrypoint
│   │       ├── math.rs             # Pure scoring functions
│   │       ├── constants.rs        # On-chain constants
│   │       ├── errors.rs           # Custom error codes
│   │       ├── state/              # Account definitions
│   │       └── instructions/       # Instruction handlers
│   ├── matsuri-worship/
│   │   └── src/                    # (same structure)
│   └── matsuri-distribution/
│       └── src/                    # (same structure)
├── tests/                          # E2E integration tests
├── docs/                           # Protocol documentation
├── Anchor.toml                     # Anchor configuration
├── Cargo.toml                      # Rust workspace
└── README.md                       # This file
```

---

## Contributing

We welcome contributions! Please see our [Contributing Guide](CONTRIBUTING.md) for details.

1. Fork the repository
2. Create a feature branch (`git checkout -b feat/amazing-feature`)
3. Commit your changes (`git commit -m 'Add amazing feature'`)
4. Push to the branch (`git push origin feat/amazing-feature`)
5. Open a Pull Request

---

## License

Licensed under [Apache License 2.0](LICENSE).

---

<div align="center">

**Built by [Matsuri Group](https://matsuri.group) · Powered by [Solana](https://solana.com)**

⛩️ Where tradition meets technology.

</div>
