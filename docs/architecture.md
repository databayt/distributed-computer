# Distributed Computer - System Architecture

**Version**: 0.1.0
**Last Updated**: 2025-12-17
**Status**: Draft

---

## System Overview

```
┌─────────────────────────────────────────────────────────────────────────┐
│                         DISTRIBUTED COMPUTER                             │
├─────────────────────────────────────────────────────────────────────────┤
│  APPLICATION LAYER                                                       │
│  ┌──────────┐ ┌──────────┐ ┌──────────┐ ┌──────────┐ ┌──────────┐      │
│  │ Hogwarts │ │ Codebase │ │  NMBD    │ │ Databayt │ │ Template │      │
│  │  School  │ │Components│ │   App    │ │Automation│ │ Starter  │      │
│  └────┬─────┘ └────┬─────┘ └────┬─────┘ └────┬─────┘ └────┬─────┘      │
│       └────────────┴────────────┴────────────┴────────────┘             │
│                                 │                                        │
│  ┌──────────────────────────────▼──────────────────────────────────┐    │
│  │                TypeScript SDK (@databayt/dc)                     │    │
│  │     React Hooks • WebSocket Client • Wallet Integration          │    │
│  └──────────────────────────────┬──────────────────────────────────┘    │
├─────────────────────────────────┼───────────────────────────────────────┤
│  API LAYER                      │                                        │
│  ┌──────────────────────────────▼──────────────────────────────────┐    │
│  │              JSON-RPC / WebSocket Gateway                        │    │
│  │         Port 9944 (RPC) • Port 9945 (WebSocket)                 │    │
│  └──────────────────────────────┬──────────────────────────────────┘    │
├─────────────────────────────────┼───────────────────────────────────────┤
│  CONSENSUS LAYER                │                                        │
│  ┌──────────────────────────────▼──────────────────────────────────┐    │
│  │           Hybrid Consensus (PoC + PoR + Stake)                   │    │
│  │                                                                  │    │
│  │  ┌─────────────┐  ┌─────────────┐  ┌─────────────┐              │    │
│  │  │    PoC      │  │    PoR      │  │   Stake     │              │    │
│  │  │    50%      │  │    30%      │  │    20%      │              │    │
│  │  │Contribution │  │  Resource   │  │ Anti-spam   │              │    │
│  │  └─────────────┘  └─────────────┘  └─────────────┘              │    │
│  └──────────────────────────────┬──────────────────────────────────┘    │
├─────────────────────────────────┼───────────────────────────────────────┤
│  NETWORK LAYER (libp2p)         │                                        │
│  ┌──────────────────────────────▼──────────────────────────────────┐    │
│  │  ┌─────────┐  ┌─────────┐  ┌─────────┐  ┌─────────┐            │    │
│  │  │Kademlia │  │Gossipsub│  │  Noise  │  │  Yamux  │            │    │
│  │  │   DHT   │  │ Pubsub  │  │Encryption│  │  Mux   │            │    │
│  │  └─────────┘  └─────────┘  └─────────┘  └─────────┘            │    │
│  │                                                                  │    │
│  │  ┌───────┐   ┌───────┐   ┌───────┐   ┌───────┐   ┌───────┐    │    │
│  │  │ Node  │◄─►│ Node  │◄─►│ Node  │◄─►│ Node  │◄─►│ Node  │    │    │
│  │  └───────┘   └───────┘   └───────┘   └───────┘   └───────┘    │    │
│  └──────────────────────────────┬──────────────────────────────────┘    │
├─────────────────────────────────┼───────────────────────────────────────┤
│  STORAGE LAYER                  │                                        │
│  ┌──────────────────────────────▼──────────────────────────────────┐    │
│  │  ┌─────────────────┐              ┌─────────────────┐            │    │
│  │  │    RocksDB      │              │      IPFS       │            │    │
│  │  │  Local State    │              │  Distributed    │            │    │
│  │  │  Contributions  │              │  Large Objects  │            │    │
│  │  │  Blocks         │              │  Artifacts      │            │    │
│  │  └─────────────────┘              └─────────────────┘            │    │
│  └──────────────────────────────────────────────────────────────────┘    │
└─────────────────────────────────────────────────────────────────────────┘
```

---

## Crate Architecture

### Dependency Graph

```
                    ┌──────────────┐
                    │   dc-node    │
                    │  (Binary)    │
                    └──────┬───────┘
                           │
         ┌─────────────────┼─────────────────┐
         │                 │                 │
         ▼                 ▼                 ▼
┌────────────────┐ ┌────────────────┐ ┌────────────────┐
│  dc-consensus  │ │   dc-network   │ │   dc-storage   │
│  (Validation)  │ │   (P2P)        │ │  (Persistence) │
└───────┬────────┘ └───────┬────────┘ └───────┬────────┘
        │                  │                  │
        └─────────────────┼──────────────────┘
                          │
                          ▼
                  ┌────────────────┐
                  │    dc-core     │
                  │  (Types)       │
                  └───────┬────────┘
                          │
                          ▼
                  ┌────────────────┐
                  │   dc-oracle    │
                  │  (GitHub)      │
                  └────────────────┘
```

### Crate Responsibilities

| Crate | Responsibility | Key Types |
|-------|----------------|-----------|
| `dc-node` | CLI binary, orchestration | `Cli`, `NodeConfig` |
| `dc-core` | Shared types and traits | `Contribution`, `Block`, `Identity` |
| `dc-consensus` | Validation, block production | `Validator`, `BlockProducer` |
| `dc-network` | P2P networking | `NetworkService`, `PeerManager` |
| `dc-storage` | RocksDB persistence | `StateStore`, `BlockStore` |
| `dc-oracle` | GitHub integration | `GitHubClient`, `ContributionAnalyzer` |

---

## Core Data Models

### Contribution

```rust
#[derive(Debug, Clone, Serialize, Deserialize, BorshSerialize, BorshDeserialize)]
pub struct Contribution {
    pub id: [u8; 32],                    // SHA-256 hash
    pub contributor: PublicKey,           // ed25519 public key
    pub category: ContributionCategory,
    pub contribution_type: ContributionType,
    pub reference: String,                // "github:org/repo/pull/123"
    pub metrics: ContributionMetrics,
    pub timestamp: u64,                   // Unix timestamp
    pub validators: Vec<PublicKey>,       // Peer validators
    pub status: ContributionStatus,
}

#[derive(Debug, Clone)]
pub enum ContributionCategory {
    TechnicalWork,    // 40% weight
    Community,        // 30% weight
    Strategy,         // 20% weight
    Ecosystem,        // 10% weight
}

#[derive(Debug, Clone)]
pub struct ContributionMetrics {
    pub base_points: u32,
    pub quality_multiplier: f32,    // Up to 3.9x
    pub impact_factor: f32,
    pub effort_hours: f32,
    pub final_value: f32,           // USD equivalent
}
```

### Block

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Block {
    pub header: BlockHeader,
    pub contributions: Vec<Contribution>,
    pub resource_proofs: Vec<ResourceProof>,
    pub governance_actions: Vec<GovernanceAction>,
}

#[derive(Debug, Clone)]
pub struct BlockHeader {
    pub number: u64,
    pub parent_hash: [u8; 32],
    pub state_root: [u8; 32],
    pub contributions_root: [u8; 32],
    pub timestamp: u64,
    pub validator: PublicKey,
    pub signature: Signature,
}
```

### Identity

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Identity {
    pub public_key: PublicKey,
    pub github_username: Option<String>,
    pub display_name: Option<String>,
    pub reputation_score: u64,
    pub total_contributions: u32,
    pub total_points_earned: u64,
    pub account_age_days: u32,
    pub device_tier: DeviceTier,
}

#[derive(Debug, Clone)]
pub enum DeviceTier {
    Server,     // Tier 5 - Always on
    Desktop,    // Tier 4 - High resources
    Laptop,     // Tier 3 - Medium resources
    Tablet,     // Tier 2 - Light compute
    Mobile,     // Tier 1 - Micro compute
}
```

---

## Network Protocol

### Message Types

```rust
pub enum NetworkMessage {
    // Contribution Protocol
    SubmitContribution(Contribution),
    ValidateContribution { id: [u8; 32], vote: bool },
    ContributionFinalized { id: [u8; 32], status: ContributionStatus },

    // Consensus Protocol
    ProposeBlock(Block),
    VoteBlock { hash: [u8; 32], vote: bool },
    FinalizeBlock { hash: [u8; 32] },

    // Resource Protocol
    AdvertiseResources(ResourceCapabilities),
    RequestTask(TaskRequest),
    TaskResult(TaskResult),

    // Governance Protocol
    ProposeRFC(Proposal),
    VoteRFC { id: [u8; 32], vote: Vote },
    FinalizeRFC { id: [u8; 32], status: ProposalStatus },
}
```

### Topics (Gossipsub)

| Topic | Purpose | Publishers | Subscribers |
|-------|---------|------------|-------------|
| `/dc/contributions/1.0` | New contributions | All nodes | Validators |
| `/dc/blocks/1.0` | New blocks | Validators | All nodes |
| `/dc/governance/1.0` | Proposals and votes | All nodes | All nodes |
| `/dc/resources/1.0` | Resource advertisements | Resource providers | Task schedulers |

---

## Consensus Algorithm

### Hybrid Weight Calculation

```rust
pub fn calculate_validator_weight(
    poc_score: u64,    // Proof of Contribution
    por_score: u64,    // Proof of Resource
    stake: u64,        // Staked tokens
) -> u64 {
    let poc_weight = poc_score * 50 / 100;
    let por_weight = por_score * 30 / 100;
    let stake_weight = stake * 20 / 100;

    poc_weight + por_weight + stake_weight
}
```

### Block Production

1. **Validator Selection**: Weighted random selection based on hybrid score
2. **Block Building**: Collect pending contributions and proofs
3. **Signing**: Validator signs block with ed25519
4. **Propagation**: Broadcast via Gossipsub
5. **Finality**: After 3 confirmations (18 seconds)

### Finality Rules

```rust
pub struct FinalityConfig {
    pub confirmations_required: u32,  // 3
    pub block_time_ms: u64,           // 6000
    pub max_reorg_depth: u32,         // 10
}
```

---

## Point Calculation Engine

### Formula Implementation

```rust
pub fn calculate_points(contribution: &Contribution) -> f32 {
    let base = calculate_base_points(&contribution.contribution_type);
    let quality = calculate_quality_multiplier(&contribution.metrics);
    let impact = calculate_impact_factor(&contribution);
    let hours = contribution.metrics.effort_hours;

    let raw_value = (base as f32 * quality * impact) / hours;

    // Apply $45/hour floor
    let floor_value = 45.0 * hours;
    raw_value.max(floor_value)
}

pub fn calculate_quality_multiplier(metrics: &ContributionMetrics) -> f32 {
    let mut multiplier = 1.0;

    if metrics.has_tests { multiplier += 0.5; }
    if metrics.has_docs { multiplier += 0.3; }
    multiplier += metrics.review_approvals as f32 * 0.2;  // Max 0.6
    if metrics.improves_coverage { multiplier += 0.3; }
    if metrics.ci_passes { multiplier += 0.2; }
    multiplier += metrics.commit_quality * 0.4;

    multiplier.min(3.9)  // Cap at 3.9x
}
```

### Anti-Gaming Enforcement

```rust
pub fn apply_anti_gaming_rules(
    contribution: &Contribution,
    identity: &Identity,
) -> Result<f32, AntiGamingViolation> {
    let mut multiplier = 1.0;

    // Young account penalty
    if identity.account_age_days < 180 {
        multiplier *= 0.5;
    }

    // High velocity check
    if identity.recent_commits_today > 100 {
        return Err(AntiGamingViolation::HighVelocity);
    }

    // Code churn penalty
    if contribution.metrics.churn_within_30_days {
        multiplier *= 0.5;
    }

    // Peer validation required
    if contribution.metrics.final_value > 500.0 {
        if contribution.validators.len() < 3 {
            return Err(AntiGamingViolation::ValidationRequired);
        }
    }

    Ok(multiplier)
}
```

---

## Storage Schema

### RocksDB Column Families

| Column Family | Key | Value | Purpose |
|---------------|-----|-------|---------|
| `blocks` | Block number (u64) | Block | Chain storage |
| `contributions` | Contribution ID ([u8; 32]) | Contribution | Contribution records |
| `identities` | Public key | Identity | User profiles |
| `state` | Key prefix + ID | Various | Current state |
| `proposals` | Proposal ID | Proposal | Governance |

### Key Encoding

```rust
// Block key: 8-byte big-endian block number
fn block_key(number: u64) -> [u8; 8] {
    number.to_be_bytes()
}

// Contribution key: 32-byte hash
fn contribution_key(id: [u8; 32]) -> [u8; 32] {
    id
}

// State key: prefix + identifier
fn state_key(prefix: &str, id: &[u8]) -> Vec<u8> {
    let mut key = prefix.as_bytes().to_vec();
    key.extend_from_slice(id);
    key
}
```

---

## API Specification

### JSON-RPC Methods

| Method | Parameters | Returns | Description |
|--------|------------|---------|-------------|
| `dc_submitContribution` | `Contribution` | `ContributionId` | Submit new contribution |
| `dc_getContribution` | `id: string` | `Contribution` | Get contribution by ID |
| `dc_getBalance` | `address: string` | `Balance` | Get account balance |
| `dc_getBlock` | `number: u64` | `Block` | Get block by number |
| `dc_getLatestBlock` | - | `Block` | Get latest block |
| `dc_submitProposal` | `Proposal` | `ProposalId` | Submit governance proposal |
| `dc_vote` | `id, vote` | `VoteReceipt` | Vote on proposal |

### WebSocket Subscriptions

| Subscription | Event | Payload |
|--------------|-------|---------|
| `newContributions` | Contribution finalized | `Contribution` |
| `newBlocks` | Block finalized | `BlockHeader` |
| `balanceUpdates` | Balance changed | `Balance` |
| `proposalUpdates` | Proposal status changed | `Proposal` |

---

## Security Considerations

### Cryptographic Primitives

| Purpose | Algorithm | Library |
|---------|-----------|---------|
| Signatures | Ed25519 | ed25519-dalek |
| Hashing | SHA-256 | sha2 |
| Key derivation | HKDF | hkdf |
| Encryption | ChaCha20-Poly1305 | chacha20poly1305 |

### Threat Model

| Threat | Mitigation |
|--------|------------|
| Sybil attack | Account age, stake requirement |
| Contribution spam | Rate limiting, peer validation |
| Code churn gaming | 30-day churn penalty |
| Validator collusion | Hybrid consensus (PoC + PoR + Stake) |
| Eclipse attack | Multiple bootstrap nodes, DHT |

---

## Performance Targets

| Metric | Target | Measurement |
|--------|--------|-------------|
| Block time | 6 seconds | Network telemetry |
| Finality | 18 seconds | 3 confirmations |
| Contribution TPS | 100/sec | Load testing |
| Peer connections | 50 peers | Node metrics |
| Storage growth | < 1GB/month | Monitoring |

---

## Deployment Topology

### Node Types

| Type | Role | Requirements |
|------|------|--------------|
| Bootstrap | Initial peer discovery | Static IP, high uptime |
| Validator | Block production | High PoC score, stake |
| Full Node | State verification | Standard hardware |
| Light Node | Query only | Mobile-friendly |

### Network Topology

```
                    ┌─────────────────┐
                    │   Bootstrap 1   │
                    │  (us-east-1)    │
                    └────────┬────────┘
                             │
         ┌───────────────────┼───────────────────┐
         │                   │                   │
         ▼                   ▼                   ▼
┌─────────────────┐ ┌─────────────────┐ ┌─────────────────┐
│   Validator 1   │ │   Validator 2   │ │   Validator 3   │
│   (Server)      │ │   (Server)      │ │   (Desktop)     │
└────────┬────────┘ └────────┬────────┘ └────────┬────────┘
         │                   │                   │
         ▼                   ▼                   ▼
┌─────────────────┐ ┌─────────────────┐ ┌─────────────────┐
│   Full Node     │ │   Full Node     │ │   Light Node    │
│   (Laptop)      │ │   (Desktop)     │ │   (Mobile)      │
└─────────────────┘ └─────────────────┘ └─────────────────┘
```

---

## References

- [libp2p Specification](https://github.com/libp2p/specs)
- [RocksDB Documentation](https://rocksdb.org/docs/)
- [Ed25519 Paper](https://ed25519.cr.yp.to/)
- [Kademlia DHT](https://pdos.csail.mit.edu/~petar/papers/maymounkov-kademlia-lncs.pdf)
- [Gossipsub v1.1](https://github.com/libp2p/specs/blob/master/pubsub/gossipsub/gossipsub-v1.1.md)
