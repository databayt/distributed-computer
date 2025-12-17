//! GitHub API client

use crate::{GitHubConfig, DetectedContribution, QualitySignals, analyze_complexity, estimate_effort_hours};
use dc_core::{ContributionType, ContributionReference, GitHubReferenceType, DCError, DCResult};
use serde::{Deserialize, Serialize};
use tracing::{info, warn};

/// GitHub API client
pub struct GitHubClient {
    config: GitHubConfig,
    client: reqwest::Client,
}

impl GitHubClient {
    pub fn new(config: GitHubConfig) -> Self {
        Self {
            config,
            client: reqwest::Client::new(),
        }
    }

    /// Fetch pull request details
    pub async fn get_pull_request(
        &self,
        owner: &str,
        repo: &str,
        pr_number: u64,
    ) -> DCResult<PullRequestData> {
        let url = format!(
            "{}/repos/{}/{}/pulls/{}",
            self.config.api_base, owner, repo, pr_number
        );

        let response = self.client
            .get(&url)
            .header("Authorization", format!("Bearer {}", self.config.token))
            .header("User-Agent", "distributed-computer")
            .send()
            .await
            .map_err(|e| DCError::GitHubApiError(e.to_string()))?;

        if !response.status().is_success() {
            return Err(DCError::GitHubApiError(format!(
                "GitHub API error: {}",
                response.status()
            )));
        }

        let data: PullRequestData = response
            .json()
            .await
            .map_err(|e| DCError::GitHubApiError(e.to_string()))?;

        Ok(data)
    }

    /// Fetch commit details
    pub async fn get_commit(
        &self,
        owner: &str,
        repo: &str,
        sha: &str,
    ) -> DCResult<CommitData> {
        let url = format!(
            "{}/repos/{}/{}/commits/{}",
            self.config.api_base, owner, repo, sha
        );

        let response = self.client
            .get(&url)
            .header("Authorization", format!("Bearer {}", self.config.token))
            .header("User-Agent", "distributed-computer")
            .send()
            .await
            .map_err(|e| DCError::GitHubApiError(e.to_string()))?;

        if !response.status().is_success() {
            return Err(DCError::GitHubApiError(format!(
                "GitHub API error: {}",
                response.status()
            )));
        }

        let data: CommitData = response
            .json()
            .await
            .map_err(|e| DCError::GitHubApiError(e.to_string()))?;

        Ok(data)
    }

    /// Convert PR to detected contribution
    pub async fn pr_to_contribution(
        &self,
        owner: &str,
        repo: &str,
        pr_number: u64,
    ) -> DCResult<DetectedContribution> {
        let pr = self.get_pull_request(owner, repo, pr_number).await?;

        let complexity = analyze_complexity(
            pr.additions as u32,
            pr.deletions as u32,
            pr.changed_files as u32,
        );

        // Estimate effort from commits
        let commit_timestamps: Vec<i64> = vec![
            pr.created_at.timestamp(),
            pr.merged_at.as_ref().map(|d| d.timestamp()).unwrap_or_else(|| chrono::Utc::now().timestamp()),
        ];
        let estimated_hours = estimate_effort_hours(&commit_timestamps);

        // Extract quality signals
        let quality_signals = QualitySignals {
            has_tests: pr.title.to_lowercase().contains("test")
                || pr.body.as_ref().map(|b| b.to_lowercase().contains("test")).unwrap_or(false),
            has_docs: pr.title.to_lowercase().contains("doc")
                || pr.body.as_ref().map(|b| b.to_lowercase().contains("document")).unwrap_or(false),
            review_approvals: 0, // Would need to fetch reviews
            coverage_change: None,
            ci_passed: pr.mergeable.unwrap_or(true),
            commit_quality: calculate_commit_message_quality(&pr.title),
        };

        let contribution = DetectedContribution {
            reference: ContributionReference::GitHub {
                owner: owner.to_string(),
                repo: repo.to_string(),
                reference_type: GitHubReferenceType::PullRequest,
                reference_id: pr_number.to_string(),
            },
            contribution_type: ContributionType::Code {
                lines_added: pr.additions as u32,
                lines_removed: pr.deletions as u32,
                files_changed: pr.changed_files as u32,
                complexity,
            },
            github_username: pr.user.login,
            estimated_hours,
            quality_signals,
            raw_data: serde_json::to_value(&pr).unwrap_or_default(),
        };

        Ok(contribution)
    }
}

/// Calculate commit message quality score
fn calculate_commit_message_quality(message: &str) -> f64 {
    let mut score = 0.5; // Base score

    // Length check
    if message.len() >= 10 && message.len() <= 72 {
        score += 0.2;
    }

    // Conventional commits format
    let conventional_prefixes = ["feat", "fix", "docs", "style", "refactor", "test", "chore"];
    if conventional_prefixes.iter().any(|p| message.to_lowercase().starts_with(p)) {
        score += 0.2;
    }

    // Not generic
    let generic_messages = ["update", "fix", "wip", "misc", "changes"];
    if !generic_messages.iter().any(|g| message.to_lowercase() == *g) {
        score += 0.1;
    }

    score.min(1.0)
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PullRequestData {
    pub number: u64,
    pub title: String,
    pub body: Option<String>,
    pub user: GitHubUser,
    pub state: String,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub merged_at: Option<chrono::DateTime<chrono::Utc>>,
    pub additions: u64,
    pub deletions: u64,
    pub changed_files: u64,
    pub mergeable: Option<bool>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CommitData {
    pub sha: String,
    pub commit: CommitInfo,
    pub author: Option<GitHubUser>,
    pub stats: Option<CommitStats>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CommitInfo {
    pub message: String,
    pub author: CommitAuthor,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CommitAuthor {
    pub name: String,
    pub email: String,
    pub date: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CommitStats {
    pub additions: u64,
    pub deletions: u64,
    pub total: u64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GitHubUser {
    pub login: String,
    pub id: u64,
}
