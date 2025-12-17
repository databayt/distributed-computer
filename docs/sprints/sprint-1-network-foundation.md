# Sprint 1: Network Foundation

**Duration**: 2 weeks
**Status**: Planned
**Epic**: 1 - P2P Network Foundation
**Total Points**: 2,500

---

## Sprint Goal

> **Peers can discover each other and communicate over the network.**

By the end of this sprint, we should have a working P2P network where:
- Nodes can join the network via bootstrap
- Peers discover each other via DHT
- Messages propagate via Gossipsub
- NAT traversal enables home users to participate
- Device capabilities are detected and shared

---

## Stories

| ID | Name | Points | Priority | Status |
|----|------|--------|----------|--------|
| 1.1 | libp2p setup with Kademlia DHT | 500 | P0 | Ready for Dev |
| 1.2 | Gossipsub implementation | 600 | P0 | Blocked (1.1) |
| 1.3 | NAT traversal | 400 | P0 | Blocked (1.1) |
| 1.4 | Device type detection | 300 | P1 | Blocked (1.1) |
| 1.5 | Bootstrap node connection | 200 | P0 | Blocked (1.1, 1.3) |
| 1.6 | Integration tests | 500 | P1 | Blocked (1.1-1.5) |

---

## Dependency Graph

```
Story 1.1 (libp2p setup)
    │
    ├─── Story 1.2 (Gossipsub)
    │
    ├─── Story 1.3 (NAT traversal)
    │         │
    │         └─── Story 1.5 (Bootstrap)
    │
    └─── Story 1.4 (Device detection)

All ──────── Story 1.6 (Integration tests)
```

---

## Implementation Order

### Week 1
1. **Story 1.1**: libp2p setup (2-3 days)
   - Set up Cargo dependencies
   - Create swarm and behaviour
   - Implement Kademlia DHT
   - Basic peer discovery

2. **Story 1.2**: Gossipsub (1-2 days)
   - Add gossipsub to behaviour
   - Create topics
   - Message broadcasting

3. **Story 1.3**: NAT traversal (1-2 days)
   - Add relay protocol
   - AutoNAT detection
   - DCUtR hole punching

### Week 2
4. **Story 1.4**: Device detection (1 day)
   - Capability detection
   - Tier assignment
   - Network advertisement

5. **Story 1.5**: Bootstrap (1 day)
   - Bootstrap configuration
   - Connection logic
   - mDNS fallback

6. **Story 1.6**: Integration tests (2-3 days)
   - Test harness
   - All test cases
   - CI setup

---

## Acceptance Criteria

### Sprint-Level DoD
- [ ] All 6 stories completed and passing
- [ ] Integration tests green
- [ ] CI pipeline configured
- [ ] Documentation updated
- [ ] Performance benchmarks met:
  - Peer discovery < 5 seconds
  - Message propagation < 2 seconds
  - Support 50+ concurrent peers

---

## Technical Decisions

### Why libp2p?
- Battle-tested by IPFS, Filecoin, Ethereum
- Native Rust implementation
- Modular protocol stack
- Built-in NAT traversal

### Protocol Versions
- libp2p: 0.54
- Kademlia: `/dc/kad/1.0.0`
- Gossipsub: `/dc/gossip/1.0.0`
- Identify: `/dc/id/1.0.0`

### Transport Configuration
- TCP with DNS resolution
- Noise protocol for encryption
- Yamux for multiplexing
- Optional QUIC (future)

---

## Risks

| Risk | Impact | Mitigation |
|------|--------|------------|
| libp2p complexity | High | Start simple, add features incrementally |
| NAT issues | Medium | Relay fallback, thorough testing |
| CI flakiness | Low | Retry logic, deterministic tests |

---

## Resources

- [rust-libp2p Documentation](https://docs.rs/libp2p)
- [libp2p Specs](https://github.com/libp2p/specs)
- [Kademlia Paper](https://pdos.csail.mit.edu/~petar/papers/maymounkov-kademlia-lncs.pdf)

---

## Sprint Events

### Daily Standup
- Review progress on current story
- Identify blockers
- Update story status

### Sprint Review
- Demo working network
- Show peer discovery
- Show message propagation

### Sprint Retrospective
- What went well?
- What could improve?
- Action items for next sprint
