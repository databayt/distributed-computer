# Story 1.1: libp2p Setup with Kademlia DHT

**Epic**: 1 - P2P Network Foundation
**Status**: Planned
**Points**: 500
**Sprint**: 1

---

## Context

This is the foundational story for the entire network layer. We need to set up rust-libp2p with the essential protocols for peer discovery and communication. The Kademlia DHT will enable distributed peer discovery without central servers.

## Acceptance Criteria

- [ ] `dc-network/Cargo.toml` configured with libp2p v0.54 dependencies
- [ ] Basic swarm creation with TCP transport
- [ ] Noise encryption configured for secure communication
- [ ] Yamux multiplexing enabled
- [ ] Kademlia DHT protocol integrated
- [ ] Identify protocol for peer info exchange
- [ ] Peer discovery working between 2+ local nodes
- [ ] Unit tests for network initialization
- [ ] Basic CLI flags for port and peer configuration

## Technical Notes

### Dependencies

```toml
[dependencies]
libp2p = { version = "0.54", features = [
    "tcp",
    "noise",
    "yamux",
    "kad",
    "identify",
    "dns",
    "tokio",
    "macros",
] }
tokio = { version = "1.40", features = ["full"] }
tracing = "0.1"
```

### Swarm Configuration

```rust
use libp2p::{
    identity, kad, noise, tcp, yamux, Swarm, SwarmBuilder,
};

pub async fn create_swarm(keypair: identity::Keypair) -> Swarm<Behaviour> {
    SwarmBuilder::with_existing_identity(keypair)
        .with_tokio()
        .with_tcp(
            tcp::Config::default(),
            noise::Config::new,
            yamux::Config::default,
        )?
        .with_behaviour(|key| Behaviour::new(key))?
        .with_swarm_config(|cfg| {
            cfg.with_idle_connection_timeout(Duration::from_secs(60))
        })
        .build()
}
```

### Network Behaviour

```rust
#[derive(NetworkBehaviour)]
pub struct Behaviour {
    kademlia: kad::Behaviour<kad::store::MemoryStore>,
    identify: identify::Behaviour,
}
```

### Test Approach

1. Spawn two nodes in test
2. Connect them via known address
3. Verify DHT records can be stored and retrieved
4. Test peer discovery via bootstrap

## Files to Modify

| File | Action |
|------|--------|
| `crates/dc-network/Cargo.toml` | Add libp2p dependencies |
| `crates/dc-network/src/lib.rs` | Export public API |
| `crates/dc-network/src/swarm.rs` | Create swarm builder |
| `crates/dc-network/src/behaviour.rs` | Define network behaviour |
| `crates/dc-network/src/discovery.rs` | Kademlia DHT wrapper |
| `crates/dc-node/src/main.rs` | Add network initialization |

## Dependencies

- None (first story)

## Definition of Done

- [ ] All acceptance criteria met
- [ ] Unit tests pass (`cargo test -p dc-network`)
- [ ] No clippy warnings
- [ ] Code formatted with rustfmt
- [ ] Basic documentation in lib.rs
- [ ] Two nodes can discover each other locally

---

## Implementation Checklist

1. [ ] Update Cargo.toml with dependencies
2. [ ] Create `behaviour.rs` with NetworkBehaviour
3. [ ] Create `swarm.rs` with swarm builder
4. [ ] Create `discovery.rs` with Kademlia wrapper
5. [ ] Update `lib.rs` to export modules
6. [ ] Add network init to `dc-node/main.rs`
7. [ ] Write unit tests
8. [ ] Test with two local nodes
9. [ ] Run clippy and fmt
