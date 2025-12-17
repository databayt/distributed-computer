# Distributed Computer - Product Requirements Document

**Version**: 0.1.0
**Last Updated**: 2025-12-17
**Status**: Draft

---

## Executive Summary

Distributed Computer is native Rust infrastructure for a justice-based sharing economy where:
- Every contribution is tracked, valued, and compensated
- Contributor devices form a decentralized cloud (compute, storage, bandwidth)
- Hogwarts Coin (HWC) rewards work and resource provision
- Governance is democratic with built-in anti-concentration mechanisms

---

## Problem Statement

### For Open Source Contributors
Traditional open source has a fundamental problem: **companies profit while contributors don't**. Linux powers billions of devices; most contributors receive nothing. GitHub tracks contributions but doesn't enable:
- Immutable proof of contribution
- Automatic fair compensation
- Portable reputation ownership
- Democratic governance

### For Decentralized Infrastructure
Current cloud computing is centralized, extractive, and surveillance-prone. We depend on providers who extract value without creating it. Contributors have devices with spare capacity but no way to monetize them fairly.

### Our Solution
1. **Proof of Contribution** - Track all work with verifiable evidence
2. **Proof of Resource** - Reward compute/storage/bandwidth provision
3. **Hogwarts Coin** - Fair token distribution based on value created
4. **Git as Ledger** - GitHub/Git as transparent, accountable record

---

## Target Users

| User Type | Description | Primary Need |
|-----------|-------------|--------------|
| **Contributors** | Developers, writers, designers | Fair compensation for work |
| **Resource Providers** | Anyone with spare device capacity | Passive income from resources |
| **Validators** | Peer reviewers, maintainers | Recognition for quality assurance |
| **Governors** | Token holders | Participation in decisions |
| **App Integrators** | Hogwarts, Codebase developers | SDK for tracking contributions |
| **Clients/Users** | End users of applications | Decentralized, fair services |

---

## Success Metrics

| Metric | Target | Measurement |
|--------|--------|-------------|
| Contributor satisfaction | >80% | Survey after 3 months |
| Time to finality | <30 seconds | Network telemetry |
| Point calculation accuracy | 100% | Automated tests |
| SDK integration time | <1 hour | Developer feedback |
| Resource utilization | >60% | Network stats |
| Anti-gaming effectiveness | <5% false positives | Manual review |
| Governance participation | >30% of eligible | Voting records |

---

## Requirements

### P0 - Must Have (MVP)

#### 1. P2P Network Foundation
- [ ] Peer discovery via Kademlia DHT
- [ ] Message propagation via Gossipsub
- [ ] NAT traversal for home devices
- [ ] Support for heterogeneous devices (server to mobile)

#### 2. Contribution Tracking
- [ ] Submit contributions with evidence
- [ ] Calculate points per shared economy model
- [ ] Enforce anti-gaming rules
- [ ] Support all contribution categories (Technical/Community/Strategy/Ecosystem)

#### 3. Point Calculation Engine
- [ ] Formula: (Base × Quality × Impact) ÷ Hours
- [ ] $45/hour minimum floor
- [ ] Quality multipliers up to 3.9x
- [ ] Category weights: 40/30/20/10

#### 4. Consensus
- [ ] Hybrid PoC (50%) + PoR (30%) + Stake (20%)
- [ ] Block production every 6 seconds
- [ ] Finality after 3 confirmations
- [ ] Validator selection weighted by contribution + resources

### P1 - Should Have

#### 5. Resource Network
- [ ] Compute task submission and execution
- [ ] WASM sandboxed execution environment
- [ ] Storage contribution tracking
- [ ] Bandwidth contribution tracking
- [ ] Device capability advertisement

#### 6. GitHub Oracle
- [ ] Auto-detect contributions from PRs, commits, issues
- [ ] Quality analysis (tests, docs, reviews, CI)
- [ ] GitHub → DC identity linking
- [ ] Churn detection (code deleted within 30 days)

#### 7. TypeScript SDK
- [ ] WebSocket connection to nodes
- [ ] React hooks for common operations
- [ ] Wallet integration (ed25519)
- [ ] Contribution submission API

#### 8. Governance
- [ ] RFC submission and tracking
- [ ] 30-day comment period enforcement
- [ ] 67% supermajority vote calculation
- [ ] Voting power decay (founders -10%/year)
- [ ] Max 10% voting weight per contributor
- [ ] Emergency pause on 100+ objections

### P2 - Nice to Have

#### 9. Hogwarts Integration
- [ ] Contribution dashboard in admin panel
- [ ] Resource contribution monitoring
- [ ] Governance voting UI
- [ ] Leaderboard

#### 10. Mobile Node
- [ ] Lightweight mobile app
- [ ] Background resource contribution
- [ ] Push notifications for governance

---

## Non-Requirements

| What | Why Not |
|------|---------|
| Token trading/exchange | Not our focus; use DEXs |
| Mobile native apps (initial) | Web-first approach |
| Complex smart contracts | Beyond governance needs |
| Cross-chain bridges | Future consideration |
| Fiat on/off ramps | Third-party integrations |

---

## Token Economics (Hogwarts Coin)

### Distribution

| Allocation | Percentage | Vesting |
|------------|------------|---------|
| Contributor Rewards | 60% | Earned through work |
| Treasury (DAO) | 15% | Community-governed |
| Resource Providers | 10% | Earned through provision |
| Development Fund | 10% | 4-year vest |
| Emergency Reserve | 5% | Locked |

**NO PRE-MINE. NO VC ALLOCATION. FAIR LAUNCH.**

### Earning Mechanisms

1. **Code Contributions**: Points from PRs, commits, bug fixes
2. **Community Work**: Tutorials, translations, issue help
3. **Resource Provision**: Compute, storage, bandwidth
4. **Governance**: Proposal creation, voting participation

### Anti-Inflation

- Contribution rewards decrease over time (like Bitcoin halving)
- Resource rewards tied to actual utilization
- Treasury spending requires 67% supermajority

---

## Technical Architecture

```
┌─────────────────────────────────────────────────────────────────┐
│                     APPLICATION LAYER                           │
│   Hogwarts │ Codebase │ nmbd │ Databayt │ Template             │
├─────────────────────────────────────────────────────────────────┤
│                     TypeScript SDK                              │
├─────────────────────────────────────────────────────────────────┤
│                     CONSENSUS LAYER                             │
│              PoC (50%) + PoR (30%) + Stake (20%)               │
├─────────────────────────────────────────────────────────────────┤
│                     NETWORK LAYER (libp2p)                      │
│   Server │ Desktop │ Laptop │ Tablet │ Mobile │ Mobile         │
├─────────────────────────────────────────────────────────────────┤
│                     STORAGE LAYER                               │
│           RocksDB (local) │ IPFS/DHT (distributed)             │
├─────────────────────────────────────────────────────────────────┤
│                     ORACLE LAYER                                │
│                    GitHub / Git Integration                     │
└─────────────────────────────────────────────────────────────────┘
```

---

## Constraints

### Technical
- Rust for all core components (safety, performance)
- libp2p for networking (battle-tested)
- Must support devices from server to mobile
- <100ms latency for local operations

### Economic
- $45/hour minimum floor (COCOMO standard)
- Fair distribution, no insider advantage
- Anti-gaming must not penalize legitimate edge cases

### Governance
- Founding team voting decays
- No single entity > 10% weight
- Changes require supermajority

---

## Dependencies

| Dependency | Version | Purpose |
|------------|---------|---------|
| rust-libp2p | 0.54 | P2P networking |
| RocksDB | 0.22 | Local storage |
| borsh | 1.5 | Serialization |
| ed25519-dalek | 2.1 | Cryptography |
| tokio | 1.40 | Async runtime |
| git2 | 0.19 | Git integration |
| reqwest | 0.12 | GitHub API |

---

## Risks & Mitigations

| Risk | Impact | Probability | Mitigation |
|------|--------|-------------|------------|
| Gaming of contribution system | High | Medium | Multiple anti-gaming rules + peer validation |
| Low network participation | High | Medium | Easy onboarding + clear incentives |
| Device heterogeneity issues | Medium | High | Tiered reliability + adaptive scheduling |
| Regulatory concerns | High | Low | Decentralized architecture + fair launch |
| GitHub API rate limits | Medium | High | Caching + batch processing |

---

## Open Questions

1. How do we handle contribution disputes?
2. What's the minimum viable resource contribution from mobile?
3. Should validators stake HWC or just have reputation?
4. How do we prevent Sybil attacks across devices?
5. What happens if GitHub API becomes unavailable?

---

## Timeline

| Phase | Milestone | Dependencies |
|-------|-----------|--------------|
| 1 | P2P network working | None |
| 2 | Contribution consensus | Phase 1 |
| 3 | Point calculation | Phase 2 |
| 4 | Resource network | Phase 2 |
| 5 | GitHub oracle | Phase 3 |
| 6 | TypeScript SDK | Phase 3 |
| 7 | Hogwarts integration | Phase 6 |
| 8 | Public testnet | Phase 7 |
| 9 | Mainnet launch | Phase 8 + audits |

---

## Appendix

### Referenced Documentation
- [Shared Economy Model](https://ed.databayt.org/en/docs/shared-economy)
- [Architecture](https://ed.databayt.org/en/docs/architecture)
- [Pitch Deck](https://ed.databayt.org/en/docs/pitch)

### Contribution Categories Detail

| Category | Weight | Examples | Base Points |
|----------|--------|----------|-------------|
| **Technical** | 40% | Code, bugs, architecture | lines × complexity |
| **Community** | 30% | Forum, tutorials, translations | fixed + impact |
| **Strategy** | 20% | Proposals, research, audits | fixed + outcome |
| **Ecosystem** | 10% | Blog posts, integrations | viewership/users |

### Anti-Gaming Rules Detail

| Rule | Trigger | Effect |
|------|---------|--------|
| Young Account | < 6 months | 0.5x multiplier |
| High Velocity | > 100 commits/day | Flag for review |
| Code Churn | Deleted within 30 days | -50% points |
| High Claim | > 500 points | Peer validation required |
