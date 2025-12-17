//! Network Service
//!
//! Main entry point for the P2P network layer.
//! Handles swarm event processing and provides a high-level API.

use crate::{
    behaviour::{DCBehaviour, DCEvent},
    config::{default_topics, NetworkConfig},
    discovery::{DiscoveryService, PeerInfo, QueryType},
    swarm::{connect_to_bootstrap, create_swarm, start_listening, subscribe_to_topics},
    DeviceType, NodeResources,
};
use futures::StreamExt;
use libp2p::{
    gossipsub, identify, kad, mdns,
    swarm::SwarmEvent,
    Multiaddr, PeerId, Swarm,
};
use std::collections::HashSet;
use std::sync::Arc;
use thiserror::Error;
use tokio::sync::{mpsc, RwLock};
use tracing::{debug, error, info, warn};

/// Errors that can occur in the network service
#[derive(Debug, Error)]
pub enum NetworkError {
    #[error("Swarm error: {0}")]
    Swarm(String),
    #[error("Transport error: {0}")]
    Transport(String),
    #[error("Publish error: {0}")]
    Publish(String),
    #[error("Not connected to any peers")]
    NoPeers,
    #[error("Channel closed")]
    ChannelClosed,
}

/// Commands that can be sent to the network service
#[derive(Debug)]
pub enum NetworkCommand {
    /// Publish a message to a topic
    Publish { topic: String, data: Vec<u8> },
    /// Subscribe to a topic
    Subscribe { topic: String },
    /// Dial a peer
    Dial { addr: Multiaddr },
    /// Get connected peer count
    GetPeerCount { reply: mpsc::Sender<usize> },
    /// Get peer info
    GetPeerInfo { peer_id: PeerId, reply: mpsc::Sender<Option<PeerInfo>> },
    /// Bootstrap the DHT
    Bootstrap,
    /// Shutdown the service
    Shutdown,
}

/// Events emitted by the network service
#[derive(Debug, Clone)]
pub enum NetworkEvent {
    /// New peer connected
    PeerConnected(PeerId),
    /// Peer disconnected
    PeerDisconnected(PeerId),
    /// Message received from gossipsub
    Message {
        topic: String,
        source: Option<PeerId>,
        data: Vec<u8>,
    },
    /// Listening on new address
    ListeningOn(Multiaddr),
    /// Bootstrap completed
    Bootstrapped,
}

/// Network service handle for sending commands
#[derive(Clone)]
pub struct NetworkHandle {
    command_tx: mpsc::Sender<NetworkCommand>,
    local_peer_id: PeerId,
}

impl NetworkHandle {
    /// Get our local peer ID
    pub fn local_peer_id(&self) -> &PeerId {
        &self.local_peer_id
    }

    /// Publish a message to a topic
    pub async fn publish(&self, topic: &str, data: Vec<u8>) -> Result<(), NetworkError> {
        self.command_tx
            .send(NetworkCommand::Publish {
                topic: topic.to_string(),
                data,
            })
            .await
            .map_err(|_| NetworkError::ChannelClosed)
    }

    /// Subscribe to a topic
    pub async fn subscribe(&self, topic: &str) -> Result<(), NetworkError> {
        self.command_tx
            .send(NetworkCommand::Subscribe {
                topic: topic.to_string(),
            })
            .await
            .map_err(|_| NetworkError::ChannelClosed)
    }

    /// Dial a peer
    pub async fn dial(&self, addr: Multiaddr) -> Result<(), NetworkError> {
        self.command_tx
            .send(NetworkCommand::Dial { addr })
            .await
            .map_err(|_| NetworkError::ChannelClosed)
    }

    /// Get connected peer count
    pub async fn peer_count(&self) -> Result<usize, NetworkError> {
        let (tx, mut rx) = mpsc::channel(1);
        self.command_tx
            .send(NetworkCommand::GetPeerCount { reply: tx })
            .await
            .map_err(|_| NetworkError::ChannelClosed)?;
        rx.recv().await.ok_or(NetworkError::ChannelClosed)
    }

    /// Bootstrap the DHT
    pub async fn bootstrap(&self) -> Result<(), NetworkError> {
        self.command_tx
            .send(NetworkCommand::Bootstrap)
            .await
            .map_err(|_| NetworkError::ChannelClosed)
    }

    /// Shutdown the network service
    pub async fn shutdown(&self) -> Result<(), NetworkError> {
        self.command_tx
            .send(NetworkCommand::Shutdown)
            .await
            .map_err(|_| NetworkError::ChannelClosed)
    }
}

/// The main network service
pub struct NetworkService {
    swarm: Swarm<DCBehaviour>,
    discovery: DiscoveryService,
    config: NetworkConfig,
    connected_peers: HashSet<PeerId>,
    command_rx: mpsc::Receiver<NetworkCommand>,
    event_tx: mpsc::Sender<NetworkEvent>,
}

impl NetworkService {
    /// Create a new network service
    pub async fn new(
        keypair: libp2p::identity::Keypair,
        config: NetworkConfig,
    ) -> Result<(Self, NetworkHandle, mpsc::Receiver<NetworkEvent>), NetworkError> {
        let local_peer_id = PeerId::from(keypair.public());

        // Create swarm
        let swarm = create_swarm(keypair, &config)
            .await
            .map_err(|e| NetworkError::Swarm(e.to_string()))?;

        // Create discovery service
        let discovery = DiscoveryService::new(local_peer_id);

        // Create channels
        let (command_tx, command_rx) = mpsc::channel(256);
        let (event_tx, event_rx) = mpsc::channel(256);

        let handle = NetworkHandle {
            command_tx,
            local_peer_id,
        };

        let service = Self {
            swarm,
            discovery,
            config,
            connected_peers: HashSet::new(),
            command_rx,
            event_tx,
        };

        Ok((service, handle, event_rx))
    }

    /// Start the network service
    pub async fn start(&mut self) -> Result<(), NetworkError> {
        // Start listening
        start_listening(&mut self.swarm, &self.config)
            .map_err(|e| NetworkError::Transport(e.to_string()))?;

        // Subscribe to default topics
        subscribe_to_topics(&mut self.swarm, &default_topics::all())
            .map_err(|e| NetworkError::Transport(e.to_string()))?;

        // Connect to bootstrap peers
        if !self.config.bootstrap_peers.is_empty() {
            let count = connect_to_bootstrap(&mut self.swarm, &self.config.bootstrap_peers).await;
            info!(count = count, "Dialed bootstrap peers");
        }

        info!(
            peer_id = %PeerId::from(self.swarm.local_peer_id().clone()),
            "Network service started"
        );

        Ok(())
    }

    /// Run the network event loop
    pub async fn run(&mut self) {
        loop {
            tokio::select! {
                // Handle swarm events
                event = self.swarm.select_next_some() => {
                    self.handle_swarm_event(event).await;
                }
                // Handle commands
                cmd = self.command_rx.recv() => {
                    match cmd {
                        Some(NetworkCommand::Shutdown) => {
                            info!("Network service shutting down");
                            break;
                        }
                        Some(cmd) => self.handle_command(cmd).await,
                        None => {
                            info!("Command channel closed, shutting down");
                            break;
                        }
                    }
                }
            }
        }
    }

    /// Handle a swarm event
    async fn handle_swarm_event(&mut self, event: SwarmEvent<DCEvent>) {
        match event {
            SwarmEvent::NewListenAddr { address, .. } => {
                info!(addr = %address, "Listening on");
                let _ = self.event_tx.send(NetworkEvent::ListeningOn(address)).await;
            }

            SwarmEvent::ConnectionEstablished { peer_id, .. } => {
                self.connected_peers.insert(peer_id);
                info!(peer = %peer_id, count = self.connected_peers.len(), "Peer connected");
                let _ = self.event_tx.send(NetworkEvent::PeerConnected(peer_id)).await;
            }

            SwarmEvent::ConnectionClosed { peer_id, .. } => {
                self.connected_peers.remove(&peer_id);
                self.discovery.handle_peer_disconnected(&peer_id);
                info!(peer = %peer_id, count = self.connected_peers.len(), "Peer disconnected");
                let _ = self.event_tx.send(NetworkEvent::PeerDisconnected(peer_id)).await;
            }

            SwarmEvent::Behaviour(DCEvent::Kademlia(event)) => {
                self.handle_kademlia_event(event).await;
            }

            SwarmEvent::Behaviour(DCEvent::Gossipsub(event)) => {
                self.handle_gossipsub_event(event).await;
            }

            SwarmEvent::Behaviour(DCEvent::Identify(event)) => {
                self.handle_identify_event(event).await;
            }

            SwarmEvent::Behaviour(DCEvent::Mdns(event)) => {
                self.handle_mdns_event(event).await;
            }

            SwarmEvent::Behaviour(DCEvent::Ping(event)) => {
                debug!(peer = %event.peer, result = ?event.result, "Ping");
            }

            SwarmEvent::Behaviour(DCEvent::Relay(event)) => {
                debug!(event = ?event, "Relay event");
            }

            SwarmEvent::Behaviour(DCEvent::Dcutr(event)) => {
                debug!(event = ?event, "DCUtR event");
            }

            SwarmEvent::Behaviour(DCEvent::Autonat(event)) => {
                debug!(event = ?event, "AutoNAT event");
            }

            _ => {}
        }
    }

    /// Handle Kademlia events
    async fn handle_kademlia_event(&mut self, event: kad::Event) {
        match event {
            kad::Event::RoutingUpdated { peer, .. } => {
                debug!(peer = %peer, "Kademlia routing updated");
            }

            kad::Event::OutboundQueryProgressed { id, result, .. } => {
                match result {
                    kad::QueryResult::Bootstrap(Ok(_)) => {
                        info!("Kademlia bootstrap successful");
                        let _ = self.event_tx.send(NetworkEvent::Bootstrapped).await;
                    }
                    kad::QueryResult::Bootstrap(Err(e)) => {
                        warn!(error = ?e, "Kademlia bootstrap failed");
                    }
                    kad::QueryResult::GetClosestPeers(Ok(ok)) => {
                        debug!(peers = ok.peers.len(), "Got closest peers");
                    }
                    kad::QueryResult::GetRecord(Ok(ok)) => {
                        for record in ok.records {
                            debug!(key = ?record.record.key, "Got DHT record");
                        }
                    }
                    kad::QueryResult::PutRecord(Ok(_)) => {
                        debug!(query_id = ?id, "Record stored in DHT");
                    }
                    _ => {}
                }
            }

            _ => {}
        }
    }

    /// Handle Gossipsub events
    async fn handle_gossipsub_event(&mut self, event: gossipsub::Event) {
        match event {
            gossipsub::Event::Message { message, .. } => {
                let topic = message.topic.to_string();
                debug!(topic = %topic, len = message.data.len(), "Received message");

                let _ = self.event_tx
                    .send(NetworkEvent::Message {
                        topic,
                        source: message.source,
                        data: message.data,
                    })
                    .await;
            }

            gossipsub::Event::Subscribed { peer_id, topic } => {
                debug!(peer = %peer_id, topic = %topic, "Peer subscribed");
            }

            gossipsub::Event::Unsubscribed { peer_id, topic } => {
                debug!(peer = %peer_id, topic = %topic, "Peer unsubscribed");
            }

            _ => {}
        }
    }

    /// Handle Identify events
    async fn handle_identify_event(&mut self, event: identify::Event) {
        match event {
            identify::Event::Received { peer_id, info } => {
                debug!(
                    peer = %peer_id,
                    protocol = %info.protocol_version,
                    agent = %info.agent_version,
                    "Received identify info"
                );

                // Add addresses to Kademlia
                for addr in &info.listen_addrs {
                    self.swarm.behaviour_mut().add_address(&peer_id, addr.clone());
                }

                // Update discovery
                self.discovery.handle_identify(peer_id, info);
            }

            identify::Event::Sent { peer_id } => {
                debug!(peer = %peer_id, "Sent identify info");
            }

            _ => {}
        }
    }

    /// Handle mDNS events
    async fn handle_mdns_event(&mut self, event: mdns::Event) {
        match event {
            mdns::Event::Discovered(peers) => {
                for (peer_id, addr) in peers {
                    debug!(peer = %peer_id, addr = %addr, "mDNS discovered peer");
                    self.swarm.behaviour_mut().add_address(&peer_id, addr.clone());
                    self.discovery.handle_peer_discovered(peer_id, vec![addr]);

                    // Dial discovered peer
                    if !self.connected_peers.contains(&peer_id) {
                        if let Err(e) = self.swarm.dial(peer_id) {
                            warn!(peer = %peer_id, error = %e, "Failed to dial mDNS peer");
                        }
                    }
                }
            }

            mdns::Event::Expired(peers) => {
                for (peer_id, _) in peers {
                    debug!(peer = %peer_id, "mDNS peer expired");
                }
            }
        }
    }

    /// Handle a command
    async fn handle_command(&mut self, cmd: NetworkCommand) {
        match cmd {
            NetworkCommand::Publish { topic, data } => {
                match self.swarm.behaviour_mut().publish(&topic, data) {
                    Ok(msg_id) => debug!(topic = %topic, msg_id = ?msg_id, "Published message"),
                    Err(e) => warn!(topic = %topic, error = ?e, "Failed to publish"),
                }
            }

            NetworkCommand::Subscribe { topic } => {
                match self.swarm.behaviour_mut().subscribe(&topic) {
                    Ok(_) => debug!(topic = %topic, "Subscribed to topic"),
                    Err(e) => warn!(topic = %topic, error = ?e, "Failed to subscribe"),
                }
            }

            NetworkCommand::Dial { addr } => {
                match self.swarm.dial(addr.clone()) {
                    Ok(_) => debug!(addr = %addr, "Dialing peer"),
                    Err(e) => warn!(addr = %addr, error = %e, "Failed to dial"),
                }
            }

            NetworkCommand::GetPeerCount { reply } => {
                let _ = reply.send(self.connected_peers.len()).await;
            }

            NetworkCommand::GetPeerInfo { peer_id, reply } => {
                let info = self.discovery.known_peers().get(&peer_id).cloned();
                let _ = reply.send(info).await;
            }

            NetworkCommand::Bootstrap => {
                match self.swarm.behaviour_mut().bootstrap() {
                    Ok(query_id) => {
                        info!(query_id = ?query_id, "Started Kademlia bootstrap");
                        self.discovery.register_query(query_id, QueryType::Bootstrap);
                    }
                    Err(e) => warn!(error = ?e, "Bootstrap failed - no known peers"),
                }
            }

            NetworkCommand::Shutdown => {
                // Handled in run loop
            }
        }
    }

    /// Get connected peer count
    pub fn peer_count(&self) -> usize {
        self.connected_peers.len()
    }

    /// Get local peer ID
    pub fn local_peer_id(&self) -> PeerId {
        *self.swarm.local_peer_id()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use libp2p::identity::Keypair;

    #[tokio::test]
    async fn test_network_service_creation() {
        let keypair = Keypair::generate_ed25519();
        let config = NetworkConfig::default().with_port(0); // Random port

        let result = NetworkService::new(keypair, config).await;
        assert!(result.is_ok());

        let (service, handle, _) = result.unwrap();
        assert_eq!(service.peer_count(), 0);
        assert_eq!(*handle.local_peer_id(), service.local_peer_id());
    }
}
