# Story 1.3: NAT Traversal

**Epic**: 1 - P2P Network Foundation
**Status**: Planned
**Points**: 400
**Sprint**: 1

---

## Context

Most home users are behind NAT (Network Address Translation), which prevents direct incoming connections. NAT traversal enables these users to participate in the network, which is critical for the "every device is a node" vision.

## Acceptance Criteria

- [ ] Relay protocol enabled for fallback connectivity
- [ ] Circuit relay v2 working
- [ ] AutoNAT for automatic NAT detection
- [ ] DCUtR (Direct Connection Upgrade through Relay) for hole punching
- [ ] Relay nodes can be configured via CLI
- [ ] Tests with simulated NAT environments
- [ ] Graceful fallback when direct connection fails

## Technical Notes

### NAT Traversal Stack

```
┌─────────────────────────────────────────┐
│              Application                 │
├─────────────────────────────────────────┤
│    DCUtR (hole punching upgrade)        │
├─────────────────────────────────────────┤
│         Circuit Relay v2                │
├─────────────────────────────────────────┤
│            AutoNAT                       │
│   (detects if behind NAT)               │
├─────────────────────────────────────────┤
│      TCP + Noise + Yamux                │
└─────────────────────────────────────────┘
```

### Configuration

```rust
use libp2p::{relay, dcutr, autonat};

// Add to Cargo.toml features
// "relay", "dcutr", "autonat"

#[derive(NetworkBehaviour)]
pub struct Behaviour {
    kademlia: kad::Behaviour<kad::store::MemoryStore>,
    identify: identify::Behaviour,
    gossipsub: gossipsub::Behaviour,
    relay: relay::client::Behaviour,  // For clients
    dcutr: dcutr::Behaviour,
    autonat: autonat::Behaviour,
}

// Swarm builder with relay transport
SwarmBuilder::with_existing_identity(keypair)
    .with_tokio()
    .with_tcp(tcp::Config::default(), noise::Config::new, yamux::Config::default)?
    .with_relay_client(noise::Config::new, yamux::Config::default)?
    .with_behaviour(|key, relay| Behaviour::new(key, relay))?
    .build()
```

### NAT Detection Flow

```
1. Node starts up
2. AutoNAT sends probes to peers
3. If behind NAT:
   a. Connect to relay node
   b. Advertise relay address
   c. Attempt DCUtR when peer connects
4. If DCUtR succeeds: direct connection
5. If DCUtR fails: use relay
```

### CLI Flags

```bash
# Specify relay nodes
dc-node --relay /ip4/1.2.3.4/tcp/4001/p2p/QmRelay...

# Run as relay server
dc-node --relay-server
```

## Files to Modify

| File | Action |
|------|--------|
| `crates/dc-network/Cargo.toml` | Add relay, dcutr, autonat features |
| `crates/dc-network/src/behaviour.rs` | Add NAT protocols |
| `crates/dc-network/src/nat.rs` | NAT handling logic |
| `crates/dc-network/src/config.rs` | Relay configuration |
| `crates/dc-node/src/cli.rs` | Add relay CLI flags |

## Dependencies

- Story 1.1 (libp2p setup)

## Definition of Done

- [ ] All acceptance criteria met
- [ ] AutoNAT correctly detects NAT status
- [ ] Relay connections work
- [ ] DCUtR hole punching works when possible
- [ ] Tests pass
- [ ] Documentation for relay setup

---

## Implementation Checklist

1. [ ] Add libp2p features for NAT protocols
2. [ ] Create `nat.rs` module
3. [ ] Add protocols to NetworkBehaviour
4. [ ] Implement AutoNAT event handling
5. [ ] Add relay client configuration
6. [ ] Add CLI flags for relay
7. [ ] Write tests with simulated NAT
8. [ ] Document relay node setup
