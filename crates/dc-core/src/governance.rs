//! Governance Module
//!
//! Based on the governance model from ed.databayt.org/en/docs/shared-economy:
//! - RFC process for formula changes
//! - 30-day public comment period
//! - 67% supermajority for approval
//! - Founding team voting power decays 10% annually
//! - No single contributor > 10% voting weight
//! - Emergency pause on 100+ objections

use borsh::{BorshDeserialize, BorshSerialize};
use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc, Duration};

/// Duration of the public comment period (30 days)
pub const COMMENT_PERIOD_DAYS: i64 = 30;

/// Required supermajority percentage (67%)
pub const SUPERMAJORITY_THRESHOLD: f64 = 0.67;

/// Number of objections to trigger emergency pause
pub const EMERGENCY_PAUSE_THRESHOLD: u32 = 100;

/// Maximum voting weight any single contributor can have (10%)
pub const MAX_VOTING_WEIGHT_PERCENT: f64 = 0.10;

/// Annual decay rate for founder voting power (10%)
pub const FOUNDER_ANNUAL_DECAY: f64 = 0.10;

/// Governance proposal types
#[derive(Debug, Clone, Serialize, Deserialize, BorshSerialize, BorshDeserialize)]
pub enum ProposalType {
    /// Change to the point calculation formula
    FormulaChange {
        current_formula: String,
        proposed_formula: String,
        rationale: String,
    },
    /// Change to category weights
    WeightChange {
        category: String,
        current_weight: f64,
        proposed_weight: f64,
    },
    /// Add or modify anti-gaming rule
    AntiGamingRule {
        rule_name: String,
        description: String,
    },
    /// Network parameter change
    ParameterChange {
        parameter: String,
        current_value: String,
        proposed_value: String,
    },
    /// Treasury allocation
    TreasuryAllocation {
        amount_usd: f64,
        recipient: String,
        purpose: String,
    },
    /// Emergency action
    Emergency {
        action: String,
        justification: String,
    },
    /// General RFC
    RFC {
        title: String,
        summary: String,
        full_text_url: String,
    },
}

/// Status of a governance proposal
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, BorshSerialize, BorshDeserialize)]
pub enum ProposalStatus {
    /// Draft, not yet submitted
    Draft,
    /// Open for public comment
    CommentPeriod,
    /// Voting is active
    Voting,
    /// Approved by supermajority
    Approved,
    /// Rejected
    Rejected,
    /// Emergency paused (100+ objections)
    Paused,
    /// Executed/implemented
    Executed,
    /// Cancelled by proposer
    Cancelled,
}

/// A vote on a proposal
#[derive(Debug, Clone, Serialize, Deserialize, BorshSerialize, BorshDeserialize)]
pub struct Vote {
    /// Voter's public key
    pub voter: [u8; 32],
    /// Voting choice
    pub choice: VoteChoice,
    /// Voting power at time of vote
    pub voting_power: u64,
    /// Optional comment
    pub comment: Option<String>,
    /// Timestamp
    pub timestamp: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, BorshSerialize, BorshDeserialize)]
pub enum VoteChoice {
    /// Support the proposal
    For,
    /// Oppose the proposal
    Against,
    /// Abstain (counted for quorum but not approval)
    Abstain,
}

/// A governance proposal
#[derive(Debug, Clone, Serialize, Deserialize, BorshSerialize, BorshDeserialize)]
pub struct Proposal {
    /// Unique identifier
    pub id: [u8; 32],
    /// Proposer's public key
    pub proposer: [u8; 32],
    /// Type of proposal
    pub proposal_type: ProposalType,
    /// Title
    pub title: String,
    /// Summary
    pub summary: String,
    /// Link to full RFC document (if applicable)
    pub rfc_url: Option<String>,
    /// When submitted
    pub submitted_at: i64,
    /// When comment period ends
    pub comment_period_ends: i64,
    /// When voting ends (if in voting phase)
    pub voting_ends: Option<i64>,
    /// Current status
    pub status: ProposalStatus,
    /// All votes cast
    pub votes: Vec<Vote>,
    /// Number of objections (for emergency pause)
    pub objection_count: u32,
    /// Comments/feedback
    pub comments: Vec<ProposalComment>,
}

#[derive(Debug, Clone, Serialize, Deserialize, BorshSerialize, BorshDeserialize)]
pub struct ProposalComment {
    pub author: [u8; 32],
    pub content: String,
    pub timestamp: i64,
    pub is_objection: bool,
}

impl Proposal {
    /// Create a new proposal
    pub fn new(
        proposer: [u8; 32],
        proposal_type: ProposalType,
        title: String,
        summary: String,
    ) -> Self {
        use sha2::{Sha256, Digest};

        let now = Utc::now().timestamp();
        let comment_period_ends = now + (COMMENT_PERIOD_DAYS * 24 * 60 * 60);

        // Generate ID
        let mut hasher = Sha256::new();
        hasher.update(&proposer);
        hasher.update(title.as_bytes());
        hasher.update(now.to_le_bytes());
        let result = hasher.finalize();
        let mut id = [0u8; 32];
        id.copy_from_slice(&result);

        Self {
            id,
            proposer,
            proposal_type,
            title,
            summary,
            rfc_url: None,
            submitted_at: now,
            comment_period_ends,
            voting_ends: None,
            status: ProposalStatus::CommentPeriod,
            votes: Vec::new(),
            objection_count: 0,
            comments: Vec::new(),
        }
    }

    /// Add a comment to the proposal
    pub fn add_comment(&mut self, author: [u8; 32], content: String, is_objection: bool) {
        let comment = ProposalComment {
            author,
            content,
            timestamp: Utc::now().timestamp(),
            is_objection,
        };

        if is_objection {
            self.objection_count += 1;

            // Check for emergency pause
            if self.objection_count >= EMERGENCY_PAUSE_THRESHOLD {
                self.status = ProposalStatus::Paused;
            }
        }

        self.comments.push(comment);
    }

    /// Start voting period (after comment period ends)
    pub fn start_voting(&mut self, voting_duration_days: i64) {
        if self.status != ProposalStatus::CommentPeriod {
            return;
        }

        let now = Utc::now().timestamp();
        if now < self.comment_period_ends {
            return; // Comment period not finished
        }

        self.status = ProposalStatus::Voting;
        self.voting_ends = Some(now + (voting_duration_days * 24 * 60 * 60));
    }

    /// Cast a vote
    pub fn cast_vote(&mut self, voter: [u8; 32], choice: VoteChoice, voting_power: u64, comment: Option<String>) {
        if self.status != ProposalStatus::Voting {
            return;
        }

        // Check if already voted
        if self.votes.iter().any(|v| v.voter == voter) {
            return;
        }

        self.votes.push(Vote {
            voter,
            choice,
            voting_power,
            comment,
            timestamp: Utc::now().timestamp(),
        });
    }

    /// Calculate voting results
    pub fn calculate_results(&self) -> VotingResults {
        let mut total_for = 0u64;
        let mut total_against = 0u64;
        let mut total_abstain = 0u64;

        for vote in &self.votes {
            match vote.choice {
                VoteChoice::For => total_for += vote.voting_power,
                VoteChoice::Against => total_against += vote.voting_power,
                VoteChoice::Abstain => total_abstain += vote.voting_power,
            }
        }

        let total_voted = total_for + total_against;
        let approval_rate = if total_voted > 0 {
            total_for as f64 / total_voted as f64
        } else {
            0.0
        };

        let passed = approval_rate >= SUPERMAJORITY_THRESHOLD;

        VotingResults {
            total_for,
            total_against,
            total_abstain,
            total_voted,
            approval_rate,
            supermajority_threshold: SUPERMAJORITY_THRESHOLD,
            passed,
        }
    }

    /// Finalize the proposal based on voting results
    pub fn finalize(&mut self) {
        if self.status != ProposalStatus::Voting {
            return;
        }

        let now = Utc::now().timestamp();
        if let Some(voting_ends) = self.voting_ends {
            if now < voting_ends {
                return; // Voting not finished
            }
        }

        let results = self.calculate_results();
        self.status = if results.passed {
            ProposalStatus::Approved
        } else {
            ProposalStatus::Rejected
        };
    }
}

/// Results of a vote
#[derive(Debug, Clone)]
pub struct VotingResults {
    pub total_for: u64,
    pub total_against: u64,
    pub total_abstain: u64,
    pub total_voted: u64,
    pub approval_rate: f64,
    pub supermajority_threshold: f64,
    pub passed: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_proposal() -> Proposal {
        Proposal::new(
            [1u8; 32],
            ProposalType::RFC {
                title: "Test RFC".to_string(),
                summary: "Test summary".to_string(),
                full_text_url: "https://example.com/rfc".to_string(),
            },
            "Test Proposal".to_string(),
            "This is a test proposal".to_string(),
        )
    }

    #[test]
    fn test_proposal_creation() {
        let proposal = create_test_proposal();
        assert_eq!(proposal.status, ProposalStatus::CommentPeriod);
        assert!(proposal.comment_period_ends > proposal.submitted_at);
    }

    #[test]
    fn test_emergency_pause() {
        let mut proposal = create_test_proposal();

        // Add 100 objections
        for i in 0..EMERGENCY_PAUSE_THRESHOLD {
            let author = [i as u8; 32];
            proposal.add_comment(author, "Objection".to_string(), true);
        }

        assert_eq!(proposal.status, ProposalStatus::Paused);
        assert_eq!(proposal.objection_count, EMERGENCY_PAUSE_THRESHOLD);
    }

    #[test]
    fn test_supermajority_calculation() {
        let mut proposal = create_test_proposal();
        proposal.status = ProposalStatus::Voting;

        // 70% for (above 67% threshold)
        for i in 0..70 {
            proposal.cast_vote([i as u8; 32], VoteChoice::For, 1, None);
        }
        for i in 70..100 {
            proposal.cast_vote([i as u8; 32], VoteChoice::Against, 1, None);
        }

        let results = proposal.calculate_results();
        assert!(results.passed);
        assert!(results.approval_rate >= SUPERMAJORITY_THRESHOLD);
    }

    #[test]
    fn test_supermajority_failure() {
        let mut proposal = create_test_proposal();
        proposal.status = ProposalStatus::Voting;

        // 60% for (below 67% threshold)
        for i in 0..60 {
            proposal.cast_vote([i as u8; 32], VoteChoice::For, 1, None);
        }
        for i in 60..100 {
            proposal.cast_vote([i as u8; 32], VoteChoice::Against, 1, None);
        }

        let results = proposal.calculate_results();
        assert!(!results.passed);
        assert!(results.approval_rate < SUPERMAJORITY_THRESHOLD);
    }

    #[test]
    fn test_no_duplicate_votes() {
        let mut proposal = create_test_proposal();
        proposal.status = ProposalStatus::Voting;

        let voter = [1u8; 32];
        proposal.cast_vote(voter, VoteChoice::For, 100, None);
        proposal.cast_vote(voter, VoteChoice::Against, 100, None); // Should be ignored

        assert_eq!(proposal.votes.len(), 1);
        assert_eq!(proposal.votes[0].choice, VoteChoice::For);
    }

    #[test]
    fn test_abstain_not_counted_for_approval() {
        let mut proposal = create_test_proposal();
        proposal.status = ProposalStatus::Voting;

        // 50 for, 30 against, 20 abstain
        // Approval rate should be 50/(50+30) = 62.5% (fails supermajority)
        for i in 0..50 {
            proposal.cast_vote([i as u8; 32], VoteChoice::For, 1, None);
        }
        for i in 50..80 {
            proposal.cast_vote([i as u8; 32], VoteChoice::Against, 1, None);
        }
        for i in 80..100 {
            proposal.cast_vote([i as u8; 32], VoteChoice::Abstain, 1, None);
        }

        let results = proposal.calculate_results();
        assert_eq!(results.total_voted, 80); // Abstain not counted
        assert!(!results.passed);
    }
}
