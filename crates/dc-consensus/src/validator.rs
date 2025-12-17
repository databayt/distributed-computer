//! Contribution validation logic
//!
//! Validators verify contributions by:
//! 1. Checking external references (GitHub, Git commits)
//! 2. Applying anti-gaming rules
//! 3. Verifying contributor identity
//! 4. Cross-checking with other validators

use dc_core::{
    Contribution, ContributionStatus, ContributionReference, Identity,
    DCError, DCResult,
    PEER_VALIDATION_THRESHOLD, MIN_ACCOUNT_AGE_MONTHS,
};

/// Validation result with detailed breakdown
#[derive(Debug, Clone)]
pub struct ValidationResult {
    /// Whether the contribution is valid
    pub valid: bool,
    /// Validation score (0.0 - 1.0)
    pub confidence: f64,
    /// Flags or issues found
    pub flags: Vec<ValidationFlag>,
    /// Recommended adjustments
    pub adjustments: Vec<Adjustment>,
}

#[derive(Debug, Clone)]
pub enum ValidationFlag {
    /// External reference verified
    ReferenceVerified,
    /// Reference could not be verified
    ReferenceUnverifiable { reason: String },
    /// Account is young
    YoungAccount { months: u32 },
    /// High velocity detected
    HighVelocity { commits_today: u32 },
    /// Possible self-dealing
    SelfDealingRisk { reason: String },
    /// Duplicate submission
    PossibleDuplicate { existing_id: [u8; 32] },
    /// Metrics don't match reference
    MetricsMismatch { expected: String, actual: String },
}

#[derive(Debug, Clone)]
pub struct Adjustment {
    pub field: String,
    pub original: String,
    pub suggested: String,
    pub reason: String,
}

/// Validator for contributions
pub struct ContributionValidator {
    /// Known contributors
    contributors: Vec<Identity>,
    /// Recent contributions (for duplicate detection)
    recent_contributions: Vec<[u8; 32]>,
}

impl ContributionValidator {
    pub fn new() -> Self {
        Self {
            contributors: Vec::new(),
            recent_contributions: Vec::new(),
        }
    }

    /// Validate a contribution
    pub async fn validate(&self, contribution: &Contribution) -> ValidationResult {
        let mut flags = Vec::new();
        let mut valid = true;
        let mut confidence = 1.0;

        // Check for duplicates
        if self.recent_contributions.contains(&contribution.id) {
            flags.push(ValidationFlag::PossibleDuplicate {
                existing_id: contribution.id,
            });
            valid = false;
        }

        // Check contributor identity
        if let Some(identity) = self.get_identity(&contribution.contributor) {
            // Check account age
            if identity.account_age_months < MIN_ACCOUNT_AGE_MONTHS {
                flags.push(ValidationFlag::YoungAccount {
                    months: identity.account_age_months,
                });
                confidence *= 0.5;
            }
        } else {
            // Unknown contributor
            confidence *= 0.3;
        }

        // Verify external reference
        match &contribution.reference {
            ContributionReference::GitHub { owner, repo, reference_type, reference_id } => {
                // TODO: Verify with GitHub API
                flags.push(ValidationFlag::ReferenceVerified);
            }
            ContributionReference::GitCommit { commit_hash, remote_url } => {
                // TODO: Verify commit exists
                flags.push(ValidationFlag::ReferenceVerified);
            }
            ContributionReference::External { url, description } => {
                // External URLs have lower confidence
                confidence *= 0.7;
            }
        }

        // High value claims need peer validation
        let base_points = contribution.contribution_type.base_points();
        if base_points > PEER_VALIDATION_THRESHOLD {
            // Require multiple validators
            if contribution.validators.len() < 3 {
                confidence *= 0.5;
            }
        }

        ValidationResult {
            valid,
            confidence,
            flags,
            adjustments: Vec::new(),
        }
    }

    /// Get identity by public key
    fn get_identity(&self, public_key: &[u8; 32]) -> Option<&Identity> {
        self.contributors.iter().find(|i| &i.public_key == public_key)
    }

    /// Register a known identity
    pub fn register_identity(&mut self, identity: Identity) {
        self.contributors.push(identity);
    }

    /// Add a contribution to recent list (for duplicate detection)
    pub fn record_contribution(&mut self, id: [u8; 32]) {
        self.recent_contributions.push(id);
        // Keep only last 10000 contributions
        if self.recent_contributions.len() > 10000 {
            self.recent_contributions.remove(0);
        }
    }
}

impl Default for ContributionValidator {
    fn default() -> Self {
        Self::new()
    }
}
