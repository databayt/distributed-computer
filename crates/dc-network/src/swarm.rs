//! Swarm Creation and Configuration
//!
//! Handles the creation and configuration of the libp2p Swarm
//! with all necessary transports and protocols.

use crate::behaviour::{DCBehaviour, DCEvent};
use crate::config::NetworkConfig;
use libp2p::{
    core::upgrade::Version,
    identity::Keypair,
    noise, relay, tcp, yamux,
    Multiaddr, PeerId, Swarm, SwarmBuilder, Transport,
};
use std::time::Duration;
use thiserror::Error;
use tracing::{debug, info, warn};

/// Errors that can occur during swarm creation
#[derive(Debug, Error)]
pub enum SwarmError {
    #[error("Transport error: {0}")]
    Transport(String),
    #[error("Behaviour error: {0}")]
    Behaviour(String),
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}

/// Creates a new libp2p Swarm with the DC network behaviour
pub async fn create_swarm(
    keypair: Keypair,
    config: &NetworkConfig,
) -> Result<Swarm<DCBehaviour>, SwarmError> {
    let local_peer_id = PeerId::from(keypair.public());
    let local_public_key = keypair.public();

    info!(peer_id = %local_peer_id, "Creating swarm");

    // Build the swarm with TCP transport, Noise encryption, and Yamux multiplexing
    let swarm = SwarmBuilder::with_existing_identity(keypair.clone())
        .with_tokio()
        .with_tcp(
            tcp::Config::default().nodelay(true),
            noise::Config::new,
            yamux::Config::default,
        )
        .map_err(|e| SwarmError::Transport(e.to_string()))?
        .with_relay_client(
            noise::Config::new,
            yamux::Config::default,
        )
        .map_err(|e| SwarmError::Transport(e.to_string()))?
        .with_behaviour(|key, relay_client| {
            DCBehaviour::new(
                local_peer_id,
                key.public(),
                relay_client,
            ).map_err(|e| SwarmError::Behaviour(e.to_string()))
        })
        .map_err(|e| SwarmError::Behaviour(e.to_string()))?
        .with_swarm_config(|cfg| {
            cfg.with_idle_connection_timeout(Duration::from_secs(60))
                .with_notify_handler_buffer_size(std::num::NonZeroUsize::new(32).unwrap())
                .with_per_connection_event_buffer_size(16)
        })
        .build();

    debug!(
        peer_id = %local_peer_id,
        "Swarm created with TCP transport"
    );

    Ok(swarm)
}

/// Start listening on configured addresses
pub fn start_listening(
    swarm: &mut Swarm<DCBehaviour>,
    config: &NetworkConfig,
) -> Result<(), SwarmError> {
    // Listen on TCP
    let listen_addr: Multiaddr = format!("/ip4/0.0.0.0/tcp/{}", config.listen_port)
        .parse()
        .expect("Valid multiaddr");

    swarm.listen_on(listen_addr.clone())
        .map_err(|e| SwarmError::Transport(e.to_string()))?;

    info!(addr = %listen_addr, "Listening on TCP");

    // Also listen on IPv6 if available
    if config.enable_ipv6 {
        let ipv6_addr: Multiaddr = format!("/ip6/::/tcp/{}", config.listen_port)
            .parse()
            .expect("Valid multiaddr");

        match swarm.listen_on(ipv6_addr.clone()) {
            Ok(_) => info!(addr = %ipv6_addr, "Listening on IPv6"),
            Err(e) => warn!(error = %e, "Failed to listen on IPv6"),
        }
    }

    Ok(())
}

/// Connect to bootstrap peers
pub async fn connect_to_bootstrap(
    swarm: &mut Swarm<DCBehaviour>,
    bootstrap_peers: &[String],
) -> usize {
    let mut connected = 0;

    for addr_str in bootstrap_peers {
        match addr_str.parse::<Multiaddr>() {
            Ok(addr) => {
                // Extract peer ID from the multiaddr if present
                if let Some(peer_id) = extract_peer_id(&addr) {
                    // Add to Kademlia routing table
                    swarm.behaviour_mut().add_address(&peer_id, addr.clone());

                    // Dial the peer
                    match swarm.dial(addr.clone()) {
                        Ok(_) => {
                            info!(addr = %addr, "Dialing bootstrap peer");
                            connected += 1;
                        }
                        Err(e) => {
                            warn!(addr = %addr, error = %e, "Failed to dial bootstrap peer");
                        }
                    }
                } else {
                    warn!(addr = %addr, "Bootstrap address missing peer ID");
                }
            }
            Err(e) => {
                warn!(addr = %addr_str, error = %e, "Invalid bootstrap address");
            }
        }
    }

    connected
}

/// Extract peer ID from a multiaddress
fn extract_peer_id(addr: &Multiaddr) -> Option<PeerId> {
    addr.iter().find_map(|proto| {
        if let libp2p::multiaddr::Protocol::P2p(peer_id) = proto {
            Some(peer_id)
        } else {
            None
        }
    })
}

/// Subscribe to default gossipsub topics
pub fn subscribe_to_topics(
    swarm: &mut Swarm<DCBehaviour>,
    topics: &[&str],
) -> Result<(), SwarmError> {
    for topic in topics {
        match swarm.behaviour_mut().subscribe(topic) {
            Ok(true) => debug!(topic = %topic, "Subscribed to topic"),
            Ok(false) => debug!(topic = %topic, "Already subscribed to topic"),
            Err(e) => {
                warn!(topic = %topic, error = ?e, "Failed to subscribe to topic");
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_peer_id() {
        let addr: Multiaddr = "/ip4/127.0.0.1/tcp/30333/p2p/12D3KooWDpJ7As7BWAwRMfu1VU2WCqNjvq387JEYKDBj4kx6nXTN"
            .parse()
            .unwrap();

        let peer_id = extract_peer_id(&addr);
        assert!(peer_id.is_some());
    }

    #[test]
    fn test_extract_peer_id_missing() {
        let addr: Multiaddr = "/ip4/127.0.0.1/tcp/30333".parse().unwrap();
        let peer_id = extract_peer_id(&addr);
        assert!(peer_id.is_none());
    }
}
