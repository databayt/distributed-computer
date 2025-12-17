//! Contribution analyzer
//!
//! Analyzes contributions for:
//! - Code quality
//! - Impact assessment
//! - Anti-gaming detection

use crate::{DetectedContribution, QualitySignals};
use dc_core::{ContributionType, Complexity};

/// Analyze a detected contribution for quality and impact
pub fn analyze_contribution(contribution: &DetectedContribution) -> AnalysisResult {
    let mut result = AnalysisResult::default();

    // Calculate base points
    result.base_points = contribution.contribution_type.base_points();

    // Apply quality multiplier
    result.quality_multiplier = contribution.quality_signals.calculate_multiplier();

    // Calculate final points
    result.final_points = ((result.base_points as f64) * result.quality_multiplier) as u32;

    // Check anti-gaming flags
    result.flags = check_anti_gaming(contribution);

    // Confidence score based on evidence quality
    result.confidence = calculate_confidence(contribution);

    result
}

/// Analysis result
#[derive(Debug, Default)]
pub struct AnalysisResult {
    pub base_points: u32,
    pub quality_multiplier: f64,
    pub final_points: u32,
    pub confidence: f64,
    pub flags: Vec<AnalysisFlag>,
}

/// Anti-gaming and quality flags
#[derive(Debug, Clone)]
pub enum AnalysisFlag {
    /// Unusually high lines of code
    HighLoc { lines: u32, threshold: u32 },
    /// Many small commits (possible gaming)
    ManySmallCommits { count: u32 },
    /// Single file change (might be auto-generated)
    SingleFileChange,
    /// Weekend/night work (positive signal)
    OffHoursWork,
    /// New contributor
    NewContributor,
    /// High velocity (> 100 commits/day)
    HighVelocity { commits_per_day: u32 },
    /// Self-merge (no peer review)
    SelfMerge,
    /// Tests included (positive)
    IncludesTests,
    /// Documentation included (positive)
    IncludesDocs,
}

/// Check for anti-gaming patterns
fn check_anti_gaming(contribution: &DetectedContribution) -> Vec<AnalysisFlag> {
    let mut flags = Vec::new();

    if let ContributionType::Code { lines_added, files_changed, .. } = &contribution.contribution_type {
        // Check for unusually high LOC
        if *lines_added > 1000 {
            flags.push(AnalysisFlag::HighLoc {
                lines: *lines_added,
                threshold: 1000,
            });
        }

        // Single file changes might be auto-generated
        if *files_changed == 1 && *lines_added > 500 {
            flags.push(AnalysisFlag::SingleFileChange);
        }
    }

    // Positive flags
    if contribution.quality_signals.has_tests {
        flags.push(AnalysisFlag::IncludesTests);
    }

    if contribution.quality_signals.has_docs {
        flags.push(AnalysisFlag::IncludesDocs);
    }

    flags
}

/// Calculate confidence score for the contribution
fn calculate_confidence(contribution: &DetectedContribution) -> f64 {
    let mut confidence = 0.5; // Base confidence

    // GitHub reference increases confidence
    if matches!(&contribution.reference, dc_core::ContributionReference::GitHub { .. }) {
        confidence += 0.3;
    }

    // Quality signals increase confidence
    if contribution.quality_signals.ci_passed {
        confidence += 0.1;
    }

    if contribution.quality_signals.review_approvals > 0 {
        confidence += 0.1;
    }

    confidence.min(1.0)
}

/// Detect potential code churn (deleted within 30 days)
pub fn detect_churn(
    current_additions: u32,
    _previous_contributions: &[(i64, u32)], // (timestamp, lines_added)
) -> Option<f64> {
    // TODO: Implement churn detection by comparing with previous contributions
    // Return penalty multiplier if churn detected
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use dc_core::ContributionReference;

    #[test]
    fn test_analysis() {
        let contribution = DetectedContribution {
            reference: ContributionReference::GitHub {
                owner: "test".into(),
                repo: "repo".into(),
                reference_type: dc_core::GitHubReferenceType::PullRequest,
                reference_id: "1".into(),
            },
            contribution_type: ContributionType::Code {
                lines_added: 100,
                lines_removed: 10,
                files_changed: 5,
                complexity: Complexity::Medium,
            },
            github_username: "testuser".into(),
            estimated_hours: 2.0,
            quality_signals: QualitySignals {
                has_tests: true,
                has_docs: false,
                review_approvals: 1,
                coverage_change: None,
                ci_passed: true,
                commit_quality: 0.8,
            },
            raw_data: serde_json::Value::Null,
        };

        let result = analyze_contribution(&contribution);

        assert!(result.base_points > 0);
        assert!(result.quality_multiplier > 1.0);
        assert!(result.confidence > 0.5);
        assert!(result.flags.iter().any(|f| matches!(f, AnalysisFlag::IncludesTests)));
    }
}
