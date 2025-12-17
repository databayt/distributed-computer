# Distributed Computer

> Native infrastructure for a justice-based sharing economy where value flows to those who create it, powered by a global network of contributor devices.

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![Rust](https://img.shields.io/badge/rust-1.75%2B-orange.svg)](https://www.rust-lang.org/)
[![Documentation](https://img.shields.io/badge/docs-ed.databayt.org-blue.svg)](https://ed.databayt.org/en/docs)

## Mission

> *"Justice = Fair Access to Resources Based on Evidence of Contribution."*

We're building a **transparent, evidence-based valuation engine** that recognizes all work forms—coding, documentation, community engagement—with equal dignity. Not another blockchain. A **justice machine** powered by the collective computing resources of our community.

## The Vision

### Three Pillars

1. **Fair Compensation** - Every contribution is tracked, valued, and compensated based on evidence
2. **Distributed Infrastructure** - Contributors provide compute, storage, and bandwidth—becoming the infrastructure
3. **Democratic Governance** - No plutocracy; voting power based on contribution, with decay mechanisms

### Why This Exists

Traditional open source has two problems:
- **Companies profit, contributors don't** - Linux powers billions of devices; most contributors get nothing
- **Centralized infrastructure** - We depend on cloud providers who extract value without creating it

We solve both:
- **Immutable proof** of every contribution → automatic compensation
- **Decentralized cloud** from contributor devices → self-sovereign infrastructure

## Hogwarts Coin (HWC)

The native token of the Distributed Computer network, named after our flagship project [Hogwarts](https://github.com/databayt/hogwarts).

### Earning HWC

| Method | Description |
|--------|-------------|
| **Code Contributions** | Commits, PRs, bug fixes tracked via GitHub oracle |
| **Community Work** | Tutorials, translations, issue resolution |
| **Resource Provision** | Compute, storage, bandwidth from your devices |
| **Governance** | Proposal creation, voting participation |

### Token Distribution

```
┌────────────────────────────────────────┐
│ 60% - Contributor Rewards Pool         │ ← Earned through work
│ 15% - Treasury (DAO-governed)          │ ← Community decisions
│ 10% - Resource Providers               │ ← Compute/storage rewards
│ 10% - Development Fund                 │ ← Core infrastructure
│  5% - Emergency Reserve                │ ← Security/recovery
└────────────────────────────────────────┘

NO PRE-MINE. NO VC ALLOCATION. FAIR LAUNCH.
```

## Architecture

```
┌──────────────────────────────────────────────────────────────────────────────┐
│                           DISTRIBUTED COMPUTER                                │
├──────────────────────────────────────────────────────────────────────────────┤
│  APPLICATION LAYER                                                            │
│  ┌──────────┐ ┌──────────┐ ┌──────────┐ ┌──────────┐ ┌──────────┐           │
│  │ Hogwarts │ │ Codebase │ │  nmbd    │ │ Databayt │ │ Template │           │
│  │  School  │ │Components│ │Companies │ │Automation│ │ Starter  │           │
│  └────┬─────┘ └────┬─────┘ └────┬─────┘ └────┬─────┘ └────┬─────┘           │
│       └────────────┴────────────┴────────────┴────────────┘                  │
│                                 │                                             │
│  ┌──────────────────────────────▼──────────────────────────────┐             │
│  │                 TypeScript SDK (@databayt/dc)                │             │
│  │  • React hooks • Wallet connect • Task submission • Rewards  │             │
│  └──────────────────────────────┬──────────────────────────────┘             │
├─────────────────────────────────┼────────────────────────────────────────────┤
│  CONSENSUS LAYER                │                                             │
│  ┌──────────────────────────────▼──────────────────────────────┐             │
│  │            HYBRID PROOF OF CONTRIBUTION + RESOURCE           │             │
│  │                                                              │             │
│  │  PoC (50%)      PoR (30%)         Stake (20%)               │             │
│  │  Contribution   Compute/Storage    Anti-spam                 │             │
│  │  History        Provided           (not plutocratic)         │             │
│  └──────────────────────────────────────────────────────────────┘             │
├──────────────────────────────────────────────────────────────────────────────┤
│  NETWORK LAYER (libp2p)                                                       │
│  ┌─────────┐ ┌─────────┐ ┌─────────┐ ┌─────────┐ ┌─────────┐ ┌─────────┐    │
│  │ Server  │ │ Desktop │ │ Laptop  │ │ Tablet  │ │ Mobile  │ │ Mobile  │    │
│  │  Node   │◄─►│  Node   │◄─►│  Node   │◄─►│  Node   │◄─►│  Node   │◄─►│  Node   │ │
│  │ (Full)  │ │ (Full)  │ │ (Light) │ │ (Light) │ │ (Micro) │ │ (Micro) │    │
│  └─────────┘ └─────────┘ └─────────┘ └─────────┘ └─────────┘ └─────────┘    │
│              Kademlia DHT • Gossipsub • NAT Traversal • Relay                 │
├──────────────────────────────────────────────────────────────────────────────┤
│  STORAGE LAYER                                                                │
│  ┌──────────────────────────────────────────────────────────────┐            │
│  │  Local: RocksDB          Distributed: IPFS/Custom DHT        │            │
│  │  • Blockchain state      • Large objects                     │            │
│  │  • Contribution records  • Task inputs/outputs               │            │
│  └──────────────────────────────────────────────────────────────┘            │
├──────────────────────────────────────────────────────────────────────────────┤
│  ORACLE LAYER                                                                 │
│  ┌──────────────────────────────────────────────────────────────┐            │
│  │                    GitHub / Git Oracle                        │            │
│  │  • Auto-detect contributions from PRs, commits, issues        │            │
│  │  • Quality analysis (tests, docs, reviews)                    │            │
│  │  • Git as OPEN LEDGER - transparent, accountable              │            │
│  └──────────────────────────────────────────────────────────────┘            │
└──────────────────────────────────────────────────────────────────────────────┘
```

## Device Participation

Every device in the network contributes resources and earns rewards:

| Device Type | Compute | Storage | Bandwidth | Role |
|-------------|---------|---------|-----------|------|
| **Servers** | High | High | High | Full nodes, validators |
| **Desktops** | High | High | Medium | Full nodes, task execution |
| **Laptops** | Medium | Medium | Variable | Light nodes, occasional compute |
| **Tablets** | Low | Medium | Variable | Storage, light tasks |
| **Mobiles** | Micro | Low | Variable | Micro-contributions, sync |

### Resource Rewards

```rust
// Points earned from resource contribution
points = (compute_hours * compute_rate)
       + (storage_gb_hours * storage_rate)
       + (bandwidth_gb * bandwidth_rate)
       * uptime_multiplier
       * reliability_multiplier
```

## Contribution Model

Based on the [shared economy documentation](https://ed.databayt.org/en/docs/shared-economy):

### Categories & Weights

| Category | Weight | Examples |
|----------|--------|----------|
| **Technical Work** | 40% | Code (lines × complexity × quality), bugs, architecture |
| **Community** | 30% | Forum help, issue resolution, tutorials, translations |
| **Strategy** | 20% | Feature proposals, user research, security audits |
| **Ecosystem** | 10% | Blog posts, integrations, educational content |

### Point Formula

```
Final Value = (Base Points × Quality Multiplier × Impact Factor) ÷ Effort Hours

If hourly rate < $45 USD → adjust to $45 floor (COCOMO standard)
```

### Quality Multipliers (up to 3.9x)

- Has tests: +0.5x
- Has documentation: +0.3x
- Review approvals: +0.2x per approval (up to 3)
- Improves coverage: +0.3x
- CI passes: +0.2x
- Good commit messages: +0.4x × quality

### Anti-Gaming Rules

| Rule | Effect |
|------|--------|
| Account < 6 months | 0.5x multiplier |
| > 100 commits/day | Flagged for review |
| Code churned in 30 days | -50% points |
| > 500 points claim | Requires peer validation |

## Governance

Based on [governance model](https://ed.databayt.org/en/docs/shared-economy):

- **RFC process** for formula/rule changes
- **30-day public comment** period
- **67% supermajority** for approval
- **Voting power decay**: Founding team -10%/year
- **Concentration limit**: Max 10% voting weight per contributor
- **Emergency pause**: 100+ objections triggers review

## Technology Stack

### Core Network (Native Rust)

| Component | Technology | Why |
|-----------|------------|-----|
| **Language** | Rust 1.75+ | Memory safety, performance, security |
| **Networking** | rust-libp2p | Battle-tested by IPFS, Ethereum, Filecoin |
| **Consensus** | Custom PoC+PoR | Native to our economic model |
| **Storage** | RocksDB | Fast embedded key-value store |
| **Serialization** | borsh | Efficient, deterministic binary encoding |
| **Cryptography** | ed25519-dalek | Fast signatures, audited |
| **Distributed Compute** | WASM sandboxed | Safe task execution |

### Bridge Layer (TypeScript)

| Component | Technology | Purpose |
|-----------|------------|---------|
| **SDK** | TypeScript | Integrate with Next.js apps |
| **Transport** | WebSocket | Real-time bidirectional |
| **State** | Zustand | Lightweight state management |

## Development Workflow (BMAD Method)

This project uses **BMAD (Breakthrough Method for Agile AI-Driven Development)** for structured development with specialized AI agents.

### BMAD Phases

| Phase | Status | Agent | Deliverables |
|-------|--------|-------|--------------|
| 1. Analysis | Complete | `/dc-analyst` | Vision, research |
| 2. Planning | In Progress | `/dc-pm` | PRD, epics, stories |
| 3. Solutioning | Not Started | `/dc-architect` | Architecture, APIs |
| 4. Implementation | Not Started | `/dc-dev`, `/dc-qa` | Code, tests |

### Available Commands

```bash
# Workflow agents
/dc-analyst    # Requirements analysis
/dc-pm         # Product management
/dc-architect  # Architecture decisions
/dc-sm         # Story breakdown
/dc-dev        # Implementation
/dc-qa         # Testing

# Utility agents
/dc-status     # Show workflow status
/dc-next       # Advance to next phase/story
/dc-oracle     # Track GitHub contributions
```

### Project Documents

| Document | Purpose |
|----------|---------|
| `.claude/CLAUDE.md` | Project orchestration |
| `docs/prd.md` | Product requirements |
| `docs/architecture.md` | System design |
| `docs/bmm-workflow-status.yaml` | Progress tracking |
| `PROMPT.md` | Session history |

## Project Structure

```
distributed-computer/
├── Cargo.toml                   # Workspace configuration
├── README.md                    # This file
├── PROMPT.md                    # Session documentation
├── crates/
│   ├── dc-node/                 # CLI node binary
│   ├── dc-core/                 # Core types & traits
│   │   ├── contribution.rs      # Contribution tracking
│   │   ├── identity.rs          # Portable identity
│   │   ├── points.rs            # Point calculation
│   │   ├── governance.rs        # Voting & proposals
│   │   └── block.rs             # Block structure
│   ├── dc-consensus/            # Proof of Contribution + Resource
│   │   ├── poc.rs               # Contribution-based weight
│   │   ├── por.rs               # Resource-based weight
│   │   └── validator.rs         # Contribution validation
│   ├── dc-network/              # libp2p networking
│   │   ├── discovery.rs         # Peer & resource discovery
│   │   ├── gossip.rs            # Message propagation
│   │   └── resources.rs         # Task scheduling
│   ├── dc-storage/              # RocksDB persistence
│   └── dc-oracle/               # GitHub/Git integration
│       ├── github.rs            # GitHub API client
│       ├── git.rs               # Local Git analysis
│       └── analyzer.rs          # Contribution analysis
├── sdk/                         # TypeScript SDK
├── docs/
│   ├── prd.md                   # Product requirements
│   └── architecture.md          # System design
├── .claude/
│   ├── CLAUDE.md                # Project instructions
│   └── commands/                # BMAD agent commands
└── .github/
    └── ISSUE_TEMPLATE/          # Contribution-aligned templates
```

## Getting Started

### Prerequisites

```bash
# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Add WASM target (for distributed compute tasks)
rustup target add wasm32-unknown-unknown

# Install protobuf (for libp2p)
# macOS
brew install protobuf
# Ubuntu
apt install protobuf-compiler
```

### Build & Run

```bash
# Clone
git clone https://github.com/databayt/distributed-computer.git
cd distributed-computer

# Build
cargo build --release

# Run development node
./target/release/dc-node --dev

# Run with GitHub oracle enabled
GITHUB_TOKEN=your_token ./target/release/dc-node --dev

# Run as validator
./target/release/dc-node --validator --bootnodes /ip4/...
```

### Connect Your Device

```bash
# Desktop/Laptop (full node)
./target/release/dc-node --validator

# Light node (tablet/laptop)
./target/release/dc-node --light

# Resource provider only
./target/release/dc-node --resources-only
```

### SDK Integration (Next.js)

```typescript
import { DistributedComputer, useBalance, useContributions } from '@databayt/dc';

// Initialize
const dc = new DistributedComputer({
  endpoint: 'ws://localhost:9944',
  signer: wallet,
});

// Submit contribution
await dc.contribute({
  type: 'code',
  reference: 'github:databayt/hogwarts/pull/123',
});

// React hooks
function Dashboard() {
  const { balance, pending } = useBalance();
  const { contributions } = useContributions();

  return (
    <div>
      <h2>Balance: {balance} HWC</h2>
      <h3>Pending: {pending} HWC</h3>
      <ContributionList items={contributions} />
    </div>
  );
}
```

## Git as Open Ledger

All contributions flow through Git/GitHub, making it a **transparent, accountable ledger**:

```
┌─────────────────────────────────────────────────────────────────┐
│                     GIT AS OPEN LEDGER                          │
├─────────────────────────────────────────────────────────────────┤
│                                                                 │
│   GitHub PR #123                                                │
│   ├── Author: @contributor                                      │
│   ├── Commits: 5                                                │
│   ├── Lines: +150 / -30                                         │
│   ├── Files: 8                                                  │
│   ├── Reviews: 2 approvals                                      │
│   ├── CI: Passed                                                │
│   └── Tests: +5% coverage                                       │
│              │                                                  │
│              ▼                                                  │
│   ┌─────────────────────────────────────────────┐              │
│   │         DC Oracle Analysis                   │              │
│   │  Base Points: 180                            │              │
│   │  Quality Multiplier: 2.1x                    │              │
│   │  Final Points: 378 HWC                       │              │
│   │  Confidence: 95%                             │              │
│   └─────────────────────────────────────────────┘              │
│              │                                                  │
│              ▼                                                  │
│   ┌─────────────────────────────────────────────┐              │
│   │         On-Chain Record                      │              │
│   │  Block #45678                                │              │
│   │  TX: 0xabc...                                │              │
│   │  Contributor: 0x123...                       │              │
│   │  Amount: 378 HWC                             │              │
│   │  Reference: github:databayt/hogwarts#123    │              │
│   └─────────────────────────────────────────────┘              │
│                                                                 │
│   TRANSPARENT • IMMUTABLE • VERIFIABLE                          │
└─────────────────────────────────────────────────────────────────┘
```

## Projects Using Distributed Computer

| Project | Description | Role |
|---------|-------------|------|
| [Hogwarts](https://github.com/databayt/hogwarts) | School automation platform | First integration, 1,419+ commits |
| [Codebase](https://github.com/databayt/codebase) | Component library + AI tools | Registry source |
| [nmbd](https://github.com/abdout/nmbd) | Company management | Production app |
| [Databayt](https://github.com/abdout/databayt) | Business automation | Platform |
| [Template](https://github.com/abdout/template) | Next.js starter | Developer onboarding |

## Roadmap

- [x] **Phase 0**: Vision & Architecture Design
- [ ] **Phase 1**: P2P Network Foundation
  - [ ] libp2p setup with Kademlia DHT
  - [ ] Gossipsub message propagation
  - [ ] NAT traversal for home devices
- [ ] **Phase 2**: Contribution Consensus
  - [ ] Proof of Contribution implementation
  - [ ] Point calculation engine
  - [ ] Anti-gaming rule enforcement
- [ ] **Phase 3**: Resource Network
  - [ ] Proof of Resource implementation
  - [ ] Task scheduling & distribution
  - [ ] WASM sandboxed execution
- [ ] **Phase 4**: GitHub Oracle
  - [ ] PR/commit auto-detection
  - [ ] Quality analysis
  - [ ] Identity linking
- [ ] **Phase 5**: TypeScript SDK
  - [ ] React hooks
  - [ ] Next.js integration
  - [ ] Wallet support
- [ ] **Phase 6**: Hogwarts Integration
  - [ ] Contribution dashboard
  - [ ] Resource contribution UI
  - [ ] Governance voting
- [ ] **Phase 7**: Public Testnet
- [ ] **Phase 8**: Mainnet Launch + Fair Token Distribution

## Contributing

We practice what we preach—**contributions to this project earn HWC tokens**.

1. Read the contribution model above
2. Check issues labeled `good-first-issue`
3. Submit a PR with tests and docs
4. Get peer review approval
5. Receive compensation based on the formula

### Contribution Categories

- `Technical (40%)` - Code, bug fixes, architecture
- `Community (30%)` - Docs, tutorials, translations, issue help
- `Strategy (20%)` - Feature proposals, research, security
- `Ecosystem (10%)` - Blog posts, integrations

## Documentation

- [Full Documentation](https://ed.databayt.org/en/docs)
- [Pitch Deck](https://ed.databayt.org/en/docs/pitch)
- [Architecture](https://ed.databayt.org/en/docs/architecture)
- [Shared Economy Model](https://ed.databayt.org/en/docs/shared-economy)

## License

MIT - Because freedom matters.

---

**Built with justice in mind by the [Databayt](https://databayt.org) community.**

*Every device is a node. Every contribution is valued. Every contributor is a CEO.*
