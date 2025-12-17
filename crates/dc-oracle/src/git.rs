//! Local Git repository analysis

use git2::{Repository, Commit, Diff, DiffStats};
use dc_core::{DCError, DCResult};
use std::path::Path;

/// Local Git analyzer
pub struct GitAnalyzer {
    repo: Repository,
}

impl GitAnalyzer {
    /// Open a local Git repository
    pub fn open<P: AsRef<Path>>(path: P) -> DCResult<Self> {
        let repo = Repository::open(path)
            .map_err(|e| DCError::GitHubApiError(format!("Git error: {}", e)))?;
        Ok(Self { repo })
    }

    /// Get commit by hash
    pub fn get_commit(&self, sha: &str) -> DCResult<CommitInfo> {
        let oid = git2::Oid::from_str(sha)
            .map_err(|e| DCError::GitHubApiError(e.to_string()))?;

        let commit = self.repo.find_commit(oid)
            .map_err(|e| DCError::GitHubApiError(e.to_string()))?;

        let author = commit.author();
        let stats = self.get_commit_stats(&commit)?;

        Ok(CommitInfo {
            sha: sha.to_string(),
            message: commit.message().unwrap_or("").to_string(),
            author_name: author.name().unwrap_or("").to_string(),
            author_email: author.email().unwrap_or("").to_string(),
            timestamp: commit.time().seconds(),
            additions: stats.0,
            deletions: stats.1,
            files_changed: stats.2,
        })
    }

    /// Get diff stats for a commit
    fn get_commit_stats(&self, commit: &Commit) -> DCResult<(u32, u32, u32)> {
        let tree = commit.tree()
            .map_err(|e| DCError::GitHubApiError(e.to_string()))?;

        let parent_tree = commit.parent(0)
            .ok()
            .and_then(|p| p.tree().ok());

        let diff = self.repo.diff_tree_to_tree(
            parent_tree.as_ref(),
            Some(&tree),
            None,
        ).map_err(|e| DCError::GitHubApiError(e.to_string()))?;

        let stats = diff.stats()
            .map_err(|e| DCError::GitHubApiError(e.to_string()))?;

        Ok((
            stats.insertions() as u32,
            stats.deletions() as u32,
            stats.files_changed() as u32,
        ))
    }

    /// Get commits in a range (for PR-like analysis)
    pub fn get_commits_in_range(&self, base: &str, head: &str) -> DCResult<Vec<CommitInfo>> {
        let base_oid = self.repo.revparse_single(base)
            .map_err(|e| DCError::GitHubApiError(e.to_string()))?
            .id();

        let head_oid = self.repo.revparse_single(head)
            .map_err(|e| DCError::GitHubApiError(e.to_string()))?
            .id();

        let mut revwalk = self.repo.revwalk()
            .map_err(|e| DCError::GitHubApiError(e.to_string()))?;

        revwalk.push(head_oid)
            .map_err(|e| DCError::GitHubApiError(e.to_string()))?;

        revwalk.hide(base_oid)
            .map_err(|e| DCError::GitHubApiError(e.to_string()))?;

        let mut commits = Vec::new();
        for oid in revwalk {
            let oid = oid.map_err(|e| DCError::GitHubApiError(e.to_string()))?;
            let commit = self.get_commit(&oid.to_string())?;
            commits.push(commit);
        }

        Ok(commits)
    }

    /// Get total stats for a range of commits
    pub fn get_range_stats(&self, commits: &[CommitInfo]) -> RangeStats {
        let mut stats = RangeStats::default();

        for commit in commits {
            stats.total_additions += commit.additions;
            stats.total_deletions += commit.deletions;
            stats.total_files += commit.files_changed;
            stats.commit_count += 1;

            if let Some(first) = stats.first_commit_time {
                stats.first_commit_time = Some(first.min(commit.timestamp));
            } else {
                stats.first_commit_time = Some(commit.timestamp);
            }

            if let Some(last) = stats.last_commit_time {
                stats.last_commit_time = Some(last.max(commit.timestamp));
            } else {
                stats.last_commit_time = Some(commit.timestamp);
            }
        }

        // Estimate hours from commit timestamps
        if let (Some(first), Some(last)) = (stats.first_commit_time, stats.last_commit_time) {
            let hours = (last - first) as f64 / 3600.0;
            stats.estimated_hours = hours.max(1.0).min(40.0);
        }

        stats
    }
}

/// Commit information
#[derive(Debug, Clone)]
pub struct CommitInfo {
    pub sha: String,
    pub message: String,
    pub author_name: String,
    pub author_email: String,
    pub timestamp: i64,
    pub additions: u32,
    pub deletions: u32,
    pub files_changed: u32,
}

/// Statistics for a range of commits
#[derive(Debug, Default)]
pub struct RangeStats {
    pub commit_count: u32,
    pub total_additions: u32,
    pub total_deletions: u32,
    pub total_files: u32,
    pub first_commit_time: Option<i64>,
    pub last_commit_time: Option<i64>,
    pub estimated_hours: f64,
}
