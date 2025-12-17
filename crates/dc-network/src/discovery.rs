//! Peer and Resource Discovery
//!
//! Uses Kademlia DHT for:
//! - Finding peers by ID
//! - Discovering nodes with available resources
//! - Locating stored data

use libp2p::PeerId;
use crate::{NodeResources, ResourceType};

/// Discovery service for peers and resources
pub struct DiscoveryService {
    /// Our peer ID
    local_peer_id: PeerId,
    /// Known resource providers
    resource_providers: Vec<NodeResources>,
}

impl DiscoveryService {
    pub fn new(local_peer_id: PeerId) -> Self {
        Self {
            local_peer_id,
            resource_providers: Vec::new(),
        }
    }

    /// Find nodes with available compute resources
    pub fn find_compute_nodes(&self, min_units: u64) -> Vec<&NodeResources> {
        self.resource_providers
            .iter()
            .filter(|n| n.compute_units >= min_units && n.utilization < 0.9)
            .collect()
    }

    /// Find nodes with available storage
    pub fn find_storage_nodes(&self, min_bytes: u64) -> Vec<&NodeResources> {
        self.resource_providers
            .iter()
            .filter(|n| n.storage_bytes >= min_bytes)
            .collect()
    }

    /// Find most reliable nodes for critical tasks
    pub fn find_reliable_nodes(&self, min_uptime: f64) -> Vec<&NodeResources> {
        self.resource_providers
            .iter()
            .filter(|n| n.uptime_percent >= min_uptime)
            .collect()
    }

    /// Register a resource provider
    pub fn register_provider(&mut self, resources: NodeResources) {
        // Update if exists, otherwise add
        if let Some(existing) = self.resource_providers
            .iter_mut()
            .find(|n| n.peer_id == resources.peer_id)
        {
            *existing = resources;
        } else {
            self.resource_providers.push(resources);
        }
    }

    /// Remove a provider (disconnected or unavailable)
    pub fn remove_provider(&mut self, peer_id: &PeerId) {
        self.resource_providers.retain(|n| &n.peer_id != peer_id);
    }

    /// Get total network resources
    pub fn total_network_resources(&self) -> NetworkResources {
        let mut total = NetworkResources::default();
        for node in &self.resource_providers {
            total.total_compute += node.compute_units;
            total.total_gpu += node.gpu_units;
            total.total_storage += node.storage_bytes;
            total.total_bandwidth += node.bandwidth_bps;
            total.node_count += 1;
        }
        total
    }
}

/// Aggregate network resource statistics
#[derive(Debug, Default)]
pub struct NetworkResources {
    pub node_count: usize,
    pub total_compute: u64,
    pub total_gpu: u64,
    pub total_storage: u64,
    pub total_bandwidth: u64,
}
