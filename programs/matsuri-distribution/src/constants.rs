/// PDA Seeds
pub const DISTRIBUTION_CONFIG_SEED: &[u8] = b"distribution_config";
pub const DISTRIBUTION_VAULT_SEED: &[u8] = b"distribution_vault";
pub const EPOCH_SEED: &[u8] = b"epoch";
pub const MINER_SEED: &[u8] = b"miner";

/// 550,000,000 MTC (9 decimals) = 550_000_000 × 10^9
pub const TOTAL_MINING_POOL: u64 = 550_000_000_000_000_000;

/// 2年（秒）
pub const DEFAULT_EPOCH_DURATION: i64 = 63_072_000;

/// 50% 半減 (basis points)
pub const HALVING_FACTOR_BP: u16 = 5000;

/// 最大エポック数（事実上無制限だが安全弁として）
pub const MAX_EPOCHS: u8 = 20;
