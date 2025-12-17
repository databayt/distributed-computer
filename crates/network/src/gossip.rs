//! Gossip protocol for message propagation
//!
//! Uses libp2p Gossipsub for efficient message broadcast:
//! - Contribution claims
//! - Validation results
//! - New blocks
//! - Governance updates
//! - Resource availability

use libp2p::gossipsub::{self, IdentTopic};
use serde::{Deserialize, Serialize};

/// Message types for gossip protocol
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum GossipMessage {
    /// New contribution submitted
    NewContribution {
        contribution_id: [u8; 32],
        contributor: [u8; 32],
        category: String,
        base_points: u32,
    },
    /// Contribution validated
    ContributionValidated {
        contribution_id: [u8; 32],
        validator: [u8; 32],
        approved: bool,
    },
    /// New block produced
    NewBlock {
        block_hash: [u8; 32],
        height: u64,
        producer: [u8; 32],
        transaction_count: usize,
    },
    /// Governance proposal
    NewProposal {
        proposal_id: [u8; 32],
        proposer: [u8; 32],
        title: String,
    },
    /// Vote cast
    VoteCast {
        proposal_id: [u8; 32],
        voter: [u8; 32],
        choice: String,
        voting_power: u64,
    },
    /// Resource availability update
    ResourceUpdate {
        peer_id: Vec<u8>,
        compute_available: u64,
        storage_available: u64,
        utilization: f64,
    },
    /// Task announcement (for distributed computing)
    TaskAnnouncement {
        task_id: [u8; 32],
        task_type: String,
        compute_required: u64,
        reward_points: u32,
    },
    /// Task result
    TaskResult {
        task_id: [u8; 32],
        executor: [u8; 32],
        success: bool,
        result_hash: [u8; 32],
    },
}

/// Create topic for a message type
pub fn topic_for_message(msg: &GossipMessage) -> IdentTopic {
    let topic_name = match msg {
        GossipMessage::NewContribution { .. } | GossipMessage::ContributionValidated { .. } => {
            crate::topics::CONTRIBUTIONS
        }
        GossipMessage::NewBlock { .. } => crate::topics::BLOCKS,
        GossipMessage::NewProposal { .. } | GossipMessage::VoteCast { .. } => {
            crate::topics::GOVERNANCE
        }
        GossipMessage::ResourceUpdate { .. } => crate::topics::RESOURCES,
        GossipMessage::TaskAnnouncement { .. } | GossipMessage::TaskResult { .. } => {
            crate::topics::TASKS
        }
    };
    IdentTopic::new(topic_name)
}
