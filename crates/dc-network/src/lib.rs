//! DC Network - P2P Networking Layer
//!
//! Built on libp2p, this crate provides:
//! - Peer discovery via Kademlia DHT
//! - Message propagation via Gossipsub
//! - NAT traversal for home nodes
//! - Resource discovery for distributed computing
//!
//! The network supports heterogeneous devices:
//! - Desktop computers (full nodes, validators)
//! - Laptops (light nodes, occasional compute)
//! - Tablets (storage, light compute)
//! - Mobile phones (micro-contributions, storage)
//!
//! # Example
//!
//! ```no_run
//! use dc_network::{NetworkService, NetworkConfig};
//! use libp2p::identity::Keypair;
//!
//! #[tokio::main]
//! async fn main() {
//!     let keypair = Keypair::generate_ed25519();
//!     let config = NetworkConfig::default();
//!
//!     let (mut service, handle, mut events) = NetworkService::new(keypair, config)
//!         .await
//!         .unwrap();
//!
//!     // Start listening and connecting
//!     service.start().await.unwrap();
//!
//!     // Spawn event handler
//!     tokio::spawn(async move {
//!         while let Some(event) = events.recv().await {
//!             println!("Event: {:?}", event);
//!         }
//!     });
//!
//!     // Run the service
//!     service.run().await;
//! }
//! ```

pub mod behaviour;
pub mod config;
pub mod discovery;
pub mod gossip;
pub mod protocol;
pub mod resources;
pub mod service;
pub mod swarm;

// Re-exports for convenience
pub use behaviour::{DCBehaviour, DCEvent};
pub use config::{default_topics, NetworkConfig};
pub use discovery::{DiscoveryService, NetworkResourceStats, PeerInfo};
pub use gossip::GossipMessage;
pub use service::{NetworkError, NetworkEvent, NetworkHandle, NetworkService};

use libp2p::PeerId;
use serde::{Deserialize, Serialize};

/// Resource types that nodes can contribute
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ResourceType {
    /// CPU compute cycles
    Compute,
    /// GPU compute (for ML/rendering)
    GpuCompute,
    /// Storage space (bytes)
    Storage,
    /// Network bandwidth
    Bandwidth,
}

/// A node's resource capabilities
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NodeResources {
    /// Peer ID (serialized as bytes)
    #[serde(with = "peer_id_serde")]
    pub peer_id: PeerId,
    /// Device type
    pub device_type: DeviceType,
    /// Available compute (relative units)
    pub compute_units: u64,
    /// Available GPU compute (0 if none)
    pub gpu_units: u64,
    /// Available storage in bytes
    pub storage_bytes: u64,
    /// Bandwidth capacity (bytes/sec)
    pub bandwidth_bps: u64,
    /// Current utilization (0.0 - 1.0)
    pub utilization: f64,
    /// Uptime percentage (reliability)
    pub uptime_percent: f64,
}

/// Device type categories for resource scheduling
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DeviceType {
    /// Server/desktop - always on, high resources
    Server,
    /// Desktop computer - high resources, variable availability
    Desktop,
    /// Laptop - medium resources, variable availability
    Laptop,
    /// Tablet - light compute, good storage
    Tablet,
    /// Mobile phone - micro compute, variable connectivity
    Mobile,
}

impl DeviceType {
    /// Expected reliability tier (1-5)
    pub fn reliability_tier(&self) -> u8 {
        match self {
            Self::Server => 5,
            Self::Desktop => 4,
            Self::Laptop => 3,
            Self::Tablet => 2,
            Self::Mobile => 1,
        }
    }

    /// Minimum resource contribution expected
    pub fn min_contribution(&self) -> u64 {
        match self {
            Self::Server => 1000,
            Self::Desktop => 500,
            Self::Laptop => 200,
            Self::Tablet => 50,
            Self::Mobile => 10,
        }
    }
}

/// Topics for gossipsub
pub mod topics {
    /// New contribution claims
    pub const CONTRIBUTIONS: &str = "/dc/contributions/1.0.0";
    /// Contribution validations
    pub const VALIDATIONS: &str = "/dc/validations/1.0.0";
    /// New blocks
    pub const BLOCKS: &str = "/dc/blocks/1.0.0";
    /// Governance proposals
    pub const GOVERNANCE: &str = "/dc/governance/1.0.0";
    /// Resource availability announcements
    pub const RESOURCES: &str = "/dc/resources/1.0.0";
    /// Task distribution
    pub const TASKS: &str = "/dc/tasks/1.0.0";
}

/// Custom serde module for PeerId
mod peer_id_serde {
    use libp2p::PeerId;
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    pub fn serialize<S>(peer_id: &PeerId, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        peer_id.to_base58().serialize(serializer)
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<PeerId, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;
        s.parse().map_err(serde::de::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_device_type_reliability() {
        assert_eq!(DeviceType::Server.reliability_tier(), 5);
        assert_eq!(DeviceType::Desktop.reliability_tier(), 4);
        assert_eq!(DeviceType::Laptop.reliability_tier(), 3);
        assert_eq!(DeviceType::Tablet.reliability_tier(), 2);
        assert_eq!(DeviceType::Mobile.reliability_tier(), 1);
    }

    #[test]
    fn test_device_type_min_contribution() {
        assert_eq!(DeviceType::Server.min_contribution(), 1000);
        assert_eq!(DeviceType::Mobile.min_contribution(), 10);
    }

    #[test]
    fn test_node_resources_serialization() {
        let peer_id = PeerId::random();
        let resources = NodeResources {
            peer_id,
            device_type: DeviceType::Desktop,
            compute_units: 1000,
            gpu_units: 500,
            storage_bytes: 1_000_000_000,
            bandwidth_bps: 100_000_000,
            utilization: 0.5,
            uptime_percent: 0.99,
        };

        let json = serde_json::to_string(&resources).unwrap();
        let deserialized: NodeResources = serde_json::from_str(&json).unwrap();

        assert_eq!(deserialized.peer_id, peer_id);
        assert_eq!(deserialized.device_type, DeviceType::Desktop);
        assert_eq!(deserialized.compute_units, 1000);
    }
}
