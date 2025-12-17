//! DC Storage - Persistent storage using RocksDB
//!
//! Stores:
//! - Blockchain state (blocks, transactions)
//! - Contribution records
//! - Identity information
//! - Governance proposals
//! - Resource metrics

pub mod rocks;
pub mod state;

use dc_core::{Block, Contribution, Identity, Proposal, DCError, DCResult};
use borsh::{BorshDeserialize, BorshSerialize};

/// Storage key prefixes for different data types
pub mod prefixes {
    pub const BLOCK: &[u8] = b"blk:";
    pub const BLOCK_HEIGHT: &[u8] = b"blk_h:";
    pub const CONTRIBUTION: &[u8] = b"con:";
    pub const IDENTITY: &[u8] = b"id:";
    pub const PROPOSAL: &[u8] = b"prop:";
    pub const RESOURCE: &[u8] = b"res:";
    pub const STATE: &[u8] = b"state:";
}

/// Storage trait for all DC data
pub trait Storage: Send + Sync {
    // Blocks
    fn get_block(&self, hash: &[u8; 32]) -> DCResult<Option<Block>>;
    fn get_block_by_height(&self, height: u64) -> DCResult<Option<Block>>;
    fn put_block(&self, block: &Block) -> DCResult<()>;
    fn get_latest_block(&self) -> DCResult<Option<Block>>;

    // Contributions
    fn get_contribution(&self, id: &[u8; 32]) -> DCResult<Option<Contribution>>;
    fn put_contribution(&self, contribution: &Contribution) -> DCResult<()>;
    fn get_contributions_by_contributor(&self, contributor: &[u8; 32]) -> DCResult<Vec<Contribution>>;

    // Identities
    fn get_identity(&self, public_key: &[u8; 32]) -> DCResult<Option<Identity>>;
    fn put_identity(&self, identity: &Identity) -> DCResult<()>;

    // Proposals
    fn get_proposal(&self, id: &[u8; 32]) -> DCResult<Option<Proposal>>;
    fn put_proposal(&self, proposal: &Proposal) -> DCResult<()>;
    fn get_active_proposals(&self) -> DCResult<Vec<Proposal>>;

    // State
    fn get_state_root(&self) -> DCResult<[u8; 32]>;
    fn put_state_root(&self, root: [u8; 32]) -> DCResult<()>;
}
