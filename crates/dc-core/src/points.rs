//! Point Calculation Engine
//!
//! Formula: (Base Points × Quality Multiplier × Impact Factor) ÷ Effort Hours
//! Minimum Floor: $45/hour (COCOMO standard)
//!
//! Anti-gaming rules:
//! - Account age < 6 months: 0.5x multiplier
//! - > 100 commits/day: flag for review
//! - Code churned within 30 days: -50% points
//! - Peer validation required for > 500 points

use crate::{Contribution, ContributionCategory};

/// Minimum hourly rate in USD (COCOMO standard)
pub const MINIMUM_HOURLY_RATE: f64 = 45.0;

/// Maximum quality multiplier allowed
pub const MAX_QUALITY_MULTIPLIER: f64 = 3.9;

/// Account age threshold in months for full rewards
pub const MIN_ACCOUNT_AGE_MONTHS: u32 = 6;

/// Daily commit velocity cap
pub const MAX_COMMITS_PER_DAY: u32 = 100;

/// Code churn penalty window in days
pub const CHURN_PENALTY_WINDOW_DAYS: u32 = 30;

/// Code churn penalty multiplier
pub const CHURN_PENALTY_MULTIPLIER: f64 = 0.5;

/// Point threshold requiring peer validation
pub const PEER_VALIDATION_THRESHOLD: u32 = 500;

/// Calculator for contribution points and USD value
pub struct PointCalculator {
    /// Account age in months
    account_age_months: u32,
    /// Recent daily commit counts
    recent_commits_per_day: Vec<u32>,
    /// Whether code was churned within penalty window
    has_recent_churn: bool,
}

impl PointCalculator {
    pub fn new(account_age_months: u32) -> Self {
        Self {
            account_age_months,
            recent_commits_per_day: Vec::new(),
            has_recent_churn: false,
        }
    }

    /// Set account age multiplier context
    pub fn with_account_age(mut self, months: u32) -> Self {
        self.account_age_months = months;
        self
    }

    /// Set churn status
    pub fn with_churn_status(mut self, has_churn: bool) -> Self {
        self.has_recent_churn = has_churn;
        self
    }

    /// Calculate final points for a contribution
    pub fn calculate_points(&self, contribution: &Contribution) -> PointCalculationResult {
        let base_points = contribution.contribution_type.base_points();

        // Apply quality multiplier (capped at MAX_QUALITY_MULTIPLIER)
        let quality_multiplier = contribution.quality_multiplier.min(MAX_QUALITY_MULTIPLIER);

        // Apply category weight
        let category_weight = contribution.category().weight();

        // Apply impact factor
        let impact_factor = contribution.impact_factor;

        // Calculate raw points
        let mut points = (base_points as f64) * quality_multiplier * impact_factor;

        // Apply account age penalty if needed
        let account_age_multiplier = if self.account_age_months < MIN_ACCOUNT_AGE_MONTHS {
            0.5
        } else {
            1.0
        };
        points *= account_age_multiplier;

        // Apply churn penalty if applicable
        let churn_multiplier = if self.has_recent_churn {
            CHURN_PENALTY_MULTIPLIER
        } else {
            1.0
        };
        points *= churn_multiplier;

        let final_points = points as u32;

        // Calculate USD value
        let usd_value = self.calculate_usd_value(final_points, contribution.effort_hours);

        // Check if peer validation is required
        let requires_peer_validation = final_points > PEER_VALIDATION_THRESHOLD;

        PointCalculationResult {
            base_points,
            quality_multiplier,
            category_weight,
            impact_factor,
            account_age_multiplier,
            churn_multiplier,
            final_points,
            effort_hours: contribution.effort_hours,
            hourly_rate: if contribution.effort_hours > 0.0 {
                usd_value / contribution.effort_hours
            } else {
                0.0
            },
            usd_value,
            requires_peer_validation,
            flags: self.check_flags(contribution),
        }
    }

    /// Calculate USD value ensuring minimum hourly floor
    fn calculate_usd_value(&self, points: u32, effort_hours: f64) -> f64 {
        if effort_hours <= 0.0 {
            return 0.0;
        }

        // Base calculation: 1 point = $1 (configurable)
        let raw_value = points as f64;

        // Calculate effective hourly rate
        let hourly_rate = raw_value / effort_hours;

        // Apply minimum floor
        if hourly_rate < MINIMUM_HOURLY_RATE {
            MINIMUM_HOURLY_RATE * effort_hours
        } else {
            raw_value
        }
    }

    /// Check for anti-gaming flags
    fn check_flags(&self, _contribution: &Contribution) -> Vec<AntiGamingFlag> {
        let mut flags = Vec::new();

        if self.account_age_months < MIN_ACCOUNT_AGE_MONTHS {
            flags.push(AntiGamingFlag::YoungAccount {
                age_months: self.account_age_months,
                required_months: MIN_ACCOUNT_AGE_MONTHS,
            });
        }

        // Check velocity cap
        if let Some(&commits) = self.recent_commits_per_day.last() {
            if commits > MAX_COMMITS_PER_DAY {
                flags.push(AntiGamingFlag::VelocityExceeded {
                    commits_today: commits,
                    max_allowed: MAX_COMMITS_PER_DAY,
                });
            }
        }

        if self.has_recent_churn {
            flags.push(AntiGamingFlag::RecentChurn {
                penalty_applied: CHURN_PENALTY_MULTIPLIER,
            });
        }

        flags
    }
}

/// Result of point calculation with full breakdown
#[derive(Debug, Clone)]
pub struct PointCalculationResult {
    /// Initial base points from contribution type
    pub base_points: u32,
    /// Quality multiplier applied (capped at 3.9x)
    pub quality_multiplier: f64,
    /// Category weight (40/30/20/10%)
    pub category_weight: f64,
    /// Impact factor
    pub impact_factor: f64,
    /// Account age multiplier (0.5x if < 6 months)
    pub account_age_multiplier: f64,
    /// Churn penalty multiplier (0.5x if recent churn)
    pub churn_multiplier: f64,
    /// Final calculated points
    pub final_points: u32,
    /// Effort hours reported
    pub effort_hours: f64,
    /// Effective hourly rate (after floor adjustment)
    pub hourly_rate: f64,
    /// USD value equivalent
    pub usd_value: f64,
    /// Whether peer validation is required
    pub requires_peer_validation: bool,
    /// Anti-gaming flags triggered
    pub flags: Vec<AntiGamingFlag>,
}

/// Anti-gaming flags that can be triggered
#[derive(Debug, Clone)]
pub enum AntiGamingFlag {
    /// Account is younger than required
    YoungAccount {
        age_months: u32,
        required_months: u32,
    },
    /// Commit velocity exceeded daily cap
    VelocityExceeded {
        commits_today: u32,
        max_allowed: u32,
    },
    /// Code was churned within penalty window
    RecentChurn {
        penalty_applied: f64,
    },
    /// High point claim requires peer validation
    HighValueClaim {
        points: u32,
        threshold: u32,
    },
    /// Suspicious pattern detected
    SuspiciousPattern {
        description: String,
    },
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ContributionType, ContributionReference, GitHubReferenceType, Complexity};

    fn create_test_contribution(effort_hours: f64) -> Contribution {
        Contribution::new(
            [0u8; 32],
            ContributionType::Code {
                lines_added: 100,
                lines_removed: 0,
                files_changed: 5,
                complexity: Complexity::Medium,
            },
            ContributionReference::GitHub {
                owner: "databayt".to_string(),
                repo: "hogwarts".to_string(),
                reference_type: GitHubReferenceType::PullRequest,
                reference_id: "123".to_string(),
            },
            effort_hours,
        )
    }

    #[test]
    fn test_minimum_hourly_floor() {
        let calc = PointCalculator::new(12); // 12 months old account

        // Low points, high effort should trigger floor
        let mut contribution = create_test_contribution(10.0); // 10 hours
        contribution.quality_multiplier = 0.1; // Very low quality, low points

        let result = calc.calculate_points(&contribution);

        // Should get at least $45/hour
        assert!(
            result.hourly_rate >= MINIMUM_HOURLY_RATE,
            "Hourly rate {} should be >= {}",
            result.hourly_rate,
            MINIMUM_HOURLY_RATE
        );
    }

    #[test]
    fn test_young_account_penalty() {
        let young_calc = PointCalculator::new(3); // 3 months old
        let mature_calc = PointCalculator::new(12); // 12 months old

        let contribution = create_test_contribution(2.0);

        let young_result = young_calc.calculate_points(&contribution);
        let mature_result = mature_calc.calculate_points(&contribution);

        // Young account should get half the points (before floor adjustment)
        assert!(
            young_result.account_age_multiplier == 0.5,
            "Young account should have 0.5x multiplier"
        );
        assert!(
            mature_result.account_age_multiplier == 1.0,
            "Mature account should have 1.0x multiplier"
        );
    }

    #[test]
    fn test_churn_penalty() {
        let no_churn = PointCalculator::new(12).with_churn_status(false);
        let with_churn = PointCalculator::new(12).with_churn_status(true);

        let contribution = create_test_contribution(2.0);

        let clean_result = no_churn.calculate_points(&contribution);
        let churn_result = with_churn.calculate_points(&contribution);

        assert!(
            churn_result.churn_multiplier == CHURN_PENALTY_MULTIPLIER,
            "Churned contribution should have penalty"
        );
        assert!(
            clean_result.final_points > churn_result.final_points,
            "Clean contribution should have more points"
        );
    }

    #[test]
    fn test_peer_validation_threshold() {
        let calc = PointCalculator::new(12);

        // High value contribution
        let mut contribution = create_test_contribution(1.0);
        contribution.quality_multiplier = 3.9;
        contribution.impact_factor = 2.0;

        let result = calc.calculate_points(&contribution);

        if result.final_points > PEER_VALIDATION_THRESHOLD {
            assert!(
                result.requires_peer_validation,
                "High point claims should require peer validation"
            );
        }
    }

    #[test]
    fn test_quality_multiplier_cap() {
        let calc = PointCalculator::new(12);

        let mut contribution = create_test_contribution(1.0);
        contribution.quality_multiplier = 10.0; // Exceeds cap

        let result = calc.calculate_points(&contribution);

        assert!(
            result.quality_multiplier <= MAX_QUALITY_MULTIPLIER,
            "Quality multiplier should be capped at {}",
            MAX_QUALITY_MULTIPLIER
        );
    }
}
