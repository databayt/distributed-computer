//! Block production and leader selection

use crate::{ValidatorSet, ValidatorInfo, ConsensusConfig};
use dc_core::Block;

/// Select block producer for a given slot
pub fn select_block_producer(
    validator_set: &ValidatorSet,
    slot: u64,
    randomness: [u8; 32],
) -> Option<&ValidatorInfo> {
    if validator_set.validators.is_empty() {
        return None;
    }

    // Weighted random selection based on voting power
    let total_power: u64 = validator_set.validators.iter().map(|v| v.voting_power).sum();
    if total_power == 0 {
        return None;
    }

    // Deterministic random from slot and randomness
    let mut hash_input = [0u8; 40];
    hash_input[..32].copy_from_slice(&randomness);
    hash_input[32..].copy_from_slice(&slot.to_le_bytes());

    let hash = blake3::hash(&hash_input);
    let random_value = u64::from_le_bytes(hash.as_bytes()[..8].try_into().unwrap());
    let target = random_value % total_power;

    // Select validator based on cumulative power
    let mut cumulative = 0u64;
    for validator in &validator_set.validators {
        cumulative += validator.voting_power;
        if cumulative > target {
            return Some(validator);
        }
    }

    validator_set.validators.last()
}

/// Block producer context
pub struct BlockProducer {
    config: ConsensusConfig,
    current_epoch: u64,
    current_slot: u64,
}

impl BlockProducer {
    pub fn new(config: ConsensusConfig) -> Self {
        Self {
            config,
            current_epoch: 0,
            current_slot: 0,
        }
    }

    /// Check if we should produce a block
    pub fn should_produce(&self, validator_set: &ValidatorSet, our_key: &[u8; 32], slot: u64, randomness: [u8; 32]) -> bool {
        if let Some(producer) = select_block_producer(validator_set, slot, randomness) {
            &producer.public_key == our_key
        } else {
            false
        }
    }

    /// Get current slot based on time
    pub fn current_slot(&self, genesis_time: i64) -> u64 {
        let now = chrono::Utc::now().timestamp();
        let elapsed = (now - genesis_time).max(0) as u64;
        elapsed / self.config.block_time_secs
    }

    /// Get epoch for a slot
    pub fn slot_to_epoch(&self, slot: u64) -> u64 {
        // 100 slots per epoch
        slot / 100
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_validator_set() -> ValidatorSet {
        ValidatorSet {
            epoch: 0,
            validators: vec![
                ValidatorInfo {
                    public_key: [1u8; 32],
                    contribution_weight: 100,
                    resource_weight: 100,
                    stake: 100,
                    voting_power: 300,
                    is_active: true,
                },
                ValidatorInfo {
                    public_key: [2u8; 32],
                    contribution_weight: 200,
                    resource_weight: 200,
                    stake: 200,
                    voting_power: 600,
                    is_active: true,
                },
                ValidatorInfo {
                    public_key: [3u8; 32],
                    contribution_weight: 50,
                    resource_weight: 50,
                    stake: 50,
                    voting_power: 150,
                    is_active: true,
                },
            ],
            total_stake: 350,
            total_contribution_weight: 350,
            total_resource_weight: 350,
        }
    }

    #[test]
    fn test_block_producer_selection() {
        let validator_set = create_test_validator_set();
        let randomness = [0u8; 32];

        // Selection should be deterministic
        let producer1 = select_block_producer(&validator_set, 0, randomness);
        let producer2 = select_block_producer(&validator_set, 0, randomness);

        assert!(producer1.is_some());
        assert_eq!(producer1.unwrap().public_key, producer2.unwrap().public_key);
    }

    #[test]
    fn test_different_slots_may_select_different_producers() {
        let validator_set = create_test_validator_set();
        let randomness = [42u8; 32];

        let mut producers = std::collections::HashSet::new();
        for slot in 0..100 {
            if let Some(producer) = select_block_producer(&validator_set, slot, randomness) {
                producers.insert(producer.public_key);
            }
        }

        // Over 100 slots, we should see multiple producers selected
        assert!(producers.len() > 1);
    }
}
