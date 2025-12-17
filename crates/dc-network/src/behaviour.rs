//! Network Behaviour - Combined libp2p protocols
//!
//! Combines Kademlia DHT, Gossipsub, and supporting protocols
//! into a single NetworkBehaviour for the Distributed Computer.

use libp2p::{
    autonat, dcutr, gossipsub, identify, kad, mdns, ping, relay,
    swarm::NetworkBehaviour,
    PeerId,
};
use std::time::Duration;
use tracing::{debug, info};

/// Combined network behaviour for the Distributed Computer
#[derive(NetworkBehaviour)]
#[behaviour(to_swarm = "DCEvent")]
pub struct DCBehaviour {
    /// Kademlia DHT for peer and content discovery
    pub kademlia: kad::Behaviour<kad::store::MemoryStore>,
    /// Gossipsub for pub/sub messaging
    pub gossipsub: gossipsub::Behaviour,
    /// Identify protocol for peer info exchange
    pub identify: identify::Behaviour,
    /// mDNS for local network discovery
    pub mdns: mdns::tokio::Behaviour,
    /// Ping for connection liveness
    pub ping: ping::Behaviour,
    /// Relay client for NAT traversal
    pub relay_client: relay::client::Behaviour,
    /// DCUtR for direct connection upgrade through relay
    pub dcutr: dcutr::Behaviour,
    /// AutoNAT for NAT type detection
    pub autonat: autonat::Behaviour,
}

/// Events emitted by the combined behaviour
#[derive(Debug)]
pub enum DCEvent {
    Kademlia(kad::Event),
    Gossipsub(gossipsub::Event),
    Identify(identify::Event),
    Mdns(mdns::Event),
    Ping(ping::Event),
    Relay(relay::client::Event),
    Dcutr(dcutr::Event),
    Autonat(autonat::Event),
}

impl From<kad::Event> for DCEvent {
    fn from(event: kad::Event) -> Self {
        DCEvent::Kademlia(event)
    }
}

impl From<gossipsub::Event> for DCEvent {
    fn from(event: gossipsub::Event) -> Self {
        DCEvent::Gossipsub(event)
    }
}

impl From<identify::Event> for DCEvent {
    fn from(event: identify::Event) -> Self {
        DCEvent::Identify(event)
    }
}

impl From<mdns::Event> for DCEvent {
    fn from(event: mdns::Event) -> Self {
        DCEvent::Mdns(event)
    }
}

impl From<ping::Event> for DCEvent {
    fn from(event: ping::Event) -> Self {
        DCEvent::Ping(event)
    }
}

impl From<relay::client::Event> for DCEvent {
    fn from(event: relay::client::Event) -> Self {
        DCEvent::Relay(event)
    }
}

impl From<dcutr::Event> for DCEvent {
    fn from(event: dcutr::Event) -> Self {
        DCEvent::Dcutr(event)
    }
}

impl From<autonat::Event> for DCEvent {
    fn from(event: autonat::Event) -> Self {
        DCEvent::Autonat(event)
    }
}

impl DCBehaviour {
    /// Create a new DCBehaviour with the given keypair
    pub fn new(
        local_peer_id: PeerId,
        local_public_key: libp2p::identity::PublicKey,
        relay_client: relay::client::Behaviour,
    ) -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        // Kademlia configuration
        let mut kad_config = kad::Config::default();
        kad_config.set_protocol_names(vec![
            libp2p::StreamProtocol::new("/dc/kad/1.0.0")
        ]);
        kad_config.set_query_timeout(Duration::from_secs(60));
        kad_config.set_record_ttl(Some(Duration::from_secs(24 * 60 * 60))); // 24 hours
        kad_config.set_replication_factor(std::num::NonZeroUsize::new(20).unwrap());

        let store = kad::store::MemoryStore::new(local_peer_id);
        let kademlia = kad::Behaviour::with_config(local_peer_id, store, kad_config);

        // Gossipsub configuration
        let gossipsub_config = gossipsub::ConfigBuilder::default()
            .heartbeat_interval(Duration::from_secs(1))
            .validation_mode(gossipsub::ValidationMode::Strict)
            .mesh_n_low(4)
            .mesh_n(6)
            .mesh_n_high(12)
            .gossip_lazy(3)
            .history_length(5)
            .history_gossip(3)
            .max_transmit_size(65536) // 64KB max message
            .build()
            .map_err(|e| format!("Gossipsub config error: {}", e))?;

        let gossipsub = gossipsub::Behaviour::new(
            gossipsub::MessageAuthenticity::Signed(
                libp2p::identity::Keypair::from(
                    local_public_key.clone().try_into_ed25519()
                        .map_err(|_| "Only ed25519 keys supported")?
                )
            ),
            gossipsub_config,
        ).map_err(|e| format!("Gossipsub error: {}", e))?;

        // Identify configuration
        let identify_config = identify::Config::new(
            "/dc/id/1.0.0".to_string(),
            local_public_key.clone(),
        )
        .with_push_listen_addr_updates(true)
        .with_interval(Duration::from_secs(60));

        let identify = identify::Behaviour::new(identify_config);

        // mDNS for local discovery
        let mdns = mdns::tokio::Behaviour::new(
            mdns::Config::default(),
            local_peer_id,
        )?;

        // Ping for connection health
        let ping = ping::Behaviour::new(
            ping::Config::new()
                .with_interval(Duration::from_secs(30))
                .with_timeout(Duration::from_secs(20))
        );

        // DCUtR for direct connection upgrade
        let dcutr = dcutr::Behaviour::new(local_peer_id);

        // AutoNAT for NAT detection
        let autonat = autonat::Behaviour::new(
            local_peer_id,
            autonat::Config {
                retry_interval: Duration::from_secs(60),
                refresh_interval: Duration::from_secs(300),
                boot_delay: Duration::from_secs(10),
                throttle_server_period: Duration::from_secs(5),
                only_global_ips: true,
                ..Default::default()
            },
        );

        info!(peer_id = %local_peer_id, "Network behaviour initialized");

        Ok(Self {
            kademlia,
            gossipsub,
            identify,
            mdns,
            ping,
            relay_client,
            dcutr,
            autonat,
        })
    }

    /// Subscribe to a gossipsub topic
    pub fn subscribe(&mut self, topic: &str) -> Result<bool, gossipsub::SubscriptionError> {
        let topic = gossipsub::IdentTopic::new(topic);
        self.gossipsub.subscribe(&topic)
    }

    /// Publish a message to a topic
    pub fn publish(
        &mut self,
        topic: &str,
        data: Vec<u8>,
    ) -> Result<gossipsub::MessageId, gossipsub::PublishError> {
        let topic = gossipsub::IdentTopic::new(topic);
        self.gossipsub.publish(topic, data)
    }

    /// Add a peer to Kademlia routing table
    pub fn add_address(&mut self, peer_id: &PeerId, addr: libp2p::Multiaddr) {
        self.kademlia.add_address(peer_id, addr.clone());
        debug!(peer = %peer_id, addr = %addr, "Added peer address to Kademlia");
    }

    /// Bootstrap Kademlia by connecting to known peers
    pub fn bootstrap(&mut self) -> Result<kad::QueryId, kad::NoKnownPeers> {
        self.kademlia.bootstrap()
    }

    /// Get closest peers to a key (for DHT lookups)
    pub fn get_closest_peers(&mut self, key: kad::RecordKey) -> kad::QueryId {
        self.kademlia.get_closest_peers(key)
    }

    /// Store a record in the DHT
    pub fn put_record(
        &mut self,
        record: kad::Record,
        quorum: kad::Quorum,
    ) -> Result<kad::QueryId, kad::store::Error> {
        self.kademlia.put_record(record, quorum)
    }

    /// Get a record from the DHT
    pub fn get_record(&mut self, key: kad::RecordKey) -> kad::QueryId {
        self.kademlia.get_record(key)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use libp2p::identity::Keypair;

    #[test]
    fn test_dc_event_from_kad() {
        let event = kad::Event::InboundRequest { request: kad::InboundRequest::GetRecord { num_closer_peers: 0, present_locally: false } };
        let dc_event: DCEvent = event.into();
        assert!(matches!(dc_event, DCEvent::Kademlia(_)));
    }
}
