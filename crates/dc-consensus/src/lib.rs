//! DC Consensus - Proof of Contribution
//!
//! A hybrid consensus mechanism that combines:
//! 1. Proof of Contribution (PoC) - Weight based on verified contributions
//! 2. Proof of Resource (PoR) - Weight based on compute/storage provided
//!
//! Block production rights are earned through:
//! - Historical contribution scores
//! - Current resource availability
//! - Stake (for anti-spam, not plutocratic control)

pub mod validator;
pub mod block_producer;
pub mod poc;
pub mod por;

use dc_core::{Block, Contribution, Identity};
use borsh::{BorshDeserialize, BorshSerialize};
use serde::{Deserialize, Serialize};

/// Consensus configuration
#[derive(Debug, Clone)]
pub struct ConsensusConfig {
    /// Target block time in seconds
    pub block_time_secs: u64,
    /// Minimum validators for consensus
    pub min_validators: usize,
    /// Weight of contribution score in validator selection
    pub contribution_weight: f64,
    /// Weight of resource contribution in validator selection
    pub resource_weight: f64,
    /// Weight of stake in validator selection
    pub stake_weight: f64,
    /// Required confirmations for finality
    pub finality_confirmations: u64,
}

impl Default for ConsensusConfig {
    fn default() -> Self {
        Self {
            block_time_secs: 6,
            min_validators: 4,
            contribution_weight: 0.5, // 50% contribution history
            resource_weight: 0.3,     // 30% resource provision
            stake_weight: 0.2,        // 20% stake (anti-spam)
            finality_confirmations: 3,
        }
    }
}

/// Validator set for a given epoch
#[derive(Debug, Clone, Serialize, Deserialize, BorshSerialize, BorshDeserialize)]
pub struct ValidatorSet {
    /// Epoch number
    pub epoch: u64,
    /// Active validators
    pub validators: Vec<ValidatorInfo>,
    /// Total staked amount
    pub total_stake: u64,
    /// Total contribution weight
    pub total_contribution_weight: u64,
    /// Total resource weight
    pub total_resource_weight: u64,
}

/// Information about a validator
#[derive(Debug, Clone, Serialize, Deserialize, BorshSerialize, BorshDeserialize)]
pub struct ValidatorInfo {
    /// Validator public key
    pub public_key: [u8; 32],
    /// Contribution-based weight
    pub contribution_weight: u64,
    /// Resource-based weight
    pub resource_weight: u64,
    /// Staked amount
    pub stake: u64,
    /// Combined voting power
    pub voting_power: u64,
    /// Whether currently active
    pub is_active: bool,
}

impl ValidatorInfo {
    /// Calculate combined voting power
    pub fn calculate_voting_power(&self, config: &ConsensusConfig) -> u64 {
        let contribution = self.contribution_weight as f64 * config.contribution_weight;
        let resource = self.resource_weight as f64 * config.resource_weight;
        let stake = self.stake as f64 * config.stake_weight;
        (contribution + resource + stake) as u64
    }
}

/// Result of consensus validation
#[derive(Debug, Clone)]
pub enum ConsensusResult {
    /// Block accepted
    Accepted {
        block_hash: [u8; 32],
        finalized: bool,
    },
    /// Block rejected
    Rejected {
        reason: String,
    },
    /// Need more information
    Pending {
        missing: Vec<[u8; 32]>,
    },
}
