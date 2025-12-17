//! Network Configuration
//!
//! Configuration options for the P2P network layer.

use serde::{Deserialize, Serialize};

/// Network configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkConfig {
    /// TCP port to listen on
    pub listen_port: u16,
    /// Bootstrap peer addresses (multiaddr format)
    pub bootstrap_peers: Vec<String>,
    /// Enable IPv6
    pub enable_ipv6: bool,
    /// Enable mDNS for local network discovery
    pub enable_mdns: bool,
    /// Enable relay for NAT traversal
    pub enable_relay: bool,
    /// Known relay server addresses
    pub relay_servers: Vec<String>,
    /// Maximum number of peers to connect to
    pub max_peers: usize,
    /// Node identifier (optional, for logging)
    pub node_name: Option<String>,
}

impl Default for NetworkConfig {
    fn default() -> Self {
        Self {
            listen_port: 30333,
            bootstrap_peers: vec![],
            enable_ipv6: true,
            enable_mdns: true,
            enable_relay: true,
            relay_servers: vec![],
            max_peers: 50,
            node_name: None,
        }
    }
}

impl NetworkConfig {
    /// Create a new config with custom port
    pub fn with_port(mut self, port: u16) -> Self {
        self.listen_port = port;
        self
    }

    /// Add bootstrap peers
    pub fn with_bootstrap_peers(mut self, peers: Vec<String>) -> Self {
        self.bootstrap_peers = peers;
        self
    }

    /// Set node name for identification
    pub fn with_node_name(mut self, name: impl Into<String>) -> Self {
        self.node_name = Some(name.into());
        self
    }

    /// Disable IPv6
    pub fn without_ipv6(mut self) -> Self {
        self.enable_ipv6 = false;
        self
    }

    /// Disable mDNS
    pub fn without_mdns(mut self) -> Self {
        self.enable_mdns = false;
        self
    }

    /// Set maximum peers
    pub fn with_max_peers(mut self, max: usize) -> Self {
        self.max_peers = max;
        self
    }
}

/// Default gossipsub topics for the network
pub mod default_topics {
    pub const CONTRIBUTIONS: &str = "/dc/contributions/1.0.0";
    pub const VALIDATIONS: &str = "/dc/validations/1.0.0";
    pub const BLOCKS: &str = "/dc/blocks/1.0.0";
    pub const GOVERNANCE: &str = "/dc/governance/1.0.0";
    pub const RESOURCES: &str = "/dc/resources/1.0.0";
    pub const TASKS: &str = "/dc/tasks/1.0.0";

    /// Get all default topics
    pub fn all() -> Vec<&'static str> {
        vec![
            CONTRIBUTIONS,
            VALIDATIONS,
            BLOCKS,
            GOVERNANCE,
            RESOURCES,
            TASKS,
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = NetworkConfig::default();
        assert_eq!(config.listen_port, 30333);
        assert!(config.bootstrap_peers.is_empty());
        assert!(config.enable_ipv6);
        assert!(config.enable_mdns);
    }

    #[test]
    fn test_config_builder() {
        let config = NetworkConfig::default()
            .with_port(30334)
            .with_node_name("test-node")
            .without_ipv6()
            .with_max_peers(100);

        assert_eq!(config.listen_port, 30334);
        assert_eq!(config.node_name, Some("test-node".to_string()));
        assert!(!config.enable_ipv6);
        assert_eq!(config.max_peers, 100);
    }
}
