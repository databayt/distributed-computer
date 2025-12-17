//! Identity and Reputation
//!
//! Portable, self-sovereign identity backed by ed25519 cryptography.
//! Reputation is accumulated through verified contributions and cannot
//! be transferred or sold.

use borsh::{BorshDeserialize, BorshSerialize};
use serde::{Deserialize, Serialize};
use ed25519_dalek::{SigningKey, VerifyingKey, Signature, Signer, Verifier};
use chrono::{DateTime, Utc};

/// A contributor's identity on the network
#[derive(Debug, Clone, Serialize, Deserialize, BorshSerialize, BorshDeserialize)]
pub struct Identity {
    /// Public key (ed25519)
    pub public_key: [u8; 32],
    /// Display name (optional)
    pub display_name: Option<String>,
    /// GitHub username (for oracle linking)
    pub github_username: Option<String>,
    /// When the identity was created
    pub created_at: i64,
    /// Account age in months (for anti-gaming)
    pub account_age_months: u32,
    /// Total verified contributions
    pub total_contributions: u32,
    /// Accumulated reputation score
    pub reputation_score: u64,
    /// Governance voting power
    pub voting_power: u64,
    /// Whether this is a founding team member (voting decay applies)
    pub is_founder: bool,
}

impl Identity {
    /// Create a new identity from a public key
    pub fn new(public_key: [u8; 32]) -> Self {
        Self {
            public_key,
            display_name: None,
            github_username: None,
            created_at: Utc::now().timestamp(),
            account_age_months: 0,
            total_contributions: 0,
            reputation_score: 0,
            voting_power: 0,
            is_founder: false,
        }
    }

    /// Link a GitHub account to this identity
    pub fn link_github(&mut self, username: String) {
        self.github_username = Some(username);
    }

    /// Calculate effective voting power (with decay for founders)
    pub fn effective_voting_power(&self, years_since_founding: u32) -> u64 {
        if self.is_founder {
            // 10% decay per year for founders
            let decay_factor = 0.9f64.powi(years_since_founding as i32);
            (self.voting_power as f64 * decay_factor) as u64
        } else {
            self.voting_power
        }
    }

    /// Calculate maximum allowed voting weight (capped at 10% of total)
    pub fn capped_voting_weight(&self, total_network_voting_power: u64) -> u64 {
        let max_allowed = total_network_voting_power / 10; // 10% cap
        self.voting_power.min(max_allowed)
    }

    /// Add reputation from a verified contribution
    pub fn add_reputation(&mut self, points: u64) {
        self.reputation_score = self.reputation_score.saturating_add(points);
        self.total_contributions += 1;
        // Voting power grows with reputation but slower (sqrt growth)
        self.voting_power = (self.reputation_score as f64).sqrt() as u64;
    }
}

/// Keypair for signing contributions and votes
pub struct ContributorKeypair {
    signing_key: SigningKey,
}

impl ContributorKeypair {
    /// Generate a new random keypair
    pub fn generate() -> Self {
        let mut csprng = rand::thread_rng();
        let signing_key = SigningKey::generate(&mut csprng);
        Self { signing_key }
    }

    /// Create from existing secret key bytes
    pub fn from_bytes(bytes: &[u8; 32]) -> Self {
        let signing_key = SigningKey::from_bytes(bytes);
        Self { signing_key }
    }

    /// Get the public key
    pub fn public_key(&self) -> [u8; 32] {
        self.signing_key.verifying_key().to_bytes()
    }

    /// Get the verifying key for signature verification
    pub fn verifying_key(&self) -> VerifyingKey {
        self.signing_key.verifying_key()
    }

    /// Sign a message
    pub fn sign(&self, message: &[u8]) -> [u8; 64] {
        let signature = self.signing_key.sign(message);
        signature.to_bytes()
    }

    /// Verify a signature
    pub fn verify(public_key: &[u8; 32], message: &[u8], signature: &[u8; 64]) -> bool {
        let Ok(verifying_key) = VerifyingKey::from_bytes(public_key) else {
            return false;
        };
        let Ok(sig) = Signature::from_bytes(signature) else {
            return false;
        };
        verifying_key.verify(message, &sig).is_ok()
    }
}

/// Reputation tier based on accumulated points
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReputationTier {
    /// New contributor (0-99)
    Newcomer,
    /// Regular contributor (100-999)
    Contributor,
    /// Trusted contributor (1,000-9,999)
    Trusted,
    /// Core contributor (10,000-99,999)
    Core,
    /// Distinguished contributor (100,000+)
    Distinguished,
}

impl ReputationTier {
    pub fn from_score(score: u64) -> Self {
        match score {
            0..=99 => Self::Newcomer,
            100..=999 => Self::Contributor,
            1_000..=9_999 => Self::Trusted,
            10_000..=99_999 => Self::Core,
            _ => Self::Distinguished,
        }
    }

    /// Get permissions for this tier
    pub fn permissions(&self) -> TierPermissions {
        match self {
            Self::Newcomer => TierPermissions {
                can_submit_contributions: true,
                can_vote: false,
                can_validate: false,
                can_propose: false,
                validation_weight: 0.0,
            },
            Self::Contributor => TierPermissions {
                can_submit_contributions: true,
                can_vote: true,
                can_validate: false,
                can_propose: false,
                validation_weight: 0.0,
            },
            Self::Trusted => TierPermissions {
                can_submit_contributions: true,
                can_vote: true,
                can_validate: true,
                can_propose: false,
                validation_weight: 1.0,
            },
            Self::Core => TierPermissions {
                can_submit_contributions: true,
                can_vote: true,
                can_validate: true,
                can_propose: true,
                validation_weight: 2.0,
            },
            Self::Distinguished => TierPermissions {
                can_submit_contributions: true,
                can_vote: true,
                can_validate: true,
                can_propose: true,
                validation_weight: 3.0,
            },
        }
    }
}

/// Permissions granted by reputation tier
#[derive(Debug, Clone)]
pub struct TierPermissions {
    pub can_submit_contributions: bool,
    pub can_vote: bool,
    pub can_validate: bool,
    pub can_propose: bool,
    pub validation_weight: f64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_keypair_generation() {
        let keypair = ContributorKeypair::generate();
        let public_key = keypair.public_key();

        let message = b"test message";
        let signature = keypair.sign(message);

        assert!(
            ContributorKeypair::verify(&public_key, message, &signature),
            "Signature should be valid"
        );
    }

    #[test]
    fn test_invalid_signature() {
        let keypair1 = ContributorKeypair::generate();
        let keypair2 = ContributorKeypair::generate();

        let message = b"test message";
        let signature = keypair1.sign(message);

        // Verify with wrong public key should fail
        assert!(
            !ContributorKeypair::verify(&keypair2.public_key(), message, &signature),
            "Signature should be invalid with wrong key"
        );
    }

    #[test]
    fn test_founder_voting_decay() {
        let mut identity = Identity::new([0u8; 32]);
        identity.is_founder = true;
        identity.voting_power = 1000;

        // Year 0: full power
        assert_eq!(identity.effective_voting_power(0), 1000);

        // Year 1: 90% (900)
        assert_eq!(identity.effective_voting_power(1), 900);

        // Year 2: 81% (810)
        assert_eq!(identity.effective_voting_power(2), 810);

        // Year 5: ~59% (~590)
        let year_5_power = identity.effective_voting_power(5);
        assert!(year_5_power < 600 && year_5_power > 580);
    }

    #[test]
    fn test_voting_power_cap() {
        let mut identity = Identity::new([0u8; 32]);
        identity.voting_power = 2000;

        // Total network power is 10,000
        // Max allowed is 10% = 1,000
        let capped = identity.capped_voting_weight(10_000);
        assert_eq!(capped, 1000);

        // If total is 30,000, max is 3,000
        let capped2 = identity.capped_voting_weight(30_000);
        assert_eq!(capped2, 2000); // Their actual power
    }

    #[test]
    fn test_reputation_tiers() {
        assert_eq!(ReputationTier::from_score(50), ReputationTier::Newcomer);
        assert_eq!(ReputationTier::from_score(500), ReputationTier::Contributor);
        assert_eq!(ReputationTier::from_score(5_000), ReputationTier::Trusted);
        assert_eq!(ReputationTier::from_score(50_000), ReputationTier::Core);
        assert_eq!(ReputationTier::from_score(500_000), ReputationTier::Distinguished);
    }

    #[test]
    fn test_tier_permissions() {
        let newcomer = ReputationTier::Newcomer.permissions();
        assert!(newcomer.can_submit_contributions);
        assert!(!newcomer.can_vote);
        assert!(!newcomer.can_validate);

        let trusted = ReputationTier::Trusted.permissions();
        assert!(trusted.can_vote);
        assert!(trusted.can_validate);
        assert!(!trusted.can_propose);

        let core = ReputationTier::Core.permissions();
        assert!(core.can_propose);
    }
}
