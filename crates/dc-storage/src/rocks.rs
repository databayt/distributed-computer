//! RocksDB implementation of Storage trait

use rocksdb::{DB, Options, ColumnFamilyDescriptor};
use dc_core::{Block, Contribution, Identity, Proposal, DCError, DCResult};
use crate::{Storage, prefixes};
use borsh::{BorshDeserialize, BorshSerialize};
use std::path::Path;

/// Column families for RocksDB
const CF_BLOCKS: &str = "blocks";
const CF_CONTRIBUTIONS: &str = "contributions";
const CF_IDENTITIES: &str = "identities";
const CF_PROPOSALS: &str = "proposals";
const CF_STATE: &str = "state";

/// RocksDB-based storage implementation
pub struct RocksStorage {
    db: DB,
}

impl RocksStorage {
    /// Open or create a RocksDB database
    pub fn open<P: AsRef<Path>>(path: P) -> DCResult<Self> {
        let mut opts = Options::default();
        opts.create_if_missing(true);
        opts.create_missing_column_families(true);

        let cfs = vec![
            ColumnFamilyDescriptor::new(CF_BLOCKS, Options::default()),
            ColumnFamilyDescriptor::new(CF_CONTRIBUTIONS, Options::default()),
            ColumnFamilyDescriptor::new(CF_IDENTITIES, Options::default()),
            ColumnFamilyDescriptor::new(CF_PROPOSALS, Options::default()),
            ColumnFamilyDescriptor::new(CF_STATE, Options::default()),
        ];

        let db = DB::open_cf_descriptors(&opts, path, cfs)
            .map_err(|e| DCError::Storage(e.to_string()))?;

        Ok(Self { db })
    }

    /// Create a key with prefix
    fn make_key(prefix: &[u8], key: &[u8]) -> Vec<u8> {
        let mut result = prefix.to_vec();
        result.extend_from_slice(key);
        result
    }
}

impl Storage for RocksStorage {
    fn get_block(&self, hash: &[u8; 32]) -> DCResult<Option<Block>> {
        let cf = self.db.cf_handle(CF_BLOCKS).ok_or(DCError::Storage("CF not found".into()))?;
        let key = Self::make_key(prefixes::BLOCK, hash);

        match self.db.get_cf(&cf, &key) {
            Ok(Some(data)) => {
                let block = Block::try_from_slice(&data)
                    .map_err(|e| DCError::Serialization(e.to_string()))?;
                Ok(Some(block))
            }
            Ok(None) => Ok(None),
            Err(e) => Err(DCError::Storage(e.to_string())),
        }
    }

    fn get_block_by_height(&self, height: u64) -> DCResult<Option<Block>> {
        let cf = self.db.cf_handle(CF_BLOCKS).ok_or(DCError::Storage("CF not found".into()))?;
        let key = Self::make_key(prefixes::BLOCK_HEIGHT, &height.to_le_bytes());

        match self.db.get_cf(&cf, &key) {
            Ok(Some(hash_bytes)) => {
                if hash_bytes.len() == 32 {
                    let mut hash = [0u8; 32];
                    hash.copy_from_slice(&hash_bytes);
                    self.get_block(&hash)
                } else {
                    Ok(None)
                }
            }
            Ok(None) => Ok(None),
            Err(e) => Err(DCError::Storage(e.to_string())),
        }
    }

    fn put_block(&self, block: &Block) -> DCResult<()> {
        let cf = self.db.cf_handle(CF_BLOCKS).ok_or(DCError::Storage("CF not found".into()))?;

        let hash = block.hash();
        let key = Self::make_key(prefixes::BLOCK, &hash);
        let data = borsh::to_vec(block).map_err(|e| DCError::Serialization(e.to_string()))?;

        self.db.put_cf(&cf, &key, &data)
            .map_err(|e| DCError::Storage(e.to_string()))?;

        // Also index by height
        let height_key = Self::make_key(prefixes::BLOCK_HEIGHT, &block.height.to_le_bytes());
        self.db.put_cf(&cf, &height_key, &hash)
            .map_err(|e| DCError::Storage(e.to_string()))?;

        Ok(())
    }

    fn get_latest_block(&self) -> DCResult<Option<Block>> {
        let cf = self.db.cf_handle(CF_STATE).ok_or(DCError::Storage("CF not found".into()))?;

        match self.db.get_cf(&cf, b"latest_block_height") {
            Ok(Some(height_bytes)) => {
                if height_bytes.len() == 8 {
                    let height = u64::from_le_bytes(height_bytes.try_into().unwrap());
                    self.get_block_by_height(height)
                } else {
                    Ok(None)
                }
            }
            Ok(None) => Ok(None),
            Err(e) => Err(DCError::Storage(e.to_string())),
        }
    }

    fn get_contribution(&self, id: &[u8; 32]) -> DCResult<Option<Contribution>> {
        let cf = self.db.cf_handle(CF_CONTRIBUTIONS).ok_or(DCError::Storage("CF not found".into()))?;
        let key = Self::make_key(prefixes::CONTRIBUTION, id);

        match self.db.get_cf(&cf, &key) {
            Ok(Some(data)) => {
                let contribution = Contribution::try_from_slice(&data)
                    .map_err(|e| DCError::Serialization(e.to_string()))?;
                Ok(Some(contribution))
            }
            Ok(None) => Ok(None),
            Err(e) => Err(DCError::Storage(e.to_string())),
        }
    }

    fn put_contribution(&self, contribution: &Contribution) -> DCResult<()> {
        let cf = self.db.cf_handle(CF_CONTRIBUTIONS).ok_or(DCError::Storage("CF not found".into()))?;
        let key = Self::make_key(prefixes::CONTRIBUTION, &contribution.id);
        let data = borsh::to_vec(contribution).map_err(|e| DCError::Serialization(e.to_string()))?;

        self.db.put_cf(&cf, &key, &data)
            .map_err(|e| DCError::Storage(e.to_string()))?;

        // Also index by contributor
        let contributor_key = Self::make_key(
            b"con_by:",
            &[&contribution.contributor[..], &contribution.id[..]].concat(),
        );
        self.db.put_cf(&cf, &contributor_key, &contribution.id)
            .map_err(|e| DCError::Storage(e.to_string()))?;

        Ok(())
    }

    fn get_contributions_by_contributor(&self, contributor: &[u8; 32]) -> DCResult<Vec<Contribution>> {
        let cf = self.db.cf_handle(CF_CONTRIBUTIONS).ok_or(DCError::Storage("CF not found".into()))?;
        let prefix = Self::make_key(b"con_by:", contributor);

        let mut contributions = Vec::new();
        let iter = self.db.prefix_iterator_cf(&cf, &prefix);

        for item in iter {
            match item {
                Ok((key, value)) => {
                    if !key.starts_with(&prefix) {
                        break;
                    }
                    if value.len() == 32 {
                        let mut id = [0u8; 32];
                        id.copy_from_slice(&value);
                        if let Some(contribution) = self.get_contribution(&id)? {
                            contributions.push(contribution);
                        }
                    }
                }
                Err(e) => return Err(DCError::Storage(e.to_string())),
            }
        }

        Ok(contributions)
    }

    fn get_identity(&self, public_key: &[u8; 32]) -> DCResult<Option<Identity>> {
        let cf = self.db.cf_handle(CF_IDENTITIES).ok_or(DCError::Storage("CF not found".into()))?;
        let key = Self::make_key(prefixes::IDENTITY, public_key);

        match self.db.get_cf(&cf, &key) {
            Ok(Some(data)) => {
                let identity = Identity::try_from_slice(&data)
                    .map_err(|e| DCError::Serialization(e.to_string()))?;
                Ok(Some(identity))
            }
            Ok(None) => Ok(None),
            Err(e) => Err(DCError::Storage(e.to_string())),
        }
    }

    fn put_identity(&self, identity: &Identity) -> DCResult<()> {
        let cf = self.db.cf_handle(CF_IDENTITIES).ok_or(DCError::Storage("CF not found".into()))?;
        let key = Self::make_key(prefixes::IDENTITY, &identity.public_key);
        let data = borsh::to_vec(identity).map_err(|e| DCError::Serialization(e.to_string()))?;

        self.db.put_cf(&cf, &key, &data)
            .map_err(|e| DCError::Storage(e.to_string()))
    }

    fn get_proposal(&self, id: &[u8; 32]) -> DCResult<Option<Proposal>> {
        let cf = self.db.cf_handle(CF_PROPOSALS).ok_or(DCError::Storage("CF not found".into()))?;
        let key = Self::make_key(prefixes::PROPOSAL, id);

        match self.db.get_cf(&cf, &key) {
            Ok(Some(data)) => {
                let proposal = Proposal::try_from_slice(&data)
                    .map_err(|e| DCError::Serialization(e.to_string()))?;
                Ok(Some(proposal))
            }
            Ok(None) => Ok(None),
            Err(e) => Err(DCError::Storage(e.to_string())),
        }
    }

    fn put_proposal(&self, proposal: &Proposal) -> DCResult<()> {
        let cf = self.db.cf_handle(CF_PROPOSALS).ok_or(DCError::Storage("CF not found".into()))?;
        let key = Self::make_key(prefixes::PROPOSAL, &proposal.id);
        let data = borsh::to_vec(proposal).map_err(|e| DCError::Serialization(e.to_string()))?;

        self.db.put_cf(&cf, &key, &data)
            .map_err(|e| DCError::Storage(e.to_string()))
    }

    fn get_active_proposals(&self) -> DCResult<Vec<Proposal>> {
        // TODO: Implement proper active proposals index
        Ok(Vec::new())
    }

    fn get_state_root(&self) -> DCResult<[u8; 32]> {
        let cf = self.db.cf_handle(CF_STATE).ok_or(DCError::Storage("CF not found".into()))?;

        match self.db.get_cf(&cf, b"state_root") {
            Ok(Some(data)) if data.len() == 32 => {
                let mut root = [0u8; 32];
                root.copy_from_slice(&data);
                Ok(root)
            }
            Ok(_) => Ok([0u8; 32]),
            Err(e) => Err(DCError::Storage(e.to_string())),
        }
    }

    fn put_state_root(&self, root: [u8; 32]) -> DCResult<()> {
        let cf = self.db.cf_handle(CF_STATE).ok_or(DCError::Storage("CF not found".into()))?;

        self.db.put_cf(&cf, b"state_root", &root)
            .map_err(|e| DCError::Storage(e.to_string()))
    }
}
