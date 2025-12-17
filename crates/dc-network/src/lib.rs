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

pub mod discovery;
pub mod gossip;
pub mod protocol;
pub mod resources;

use libp2p::{
    kad, gossipsub, noise, tcp, yamux, identify, mdns, ping, relay,
    swarm::NetworkBehaviour,
    PeerId,
};

/// Network behavior combining all protocols
#[derive(NetworkBehaviour)]
pub struct DCBehaviour {
    /// Kademlia DHT for peer and resource discovery
    pub kademlia: kad::Behaviour<kad::store::MemoryStore>,
    /// Gossipsub for message propagation
    pub gossipsub: gossipsub::Behaviour,
    /// Identify protocol for peer information
    pub identify: identify::Behaviour,
    /// mDNS for local network discovery
    pub mdns: mdns::tokio::Behaviour,
    /// Ping for connection health
    pub ping: ping::Behaviour,
    /// Relay for NAT traversal
    pub relay_client: relay::client::Behaviour,
}

/// Resource types that nodes can contribute
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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
#[derive(Debug, Clone)]
pub struct NodeResources {
    /// Peer ID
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
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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
    /// Expected reliability tier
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
