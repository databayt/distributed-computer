//! Proof of Contribution (PoC)
//!
//! Validator selection weight based on historical contribution scores.
//! Contributors who have delivered more value have more weight in consensus.

use dc_core::Identity;

/// Calculate PoC weight for a contributor
pub fn calculate_poc_weight(identity: &Identity) -> u64 {
    // Base weight from reputation
    let reputation_weight = identity.reputation_score;

    // Adjust for account age (linear growth first 2 years)
    let age_factor = if identity.account_age_months < 24 {
        identity.account_age_months as f64 / 24.0
    } else {
        1.0
    };

    // Adjust for consistency (total contributions)
    let consistency_factor = (identity.total_contributions as f64).sqrt() / 10.0;
    let consistency_factor = consistency_factor.min(2.0); // Cap at 2x

    let weight = (reputation_weight as f64) * age_factor * consistency_factor;
    weight as u64
}

/// Calculate founder decay for voting power
pub fn calculate_founder_decay(years_since_founding: u32) -> f64 {
    // 10% decay per year
    0.9f64.powi(years_since_founding as i32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_founder_decay() {
        assert!((calculate_founder_decay(0) - 1.0).abs() < 0.001);
        assert!((calculate_founder_decay(1) - 0.9).abs() < 0.001);
        assert!((calculate_founder_decay(2) - 0.81).abs() < 0.001);
        assert!((calculate_founder_decay(5) - 0.59049).abs() < 0.001);
    }

    #[test]
    fn test_poc_weight_growth() {
        let young_low = Identity {
            public_key: [0u8; 32],
            display_name: None,
            github_username: None,
            created_at: 0,
            account_age_months: 1,
            total_contributions: 5,
            reputation_score: 100,
            voting_power: 0,
            is_founder: false,
        };

        let mature_high = Identity {
            public_key: [0u8; 32],
            display_name: None,
            github_username: None,
            created_at: 0,
            account_age_months: 24,
            total_contributions: 100,
            reputation_score: 10000,
            voting_power: 0,
            is_founder: false,
        };

        let young_weight = calculate_poc_weight(&young_low);
        let mature_weight = calculate_poc_weight(&mature_high);

        assert!(mature_weight > young_weight * 10);
    }
}
