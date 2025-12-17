//! Peer and Resource Discovery
//!
//! Uses Kademlia DHT for:
//! - Finding peers by ID
//! - Discovering nodes with available resources
//! - Storing and retrieving network-wide records
//!
//! Integrates with mDNS for local network discovery.

use crate::{DeviceType, NodeResources};
use libp2p::{
    kad::{self, Quorum, Record, RecordKey},
    Multiaddr, PeerId,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::{Duration, Instant};
use tracing::{debug, info, warn};

/// DHT key prefixes for different record types
pub mod keys {
    pub const PEER_INFO: &[u8] = b"/dc/peer/";
    pub const RESOURCE: &[u8] = b"/dc/resource/";
    pub const CONTENT: &[u8] = b"/dc/content/";
}

/// Peer information stored in DHT
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PeerInfo {
    /// Peer's public addresses
    pub addresses: Vec<String>,
    /// Device type
    pub device_type: DeviceType,
    /// Protocol version
    pub protocol_version: String,
    /// Agent version
    pub agent_version: String,
    /// When this info was last updated
    pub last_updated: i64,
}

/// Discovery service for peers and resources
pub struct DiscoveryService {
    /// Our peer ID
    local_peer_id: PeerId,
    /// Known peers and their info
    known_peers: HashMap<PeerId, PeerInfo>,
    /// Known resource providers
    resource_providers: HashMap<PeerId, NodeResources>,
    /// Pending DHT queries
    pending_queries: HashMap<kad::QueryId, QueryContext>,
    /// Cache expiry duration
    cache_ttl: Duration,
}

/// Context for a pending DHT query
#[derive(Debug)]
pub struct QueryContext {
    pub query_type: QueryType,
    pub started_at: Instant,
}

#[derive(Debug)]
pub enum QueryType {
    FindPeer(PeerId),
    GetPeerInfo(PeerId),
    GetResource(PeerId),
    Bootstrap,
    PutRecord,
}

impl DiscoveryService {
    /// Create a new discovery service
    pub fn new(local_peer_id: PeerId) -> Self {
        Self {
            local_peer_id,
            known_peers: HashMap::new(),
            resource_providers: HashMap::new(),
            pending_queries: HashMap::new(),
            cache_ttl: Duration::from_secs(300), // 5 minutes
        }
    }

    /// Record a pending query
    pub fn register_query(&mut self, query_id: kad::QueryId, query_type: QueryType) {
        self.pending_queries.insert(
            query_id,
            QueryContext {
                query_type,
                started_at: Instant::now(),
            },
        );
    }

    /// Handle completed query
    pub fn handle_query_complete(&mut self, query_id: kad::QueryId) -> Option<QueryContext> {
        self.pending_queries.remove(&query_id)
    }

    /// Create a DHT key for peer info
    pub fn peer_info_key(peer_id: &PeerId) -> RecordKey {
        let mut key = keys::PEER_INFO.to_vec();
        key.extend_from_slice(peer_id.to_bytes().as_slice());
        RecordKey::new(&key)
    }

    /// Create a DHT key for resource info
    pub fn resource_key(peer_id: &PeerId) -> RecordKey {
        let mut key = keys::RESOURCE.to_vec();
        key.extend_from_slice(peer_id.to_bytes().as_slice());
        RecordKey::new(&key)
    }

    /// Create a record for our peer info
    pub fn create_peer_info_record(&self, info: &PeerInfo) -> Result<Record, serde_json::Error> {
        let key = Self::peer_info_key(&self.local_peer_id);
        let value = serde_json::to_vec(info)?;
        Ok(Record {
            key,
            value,
            publisher: Some(self.local_peer_id),
            expires: None, // DHT handles TTL
        })
    }

    /// Create a record for our resources
    pub fn create_resource_record(
        &self,
        resources: &NodeResources,
    ) -> Result<Record, serde_json::Error> {
        let key = Self::resource_key(&self.local_peer_id);
        let value = serde_json::to_vec(resources)?;
        Ok(Record {
            key,
            value,
            publisher: Some(self.local_peer_id),
            expires: None,
        })
    }

    /// Parse peer info from a DHT record
    pub fn parse_peer_info(record: &Record) -> Result<PeerInfo, serde_json::Error> {
        serde_json::from_slice(&record.value)
    }

    /// Parse resource info from a DHT record
    pub fn parse_resource_info(record: &Record) -> Result<NodeResources, serde_json::Error> {
        serde_json::from_slice(&record.value)
    }

    /// Handle a discovered peer (from mDNS or identify)
    pub fn handle_peer_discovered(&mut self, peer_id: PeerId, addrs: Vec<Multiaddr>) {
        let info = PeerInfo {
            addresses: addrs.iter().map(|a| a.to_string()).collect(),
            device_type: DeviceType::Desktop, // Will be updated from identify
            protocol_version: String::new(),
            agent_version: String::new(),
            last_updated: chrono::Utc::now().timestamp(),
        };

        self.known_peers.insert(peer_id, info);
        info!(peer = %peer_id, "Discovered new peer");
    }

    /// Update peer info from identify protocol
    pub fn handle_identify(&mut self, peer_id: PeerId, info: libp2p::identify::Info) {
        if let Some(peer_info) = self.known_peers.get_mut(&peer_id) {
            peer_info.protocol_version = info.protocol_version;
            peer_info.agent_version = info.agent_version;
            peer_info.addresses = info.listen_addrs.iter().map(|a| a.to_string()).collect();
            peer_info.last_updated = chrono::Utc::now().timestamp();
            debug!(peer = %peer_id, "Updated peer info from identify");
        } else {
            let peer_info = PeerInfo {
                addresses: info.listen_addrs.iter().map(|a| a.to_string()).collect(),
                device_type: DeviceType::Desktop,
                protocol_version: info.protocol_version,
                agent_version: info.agent_version,
                last_updated: chrono::Utc::now().timestamp(),
            };
            self.known_peers.insert(peer_id, peer_info);
        }
    }

    /// Handle peer disconnection
    pub fn handle_peer_disconnected(&mut self, peer_id: &PeerId) {
        self.known_peers.remove(peer_id);
        self.resource_providers.remove(peer_id);
        debug!(peer = %peer_id, "Peer disconnected");
    }

    /// Register a resource provider
    pub fn register_provider(&mut self, resources: NodeResources) {
        let peer_id = resources.peer_id;
        self.resource_providers.insert(peer_id, resources);
        debug!(peer = %peer_id, "Registered resource provider");
    }

    /// Remove a resource provider
    pub fn remove_provider(&mut self, peer_id: &PeerId) {
        self.resource_providers.remove(peer_id);
    }

    /// Find nodes with available compute resources
    pub fn find_compute_nodes(&self, min_units: u64) -> Vec<&NodeResources> {
        self.resource_providers
            .values()
            .filter(|n| n.compute_units >= min_units && n.utilization < 0.9)
            .collect()
    }

    /// Find nodes with available storage
    pub fn find_storage_nodes(&self, min_bytes: u64) -> Vec<&NodeResources> {
        self.resource_providers
            .values()
            .filter(|n| n.storage_bytes >= min_bytes)
            .collect()
    }

    /// Find most reliable nodes for critical tasks
    pub fn find_reliable_nodes(&self, min_uptime: f64) -> Vec<&NodeResources> {
        self.resource_providers
            .values()
            .filter(|n| n.uptime_percent >= min_uptime)
            .collect()
    }

    /// Get total network resources
    pub fn total_network_resources(&self) -> NetworkResourceStats {
        let mut stats = NetworkResourceStats::default();
        for node in self.resource_providers.values() {
            stats.total_compute += node.compute_units;
            stats.total_gpu += node.gpu_units;
            stats.total_storage += node.storage_bytes;
            stats.total_bandwidth += node.bandwidth_bps;
            stats.node_count += 1;
        }
        stats
    }

    /// Get all known peers
    pub fn known_peers(&self) -> &HashMap<PeerId, PeerInfo> {
        &self.known_peers
    }

    /// Get peer count
    pub fn peer_count(&self) -> usize {
        self.known_peers.len()
    }

    /// Get resource provider count
    pub fn provider_count(&self) -> usize {
        self.resource_providers.len()
    }
}

/// Aggregate network resource statistics
#[derive(Debug, Default, Clone)]
pub struct NetworkResourceStats {
    pub node_count: usize,
    pub total_compute: u64,
    pub total_gpu: u64,
    pub total_storage: u64,
    pub total_bandwidth: u64,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_peer_id() -> PeerId {
        PeerId::random()
    }

    #[test]
    fn test_discovery_service_new() {
        let peer_id = create_test_peer_id();
        let service = DiscoveryService::new(peer_id);
        assert_eq!(service.peer_count(), 0);
        assert_eq!(service.provider_count(), 0);
    }

    #[test]
    fn test_peer_discovered() {
        let local_peer = create_test_peer_id();
        let mut service = DiscoveryService::new(local_peer);

        let remote_peer = create_test_peer_id();
        let addr: Multiaddr = "/ip4/127.0.0.1/tcp/30333".parse().unwrap();

        service.handle_peer_discovered(remote_peer, vec![addr]);
        assert_eq!(service.peer_count(), 1);
        assert!(service.known_peers.contains_key(&remote_peer));
    }

    #[test]
    fn test_peer_info_key() {
        let peer_id = create_test_peer_id();
        let key = DiscoveryService::peer_info_key(&peer_id);
        assert!(key.as_ref().starts_with(keys::PEER_INFO));
    }

    #[test]
    fn test_resource_providers() {
        let local_peer = create_test_peer_id();
        let mut service = DiscoveryService::new(local_peer);

        let provider_peer = create_test_peer_id();
        let resources = NodeResources {
            peer_id: provider_peer,
            device_type: DeviceType::Desktop,
            compute_units: 1000,
            gpu_units: 0,
            storage_bytes: 100_000_000_000,
            bandwidth_bps: 100_000_000,
            utilization: 0.5,
            uptime_percent: 0.99,
        };

        service.register_provider(resources);
        assert_eq!(service.provider_count(), 1);

        let compute_nodes = service.find_compute_nodes(500);
        assert_eq!(compute_nodes.len(), 1);

        let stats = service.total_network_resources();
        assert_eq!(stats.node_count, 1);
        assert_eq!(stats.total_compute, 1000);
    }
}
