//! Contribution tracking types
//!
//! Based on the shared economy model from ed.databayt.org/en/docs/shared-economy
//!
//! Categories with weights:
//! - Technical Work (40%): Code, bugs, architecture
//! - Community (30%): Forum, tutorials, translations
//! - Strategy (20%): Proposals, research, audits
//! - Ecosystem (10%): Blog posts, integrations

use borsh::{BorshDeserialize, BorshSerialize};
use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use uuid::Uuid;

/// Contribution category with associated weight
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, BorshSerialize, BorshDeserialize)]
pub enum ContributionCategory {
    /// Technical Work (40%) - Code, bugs, architecture
    Technical,
    /// Community Engagement (30%) - Forum, tutorials, translations
    Community,
    /// Strategic Input (20%) - Proposals, research, audits
    Strategy,
    /// Ecosystem Building (10%) - Blog posts, integrations
    Ecosystem,
}

impl ContributionCategory {
    /// Get the weight multiplier for this category (0.0 - 1.0)
    pub fn weight(&self) -> f64 {
        match self {
            Self::Technical => 0.40,
            Self::Community => 0.30,
            Self::Strategy => 0.20,
            Self::Ecosystem => 0.10,
        }
    }
}

/// Complexity level for code contributions
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, BorshSerialize, BorshDeserialize)]
pub enum Complexity {
    /// Simple changes, typo fixes, formatting
    Low,
    /// Standard features, moderate logic
    Medium,
    /// Complex algorithms, architectural changes
    High,
    /// Critical infrastructure, security-sensitive
    Critical,
}

impl Complexity {
    /// Get the complexity multiplier
    pub fn multiplier(&self) -> f64 {
        match self {
            Self::Low => 1.0,
            Self::Medium => 1.5,
            Self::High => 2.5,
            Self::Critical => 4.0,
        }
    }
}

/// Bug severity levels
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, BorshSerialize, BorshDeserialize)]
pub enum Severity {
    /// Cosmetic issues, minor UX problems
    Low,
    /// Feature broken but workaround exists
    Medium,
    /// Feature completely broken
    High,
    /// Data loss, security vulnerability, network halt
    Critical,
}

impl Severity {
    /// Get the severity multiplier for bug fixes
    pub fn multiplier(&self) -> f64 {
        match self {
            Self::Low => 1.0,
            Self::Medium => 2.0,
            Self::High => 3.0,
            Self::Critical => 4.0,
        }
    }
}

/// Specific type of contribution with associated metrics
#[derive(Debug, Clone, Serialize, Deserialize, BorshSerialize, BorshDeserialize)]
pub enum ContributionType {
    /// Code contribution (lines × complexity)
    Code {
        lines_added: u32,
        lines_removed: u32,
        files_changed: u32,
        complexity: Complexity,
    },
    /// Bug fix (5 base points × severity)
    BugFix {
        severity: Severity,
        time_to_fix_hours: f64,
    },
    /// Architecture design (100 base points flat)
    Architecture {
        description: String,
    },
    /// Issue resolution helping users (10 points per user unblocked)
    IssueResolution {
        users_unblocked: u32,
    },
    /// Tutorial creation (500 base points)
    Tutorial {
        estimated_reach: u32,
    },
    /// Translation work (50 base + per key)
    Translation {
        language: String,
        keys_translated: u32,
    },
    /// Feature proposal (50 points if accepted)
    FeatureProposal {
        accepted: bool,
    },
    /// User research (30 points per interview)
    UserResearch {
        interviews_conducted: u32,
    },
    /// Security audit (200 base + 50 per vulnerability)
    SecurityAudit {
        vulnerabilities_found: u32,
    },
    /// Blog post (viewership scaled)
    BlogPost {
        views: u32,
    },
    /// Integration with external service (150 points per user)
    Integration {
        users_benefited: u32,
    },
    /// Educational content (50 points per student)
    Education {
        students_reached: u32,
    },
}

impl ContributionType {
    /// Get the category for this contribution type
    pub fn category(&self) -> ContributionCategory {
        match self {
            Self::Code { .. } | Self::BugFix { .. } | Self::Architecture { .. } => {
                ContributionCategory::Technical
            }
            Self::IssueResolution { .. } | Self::Tutorial { .. } | Self::Translation { .. } => {
                ContributionCategory::Community
            }
            Self::FeatureProposal { .. } | Self::UserResearch { .. } | Self::SecurityAudit { .. } => {
                ContributionCategory::Strategy
            }
            Self::BlogPost { .. } | Self::Integration { .. } | Self::Education { .. } => {
                ContributionCategory::Ecosystem
            }
        }
    }

    /// Calculate base points for this contribution type
    pub fn base_points(&self) -> u32 {
        match self {
            Self::Code { lines_added, lines_removed, complexity, .. } => {
                let net_lines = (*lines_added as f64 - *lines_removed as f64 * 0.5).max(0.0);
                (net_lines * complexity.multiplier()) as u32
            }
            Self::BugFix { severity, .. } => {
                (5.0 * severity.multiplier()) as u32
            }
            Self::Architecture { .. } => 100,
            Self::IssueResolution { users_unblocked } => users_unblocked * 10,
            Self::Tutorial { .. } => 500,
            Self::Translation { keys_translated, .. } => 50 + keys_translated,
            Self::FeatureProposal { accepted } => if *accepted { 50 } else { 0 },
            Self::UserResearch { interviews_conducted } => interviews_conducted * 30,
            Self::SecurityAudit { vulnerabilities_found } => 200 + vulnerabilities_found * 50,
            Self::BlogPost { views } => (*views as f64 / 100.0).min(500.0) as u32,
            Self::Integration { users_benefited } => users_benefited * 150,
            Self::Education { students_reached } => students_reached * 50,
        }
    }
}

/// Reference to external proof of contribution
#[derive(Debug, Clone, Serialize, Deserialize, BorshSerialize, BorshDeserialize)]
pub enum ContributionReference {
    /// GitHub reference (repo:owner/name, type:pr|commit|issue, id)
    GitHub {
        owner: String,
        repo: String,
        reference_type: GitHubReferenceType,
        reference_id: String,
    },
    /// Git commit hash (for non-GitHub sources)
    GitCommit {
        commit_hash: String,
        remote_url: Option<String>,
    },
    /// External URL proof
    External {
        url: String,
        description: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize, BorshSerialize, BorshDeserialize)]
pub enum GitHubReferenceType {
    PullRequest,
    Commit,
    Issue,
    Discussion,
    Release,
}

/// Status of a contribution claim
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, BorshSerialize, BorshDeserialize)]
pub enum ContributionStatus {
    /// Submitted, awaiting validation
    Pending,
    /// Being validated by peers
    Validating,
    /// Approved and points allocated
    Approved,
    /// Rejected with reason
    Rejected,
    /// Disputed, under review
    Disputed,
}

/// A contribution record on the network
#[derive(Debug, Clone, Serialize, Deserialize, BorshSerialize, BorshDeserialize)]
pub struct Contribution {
    /// Unique identifier
    pub id: [u8; 32],
    /// Public key of the contributor
    pub contributor: [u8; 32],
    /// Type of contribution with metrics
    pub contribution_type: ContributionType,
    /// External reference/proof
    pub reference: ContributionReference,
    /// When the contribution was submitted
    pub submitted_at: i64,
    /// When the work was actually done (from Git/GitHub)
    pub work_timestamp: Option<i64>,
    /// Quality multiplier (up to 3.9x)
    pub quality_multiplier: f64,
    /// Impact factor
    pub impact_factor: f64,
    /// Estimated effort in hours
    pub effort_hours: f64,
    /// Current status
    pub status: ContributionStatus,
    /// Validators who approved this contribution
    pub validators: Vec<[u8; 32]>,
    /// Final calculated points
    pub final_points: Option<u32>,
    /// USD value equivalent
    pub usd_value: Option<f64>,
}

impl Contribution {
    /// Create a new contribution
    pub fn new(
        contributor: [u8; 32],
        contribution_type: ContributionType,
        reference: ContributionReference,
        effort_hours: f64,
    ) -> Self {
        let id = Self::generate_id(&contributor, &reference);
        Self {
            id,
            contributor,
            contribution_type,
            reference,
            submitted_at: Utc::now().timestamp(),
            work_timestamp: None,
            quality_multiplier: 1.0,
            impact_factor: 1.0,
            effort_hours,
            status: ContributionStatus::Pending,
            validators: Vec::new(),
            final_points: None,
            usd_value: None,
        }
    }

    /// Generate unique ID from contributor and reference
    fn generate_id(contributor: &[u8; 32], reference: &ContributionReference) -> [u8; 32] {
        use sha2::{Sha256, Digest};
        let mut hasher = Sha256::new();
        hasher.update(contributor);
        hasher.update(borsh::to_vec(reference).unwrap_or_default());
        hasher.update(Utc::now().timestamp().to_le_bytes());
        let result = hasher.finalize();
        let mut id = [0u8; 32];
        id.copy_from_slice(&result);
        id
    }

    /// Get the category of this contribution
    pub fn category(&self) -> ContributionCategory {
        self.contribution_type.category()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_category_weights() {
        assert_eq!(ContributionCategory::Technical.weight(), 0.40);
        assert_eq!(ContributionCategory::Community.weight(), 0.30);
        assert_eq!(ContributionCategory::Strategy.weight(), 0.20);
        assert_eq!(ContributionCategory::Ecosystem.weight(), 0.10);
    }

    #[test]
    fn test_code_base_points() {
        let code = ContributionType::Code {
            lines_added: 100,
            lines_removed: 20,
            files_changed: 5,
            complexity: Complexity::Medium,
        };
        // (100 - 20*0.5) * 1.5 = 90 * 1.5 = 135
        assert_eq!(code.base_points(), 135);
    }

    #[test]
    fn test_bug_fix_points() {
        let critical_bug = ContributionType::BugFix {
            severity: Severity::Critical,
            time_to_fix_hours: 4.0,
        };
        // 5 * 4.0 = 20
        assert_eq!(critical_bug.base_points(), 20);
    }

    #[test]
    fn test_contribution_type_categories() {
        assert_eq!(
            ContributionType::Code {
                lines_added: 0,
                lines_removed: 0,
                files_changed: 0,
                complexity: Complexity::Low,
            }.category(),
            ContributionCategory::Technical
        );
        assert_eq!(
            ContributionType::Tutorial { estimated_reach: 100 }.category(),
            ContributionCategory::Community
        );
        assert_eq!(
            ContributionType::FeatureProposal { accepted: true }.category(),
            ContributionCategory::Strategy
        );
        assert_eq!(
            ContributionType::BlogPost { views: 1000 }.category(),
            ContributionCategory::Ecosystem
        );
    }
}
