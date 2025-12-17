//! State management
//!
//! Tracks the current state of:
//! - All contributor balances (points)
//! - Active validators
//! - Governance state

use std::collections::HashMap;
use dc_core::{Identity, DCResult};

/// Current network state
#[derive(Debug, Default)]
pub struct NetworkState {
    /// Contributor balances (points)
    pub balances: HashMap<[u8; 32], u64>,
    /// Contributor identities
    pub identities: HashMap<[u8; 32], Identity>,
    /// Total points in circulation
    pub total_supply: u64,
    /// Current epoch
    pub epoch: u64,
    /// State root hash
    pub state_root: [u8; 32],
}

impl NetworkState {
    pub fn new() -> Self {
        Self::default()
    }

    /// Get balance for a contributor
    pub fn get_balance(&self, public_key: &[u8; 32]) -> u64 {
        *self.balances.get(public_key).unwrap_or(&0)
    }

    /// Add points to a contributor
    pub fn add_points(&mut self, public_key: [u8; 32], amount: u64) {
        let balance = self.balances.entry(public_key).or_insert(0);
        *balance = balance.saturating_add(amount);
        self.total_supply = self.total_supply.saturating_add(amount);
    }

    /// Transfer points between contributors
    pub fn transfer(&mut self, from: &[u8; 32], to: &[u8; 32], amount: u64) -> DCResult<()> {
        let from_balance = self.balances.get_mut(from)
            .ok_or(dc_core::DCError::IdentityNotFound)?;

        if *from_balance < amount {
            return Err(dc_core::DCError::InsufficientReputation {
                required: amount,
                actual: *from_balance,
            });
        }

        *from_balance -= amount;
        let to_balance = self.balances.entry(*to).or_insert(0);
        *to_balance = to_balance.saturating_add(amount);

        Ok(())
    }

    /// Register or update an identity
    pub fn register_identity(&mut self, identity: Identity) {
        let public_key = identity.public_key;
        self.identities.insert(public_key, identity);
        // Ensure balance entry exists
        self.balances.entry(public_key).or_insert(0);
    }

    /// Get identity by public key
    pub fn get_identity(&self, public_key: &[u8; 32]) -> Option<&Identity> {
        self.identities.get(public_key)
    }

    /// Calculate state root (simplified)
    pub fn calculate_state_root(&self) -> [u8; 32] {
        use sha2::{Sha256, Digest};

        let mut hasher = Sha256::new();

        // Include balances
        let mut sorted_balances: Vec<_> = self.balances.iter().collect();
        sorted_balances.sort_by_key(|(k, _)| *k);
        for (key, balance) in sorted_balances {
            hasher.update(key);
            hasher.update(balance.to_le_bytes());
        }

        // Include epoch
        hasher.update(self.epoch.to_le_bytes());

        let result = hasher.finalize();
        let mut root = [0u8; 32];
        root.copy_from_slice(&result);
        root
    }
}
