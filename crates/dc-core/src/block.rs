//! Block structure for the contribution ledger
//!
//! Each block contains:
//! - Verified contributions
//! - Governance actions
//! - Point allocations
//!
//! The block structure is designed to be Git-like for transparency,
//! with each block hash chaining to the previous block.

use borsh::{BorshDeserialize, BorshSerialize};
use serde::{Deserialize, Serialize};
use sha2::{Sha256, Digest};
use crate::{Contribution, Proposal, Vote};

/// Current block version
pub const BLOCK_VERSION: u32 = 1;

/// A block in the contribution ledger
#[derive(Debug, Clone, Serialize, Deserialize, BorshSerialize, BorshDeserialize)]
pub struct Block {
    /// Block version
    pub version: u32,
    /// Block height (0 = genesis)
    pub height: u64,
    /// Hash of the previous block
    pub parent_hash: [u8; 32],
    /// Merkle root of all transactions
    pub transactions_root: [u8; 32],
    /// Merkle root of state after applying this block
    pub state_root: [u8; 32],
    /// Block timestamp (Unix timestamp)
    pub timestamp: i64,
    /// Block producer's public key
    pub producer: [u8; 32],
    /// Block signature
    pub signature: [u8; 64],
    /// Transactions in this block
    pub transactions: Vec<Transaction>,
}

impl Block {
    /// Create a new block
    pub fn new(
        height: u64,
        parent_hash: [u8; 32],
        producer: [u8; 32],
        transactions: Vec<Transaction>,
    ) -> Self {
        let timestamp = chrono::Utc::now().timestamp();
        let transactions_root = Self::calculate_transactions_root(&transactions);

        Self {
            version: BLOCK_VERSION,
            height,
            parent_hash,
            transactions_root,
            state_root: [0u8; 32], // Calculated after state application
            timestamp,
            producer,
            signature: [0u8; 64], // Set by sign()
            transactions,
        }
    }

    /// Create the genesis block
    pub fn genesis() -> Self {
        Self {
            version: BLOCK_VERSION,
            height: 0,
            parent_hash: [0u8; 32],
            transactions_root: [0u8; 32],
            state_root: [0u8; 32],
            timestamp: 0, // Genesis has timestamp 0
            producer: [0u8; 32],
            signature: [0u8; 64],
            transactions: Vec::new(),
        }
    }

    /// Calculate the block hash
    pub fn hash(&self) -> [u8; 32] {
        let mut hasher = Sha256::new();
        hasher.update(self.version.to_le_bytes());
        hasher.update(self.height.to_le_bytes());
        hasher.update(&self.parent_hash);
        hasher.update(&self.transactions_root);
        hasher.update(&self.state_root);
        hasher.update(self.timestamp.to_le_bytes());
        hasher.update(&self.producer);

        let result = hasher.finalize();
        let mut hash = [0u8; 32];
        hash.copy_from_slice(&result);
        hash
    }

    /// Calculate merkle root of transactions
    fn calculate_transactions_root(transactions: &[Transaction]) -> [u8; 32] {
        if transactions.is_empty() {
            return [0u8; 32];
        }

        let hashes: Vec<[u8; 32]> = transactions.iter().map(|tx| tx.hash()).collect();
        Self::merkle_root(&hashes)
    }

    /// Calculate merkle root from leaf hashes
    fn merkle_root(hashes: &[[u8; 32]]) -> [u8; 32] {
        if hashes.is_empty() {
            return [0u8; 32];
        }
        if hashes.len() == 1 {
            return hashes[0];
        }

        let mut next_level = Vec::new();
        for chunk in hashes.chunks(2) {
            let mut hasher = Sha256::new();
            hasher.update(&chunk[0]);
            if chunk.len() > 1 {
                hasher.update(&chunk[1]);
            } else {
                hasher.update(&chunk[0]); // Duplicate if odd
            }
            let result = hasher.finalize();
            let mut hash = [0u8; 32];
            hash.copy_from_slice(&result);
            next_level.push(hash);
        }

        Self::merkle_root(&next_level)
    }

    /// Sign the block
    pub fn sign(&mut self, signing_key: &crate::ContributorKeypair) {
        let hash = self.hash();
        self.signature = signing_key.sign(&hash);
    }

    /// Verify the block signature
    pub fn verify_signature(&self) -> bool {
        let hash = self.hash();
        crate::ContributorKeypair::verify(&self.producer, &hash, &self.signature)
    }
}

/// Transaction types in a block
#[derive(Debug, Clone, Serialize, Deserialize, BorshSerialize, BorshDeserialize)]
pub enum Transaction {
    /// Submit a new contribution claim
    SubmitContribution(ContributionTransaction),
    /// Validate a contribution
    ValidateContribution(ValidationTransaction),
    /// Governance: Submit proposal
    SubmitProposal(ProposalTransaction),
    /// Governance: Cast vote
    CastVote(VoteTransaction),
    /// Governance: Execute approved proposal
    ExecuteProposal(ExecuteTransaction),
    /// Register new identity
    RegisterIdentity(IdentityTransaction),
    /// Link GitHub account
    LinkGitHub(GitHubLinkTransaction),
    /// Point transfer (rare, for corrections)
    TransferPoints(TransferTransaction),
}

impl Transaction {
    /// Calculate transaction hash
    pub fn hash(&self) -> [u8; 32] {
        let bytes = borsh::to_vec(self).unwrap_or_default();
        let mut hasher = Sha256::new();
        hasher.update(&bytes);
        let result = hasher.finalize();
        let mut hash = [0u8; 32];
        hash.copy_from_slice(&result);
        hash
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, BorshSerialize, BorshDeserialize)]
pub struct ContributionTransaction {
    pub contribution: Contribution,
    pub signature: [u8; 64],
}

#[derive(Debug, Clone, Serialize, Deserialize, BorshSerialize, BorshDeserialize)]
pub struct ValidationTransaction {
    pub contribution_id: [u8; 32],
    pub validator: [u8; 32],
    pub approved: bool,
    pub comment: Option<String>,
    pub signature: [u8; 64],
}

#[derive(Debug, Clone, Serialize, Deserialize, BorshSerialize, BorshDeserialize)]
pub struct ProposalTransaction {
    pub proposal: Proposal,
    pub signature: [u8; 64],
}

#[derive(Debug, Clone, Serialize, Deserialize, BorshSerialize, BorshDeserialize)]
pub struct VoteTransaction {
    pub proposal_id: [u8; 32],
    pub vote: Vote,
    pub signature: [u8; 64],
}

#[derive(Debug, Clone, Serialize, Deserialize, BorshSerialize, BorshDeserialize)]
pub struct ExecuteTransaction {
    pub proposal_id: [u8; 32],
    pub executor: [u8; 32],
    pub signature: [u8; 64],
}

#[derive(Debug, Clone, Serialize, Deserialize, BorshSerialize, BorshDeserialize)]
pub struct IdentityTransaction {
    pub public_key: [u8; 32],
    pub display_name: Option<String>,
    pub signature: [u8; 64],
}

#[derive(Debug, Clone, Serialize, Deserialize, BorshSerialize, BorshDeserialize)]
pub struct GitHubLinkTransaction {
    pub public_key: [u8; 32],
    pub github_username: String,
    /// Proof of GitHub account ownership (signed message)
    pub github_proof: String,
    pub signature: [u8; 64],
}

#[derive(Debug, Clone, Serialize, Deserialize, BorshSerialize, BorshDeserialize)]
pub struct TransferTransaction {
    pub from: [u8; 32],
    pub to: [u8; 32],
    pub amount: u64,
    pub reason: String,
    pub signature: [u8; 64],
}

/// Block header for light clients
#[derive(Debug, Clone, Serialize, Deserialize, BorshSerialize, BorshDeserialize)]
pub struct BlockHeader {
    pub version: u32,
    pub height: u64,
    pub parent_hash: [u8; 32],
    pub transactions_root: [u8; 32],
    pub state_root: [u8; 32],
    pub timestamp: i64,
    pub producer: [u8; 32],
    pub signature: [u8; 64],
}

impl From<&Block> for BlockHeader {
    fn from(block: &Block) -> Self {
        Self {
            version: block.version,
            height: block.height,
            parent_hash: block.parent_hash,
            transactions_root: block.transactions_root,
            state_root: block.state_root,
            timestamp: block.timestamp,
            producer: block.producer,
            signature: block.signature,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_genesis_block() {
        let genesis = Block::genesis();
        assert_eq!(genesis.height, 0);
        assert_eq!(genesis.parent_hash, [0u8; 32]);
        assert_eq!(genesis.timestamp, 0);
    }

    #[test]
    fn test_block_hash_deterministic() {
        let block = Block::new(1, [1u8; 32], [2u8; 32], Vec::new());
        let hash1 = block.hash();
        let hash2 = block.hash();
        assert_eq!(hash1, hash2);
    }

    #[test]
    fn test_different_blocks_different_hashes() {
        let block1 = Block::new(1, [1u8; 32], [2u8; 32], Vec::new());
        let block2 = Block::new(2, [1u8; 32], [2u8; 32], Vec::new());
        assert_ne!(block1.hash(), block2.hash());
    }

    #[test]
    fn test_empty_merkle_root() {
        let root = Block::merkle_root(&[]);
        assert_eq!(root, [0u8; 32]);
    }

    #[test]
    fn test_single_merkle_root() {
        let leaf = [1u8; 32];
        let root = Block::merkle_root(&[leaf]);
        assert_eq!(root, leaf);
    }

    #[test]
    fn test_merkle_root_pair() {
        let leaves = [[1u8; 32], [2u8; 32]];
        let root = Block::merkle_root(&leaves);

        // Manual calculation
        let mut hasher = Sha256::new();
        hasher.update(&leaves[0]);
        hasher.update(&leaves[1]);
        let expected = hasher.finalize();
        let mut expected_hash = [0u8; 32];
        expected_hash.copy_from_slice(&expected);

        assert_eq!(root, expected_hash);
    }
}
