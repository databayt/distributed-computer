//! DC Oracle - GitHub and Git Integration
//!
//! Provides automatic contribution tracking by:
//! - Monitoring GitHub repositories for contributions
//! - Analyzing commits, PRs, issues, and reviews
//! - Converting GitHub activity to contribution claims
//! - Verifying contribution authenticity
//!
//! The oracle acts as a bridge between Git/GitHub and the network,
//! making GitHub an "open ledger" where all contributions are transparent.

pub mod github;
pub mod git;
pub mod analyzer;

use dc_core::{Contribution, ContributionType, ContributionReference, GitHubReferenceType, Complexity};
use serde::{Deserialize, Serialize};

/// GitHub API configuration
#[derive(Debug, Clone)]
pub struct GitHubConfig {
    /// GitHub API token
    pub token: String,
    /// GitHub API base URL (for GitHub Enterprise support)
    pub api_base: String,
    /// Repositories to monitor
    pub repositories: Vec<RepositoryConfig>,
}

impl GitHubConfig {
    pub fn new(token: String) -> Self {
        Self {
            token,
            api_base: "https://api.github.com".to_string(),
            repositories: Vec::new(),
        }
    }
}

/// Repository configuration
#[derive(Debug, Clone)]
pub struct RepositoryConfig {
    pub owner: String,
    pub name: String,
    /// Whether to auto-track contributions
    pub auto_track: bool,
    /// Minimum PR size to track (lines changed)
    pub min_pr_size: u32,
}

/// Contribution detected from GitHub
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DetectedContribution {
    /// GitHub reference
    pub reference: ContributionReference,
    /// Detected contribution type
    pub contribution_type: ContributionType,
    /// GitHub username
    pub github_username: String,
    /// Estimated effort hours (from commit timestamps)
    pub estimated_hours: f64,
    /// Quality indicators
    pub quality_signals: QualitySignals,
    /// Raw data from GitHub API
    pub raw_data: serde_json::Value,
}

/// Quality signals extracted from GitHub
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct QualitySignals {
    /// Has tests
    pub has_tests: bool,
    /// Has documentation
    pub has_docs: bool,
    /// Number of review approvals
    pub review_approvals: u32,
    /// Code coverage change (if available)
    pub coverage_change: Option<f64>,
    /// CI passed
    pub ci_passed: bool,
    /// Commit message quality (0.0 - 1.0)
    pub commit_quality: f64,
}

impl QualitySignals {
    /// Calculate quality multiplier (up to 3.9x)
    pub fn calculate_multiplier(&self) -> f64 {
        let mut multiplier = 1.0;

        // Tests: +0.5x
        if self.has_tests {
            multiplier += 0.5;
        }

        // Docs: +0.3x
        if self.has_docs {
            multiplier += 0.3;
        }

        // Reviews: +0.2x per approval (up to 3)
        multiplier += (self.review_approvals.min(3) as f64) * 0.2;

        // Coverage: +0.3x if improved
        if let Some(change) = self.coverage_change {
            if change > 0.0 {
                multiplier += 0.3;
            }
        }

        // CI: +0.2x
        if self.ci_passed {
            multiplier += 0.2;
        }

        // Commit quality: +0.4x * quality
        multiplier += 0.4 * self.commit_quality;

        // Cap at 3.9x
        multiplier.min(3.9)
    }
}

/// Analyze code complexity from diff
pub fn analyze_complexity(additions: u32, deletions: u32, files_changed: u32) -> Complexity {
    let net_changes = additions.saturating_sub(deletions / 2);
    let avg_per_file = if files_changed > 0 {
        net_changes / files_changed
    } else {
        net_changes
    };

    match (net_changes, avg_per_file, files_changed) {
        (0..=20, _, _) => Complexity::Low,
        (21..=100, _, 1..=3) => Complexity::Medium,
        (21..=100, _, _) => Complexity::High,
        (101..=500, _, _) => Complexity::High,
        _ => Complexity::Critical,
    }
}

/// Estimate effort hours from commit timestamps
pub fn estimate_effort_hours(commit_timestamps: &[i64]) -> f64 {
    if commit_timestamps.len() < 2 {
        return 1.0; // Minimum 1 hour
    }

    let mut sorted = commit_timestamps.to_vec();
    sorted.sort();

    let mut total_hours = 0.0;
    let mut prev_time = sorted[0];

    for &time in &sorted[1..] {
        let gap_hours = (time - prev_time) as f64 / 3600.0;
        // Cap gaps at 4 hours (assume breaks/context switches)
        total_hours += gap_hours.min(4.0);
        prev_time = time;
    }

    // Minimum 1 hour, maximum 40 hours per contribution
    total_hours.max(1.0).min(40.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_complexity_analysis() {
        assert_eq!(analyze_complexity(10, 5, 1), Complexity::Low);
        assert_eq!(analyze_complexity(50, 10, 2), Complexity::Medium);
        assert_eq!(analyze_complexity(200, 50, 10), Complexity::High);
        assert_eq!(analyze_complexity(1000, 100, 20), Complexity::Critical);
    }

    #[test]
    fn test_quality_multiplier() {
        let basic = QualitySignals::default();
        assert!((basic.calculate_multiplier() - 1.0).abs() < 0.001);

        let excellent = QualitySignals {
            has_tests: true,
            has_docs: true,
            review_approvals: 3,
            coverage_change: Some(5.0),
            ci_passed: true,
            commit_quality: 1.0,
        };
        assert!((excellent.calculate_multiplier() - 3.3).abs() < 0.1);
    }

    #[test]
    fn test_effort_estimation() {
        let single_commit = vec![1000000i64];
        assert_eq!(estimate_effort_hours(&single_commit), 1.0);

        // 2 hours between commits
        let two_commits = vec![0i64, 7200];
        assert!((estimate_effort_hours(&two_commits) - 2.0).abs() < 0.01);

        // Gap > 4 hours should be capped
        let long_gap = vec![0i64, 36000]; // 10 hours
        assert!((estimate_effort_hours(&long_gap) - 4.0).abs() < 0.01);
    }
}
