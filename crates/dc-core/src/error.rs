//! Error types for the Distributed Computer

use thiserror::Error;

/// Core error types
#[derive(Debug, Error)]
pub enum DCError {
    // Contribution errors
    #[error("Invalid contribution: {0}")]
    InvalidContribution(String),

    #[error("Contribution not found: {0}")]
    ContributionNotFound(String),

    #[error("Duplicate contribution submission")]
    DuplicateContribution,

    #[error("Contribution validation failed: {0}")]
    ValidationFailed(String),

    // Identity errors
    #[error("Invalid identity: {0}")]
    InvalidIdentity(String),

    #[error("Identity not found")]
    IdentityNotFound,

    #[error("Signature verification failed")]
    SignatureVerificationFailed,

    #[error("Insufficient reputation: required {required}, have {actual}")]
    InsufficientReputation { required: u64, actual: u64 },

    // Governance errors
    #[error("Proposal not found: {0}")]
    ProposalNotFound(String),

    #[error("Invalid proposal state: expected {expected}, got {actual}")]
    InvalidProposalState { expected: String, actual: String },

    #[error("Voting period not active")]
    VotingNotActive,

    #[error("Already voted on this proposal")]
    AlreadyVoted,

    #[error("Insufficient voting power")]
    InsufficientVotingPower,

    #[error("Comment period not ended")]
    CommentPeriodActive,

    // Block/consensus errors
    #[error("Invalid block: {0}")]
    InvalidBlock(String),

    #[error("Block not found at height {0}")]
    BlockNotFound(u64),

    #[error("Invalid parent hash")]
    InvalidParentHash,

    #[error("Block signature invalid")]
    InvalidBlockSignature,

    // Storage errors
    #[error("Storage error: {0}")]
    Storage(String),

    #[error("Serialization error: {0}")]
    Serialization(String),

    // Network errors
    #[error("Network error: {0}")]
    Network(String),

    #[error("Peer not found: {0}")]
    PeerNotFound(String),

    // Anti-gaming errors
    #[error("Account too young: {age_months} months (minimum {required_months})")]
    AccountTooYoung { age_months: u32, required_months: u32 },

    #[error("Velocity limit exceeded: {commits} commits today (max {max})")]
    VelocityExceeded { commits: u32, max: u32 },

    #[error("Peer validation required for high-value contribution")]
    PeerValidationRequired,

    // GitHub oracle errors
    #[error("GitHub API error: {0}")]
    GitHubApiError(String),

    #[error("GitHub account not linked")]
    GitHubNotLinked,

    #[error("GitHub proof verification failed")]
    GitHubProofFailed,
}

/// Result type alias for DC operations
pub type DCResult<T> = Result<T, DCError>;

impl From<std::io::Error> for DCError {
    fn from(err: std::io::Error) -> Self {
        DCError::Storage(err.to_string())
    }
}

impl From<borsh::io::Error> for DCError {
    fn from(err: borsh::io::Error) -> Self {
        DCError::Serialization(err.to_string())
    }
}

impl From<serde_json::Error> for DCError {
    fn from(err: serde_json::Error) -> Self {
        DCError::Serialization(err.to_string())
    }
}
