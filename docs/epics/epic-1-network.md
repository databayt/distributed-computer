# Epic 1: P2P Network Foundation

**Status**: Planned
**Priority**: P0 (Critical Path)
**Sprint**: 1
**Total Points**: 2,500

---

## Overview

Build the foundational peer-to-peer networking layer using libp2p, enabling nodes to discover each other, communicate, and form a resilient decentralized network.

## Business Value

- Enables decentralized infrastructure (no central servers)
- Supports all device types (server to mobile)
- Foundation for contribution tracking and consensus
- Prerequisite for all other epics

## Success Criteria

1. Two or more nodes can discover each other via DHT
2. Messages propagate between connected peers
3. NAT traversal works for home networks
4. Device capabilities are detected and shared
5. Network is resilient to node failures

---

## Stories

| ID | Name | Points | Status | Dependencies |
|----|------|--------|--------|--------------|
| 1.1 | libp2p setup with Kademlia DHT | 500 | Planned | None |
| 1.2 | Gossipsub implementation | 600 | Planned | 1.1 |
| 1.3 | NAT traversal | 400 | Planned | 1.1 |
| 1.4 | Device type detection | 300 | Planned | 1.1 |
| 1.5 | Bootstrap node connection | 200 | Planned | 1.1, 1.3 |
| 1.6 | Integration tests | 500 | Planned | 1.1-1.5 |

---

## Technical Architecture

### Network Stack

```
┌─────────────────────────────────────────┐
│           Application Layer              │
│     (Contribution, Consensus, etc.)      │
├─────────────────────────────────────────┤
│           dc-network Crate               │
│  ┌─────────────┐  ┌─────────────┐       │
│  │  Gossipsub  │  │  Kademlia   │       │
│  │  (pubsub)   │  │   (DHT)     │       │
│  └─────────────┘  └─────────────┘       │
│  ┌─────────────┐  ┌─────────────┐       │
│  │   Relay     │  │  Identify   │       │
│  │(NAT traverse)│  │ (discovery) │       │
│  └─────────────┘  └─────────────┘       │
├─────────────────────────────────────────┤
│           Transport Layer                │
│  ┌─────────────┐  ┌─────────────┐       │
│  │    TCP      │  │   QUIC      │       │
│  └─────────────┘  └─────────────┘       │
│  ┌─────────────┐  ┌─────────────┐       │
│  │   Noise     │  │   Yamux     │       │
│  │(encryption) │  │   (mux)     │       │
│  └─────────────┘  └─────────────┘       │
└─────────────────────────────────────────┘
```

### Key Dependencies

```toml
[dependencies]
libp2p = { version = "0.54", features = [
    "tcp",
    "noise",
    "yamux",
    "kad",
    "gossipsub",
    "identify",
    "relay",
    "dcutr",
    "autonat",
    "dns",
    "tokio",
] }
tokio = { version = "1.40", features = ["full"] }
```

### Message Types

```rust
pub enum NetworkMessage {
    // Discovery
    Ping,
    Pong,

    // Peer info
    IdentifyRequest,
    IdentifyResponse(PeerInfo),

    // Resource sharing
    CapabilitiesAdvertisement(DeviceCapabilities),

    // Forwarded to application layer
    ApplicationMessage(Vec<u8>),
}
```

---

## Risks & Mitigations

| Risk | Impact | Mitigation |
|------|--------|------------|
| NAT complexity | High | Use relay fallback, test with various NAT types |
| Message flooding | Medium | Rate limiting, peer reputation |
| Bootstrap failure | High | Multiple bootstrap nodes, local discovery |
| libp2p breaking changes | Low | Pin specific version, test upgrades |

---

## Definition of Done

- [ ] All 6 stories completed
- [ ] Integration tests pass
- [ ] Documentation updated
- [ ] Performance benchmarks met (50+ peers)
- [ ] Security review completed
- [ ] README updated with network setup instructions

---

## References

- [libp2p Documentation](https://docs.libp2p.io/)
- [rust-libp2p Examples](https://github.com/libp2p/rust-libp2p/tree/master/examples)
- [Kademlia Paper](https://pdos.csail.mit.edu/~petar/papers/maymounkov-kademlia-lncs.pdf)
- [Gossipsub v1.1](https://github.com/libp2p/specs/blob/master/pubsub/gossipsub/gossipsub-v1.1.md)
