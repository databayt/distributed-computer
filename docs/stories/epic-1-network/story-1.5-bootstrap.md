# Story 1.5: Bootstrap Node Connection

**Epic**: 1 - P2P Network Foundation
**Status**: Planned
**Points**: 200
**Sprint**: 1

---

## Context

New nodes need a way to join the network. Bootstrap nodes are well-known, always-available nodes that new peers connect to first. They help with initial peer discovery and DHT population.

## Acceptance Criteria

- [ ] Bootstrap node list configurable via config file
- [ ] Bootstrap node list overridable via CLI
- [ ] Automatic connection to bootstrap nodes on startup
- [ ] Retry logic if bootstrap connection fails
- [ ] Local network discovery fallback (mDNS)
- [ ] Multiple bootstrap nodes for redundancy
- [ ] Health check for bootstrap node availability

## Technical Notes

### Bootstrap Configuration

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BootstrapConfig {
    /// Well-known bootstrap nodes
    pub nodes: Vec<Multiaddr>,
    /// Enable local network discovery
    pub mdns_enabled: bool,
    /// Connection timeout
    pub timeout_secs: u64,
    /// Retry attempts before giving up
    pub max_retries: u32,
}

impl Default for BootstrapConfig {
    fn default() -> Self {
        Self {
            nodes: vec![
                // Default bootstrap nodes
                "/dns4/bootstrap1.dc.databayt.org/tcp/30333/p2p/12D3...".parse().unwrap(),
                "/dns4/bootstrap2.dc.databayt.org/tcp/30333/p2p/12D3...".parse().unwrap(),
            ],
            mdns_enabled: true,
            timeout_secs: 30,
            max_retries: 3,
        }
    }
}
```

### Bootstrap Process

```rust
pub async fn bootstrap(
    swarm: &mut Swarm<Behaviour>,
    config: &BootstrapConfig,
) -> Result<(), BootstrapError> {
    let mut connected = false;

    for (attempt, node) in config.nodes.iter().enumerate() {
        tracing::info!(bootstrap = %node, attempt, "Connecting to bootstrap node");

        match timeout(
            Duration::from_secs(config.timeout_secs),
            swarm.dial(node.clone()),
        ).await {
            Ok(Ok(_)) => {
                tracing::info!("Bootstrap connection established");
                connected = true;
                break;
            }
            Ok(Err(e)) => {
                tracing::warn!(error = %e, "Bootstrap dial failed");
            }
            Err(_) => {
                tracing::warn!("Bootstrap connection timeout");
            }
        }
    }

    if !connected && config.mdns_enabled {
        tracing::info!("Falling back to mDNS discovery");
        // mDNS will discover local peers automatically
    }

    if !connected {
        return Err(BootstrapError::NoBootstrapAvailable);
    }

    // Trigger Kademlia bootstrap
    swarm.behaviour_mut().kademlia.bootstrap()?;

    Ok(())
}
```

### CLI Integration

```bash
# Use default bootstrap nodes
dc-node

# Override bootstrap nodes
dc-node --bootnodes /ip4/1.2.3.4/tcp/30333/p2p/12D3...

# Disable bootstrap (for testing)
dc-node --no-bootstrap

# Run as bootstrap node
dc-node --bootstrap-server
```

### mDNS for Local Discovery

```rust
use libp2p::mdns;

#[derive(NetworkBehaviour)]
pub struct Behaviour {
    // ... other protocols
    mdns: mdns::tokio::Behaviour,
}
```

## Files to Modify

| File | Action |
|------|--------|
| `crates/dc-network/Cargo.toml` | Add mdns feature |
| `crates/dc-network/src/bootstrap.rs` | Bootstrap logic |
| `crates/dc-network/src/config.rs` | BootstrapConfig |
| `crates/dc-network/src/behaviour.rs` | Add mDNS |
| `crates/dc-node/src/cli.rs` | Add bootstrap flags |
| `crates/dc-node/src/config.toml` | Default config file |

## Dependencies

- Story 1.1 (libp2p setup)
- Story 1.3 (NAT traversal - for relay bootstrap)

## Definition of Done

- [ ] All acceptance criteria met
- [ ] Nodes can join network via bootstrap
- [ ] mDNS works for local testing
- [ ] Retry logic tested
- [ ] Config file documented
- [ ] CLI flags documented

---

## Implementation Checklist

1. [ ] Add mdns to libp2p features
2. [ ] Create `bootstrap.rs` module
3. [ ] Create `config.rs` with BootstrapConfig
4. [ ] Implement bootstrap process
5. [ ] Add mDNS to behaviour
6. [ ] Add CLI flags
7. [ ] Create default config.toml
8. [ ] Write tests for bootstrap process
9. [ ] Document bootstrap setup
