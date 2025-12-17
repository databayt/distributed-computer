# Distributed Computer - Claude Code Instructions

## Project Overview

Native Rust infrastructure for a justice-based sharing economy where value flows to those who create it, powered by a global network of contributor devices.

**Mission**: "Justice = Fair Access to Resources Based on Evidence of Contribution"

**Token**: Hogwarts Coin (HWC) - earned through contributions and resource provision

## BMAD Methodology

This project uses BMAD-METHOD for structured AI-driven development.

### Available Agents

| Command | Agent | Purpose |
|---------|-------|---------|
| `/dc-analyst` | Analyst | Requirements analysis, research |
| `/dc-pm` | Product Manager | PRD, backlog prioritization |
| `/dc-architect` | Architect | System design, technical decisions |
| `/dc-sm` | Scrum Master | Story breakdown, sprint planning |
| `/dc-dev` | Developer | Implementation, code quality |
| `/dc-qa` | QA | Testing, validation |

### Workflow

1. **Analysis**: Use `/dc-analyst` for requirements gathering
2. **Planning**: Use `/dc-pm` to create PRD and backlog
3. **Solutioning**: Use `/dc-architect` for architecture decisions
4. **Implementation**: Use `/dc-sm` to break into stories, `/dc-dev` to implement

## Technology Stack

### Core (Rust)
- **Networking**: libp2p (rust-libp2p v0.54)
- **Storage**: RocksDB
- **Serialization**: borsh
- **Cryptography**: ed25519-dalek
- **Async Runtime**: Tokio

### Crate Structure

| Crate | Purpose |
|-------|---------|
| `dc-node` | CLI node binary |
| `dc-core` | Types: Contribution, Identity, Points, Governance, Block |
| `dc-consensus` | Proof of Contribution + Proof of Resource |
| `dc-network` | P2P networking, peer discovery, gossip |
| `dc-storage` | RocksDB persistence layer |
| `dc-oracle` | GitHub/Git integration |

### Bridge (TypeScript)
- **SDK**: @databayt/dc
- **Framework**: Next.js integration

## Contribution Model

| Category | Weight | Description |
|----------|--------|-------------|
| Technical Work | 40% | Code, bugs, architecture |
| Community | 30% | Forum, tutorials, translations |
| Strategy | 20% | Proposals, research, audits |
| Ecosystem | 10% | Blog posts, integrations |

**Compensation Floor**: $45/hour minimum (COCOMO standard)

**Formula**: `(Base Points × Quality × Impact) ÷ Hours`

### Quality Multipliers (up to 3.9x)
- Has tests: +0.5x
- Has docs: +0.3x
- Review approvals: +0.2x each (max 3)
- CI passes: +0.2x
- Good commits: +0.4x × quality

### Anti-Gaming Rules
- Account < 6 months: 0.5x
- > 100 commits/day: Flag for review
- Code churned in 30 days: -50%
- > 500 points: Peer validation required

## Consensus Model

Hybrid consensus combining:

| Factor | Weight | Source |
|--------|--------|--------|
| Proof of Contribution | 50% | Historical work |
| Proof of Resource | 30% | Compute/storage provided |
| Stake | 20% | Anti-spam (not plutocratic) |

## Development Guidelines

### One Story at a Time
Follow BMAD's story-driven discipline:
1. Complete current story before starting next
2. Each story includes acceptance criteria
3. Test before marking complete

### Code Quality
```bash
# Before committing
cargo fmt --all
cargo clippy --all-targets --all-features
cargo test --all
```

### Commit Messages
Follow conventional commits:
```
feat(network): implement peer discovery
fix(consensus): correct point calculation
docs(readme): update architecture diagram
```

### Testing
- Unit tests in `mod tests` blocks
- Integration tests in `tests/` directories
- Use `#[tokio::test]` for async tests

## Key Files

| File | Purpose |
|------|---------|
| `Cargo.toml` | Workspace configuration |
| `README.md` | Project documentation |
| `PROMPT.md` | Session history |
| `docs/prd.md` | Product requirements |
| `docs/architecture.md` | System design |

## References

- [Shared Economy Docs](https://ed.databayt.org/en/docs/shared-economy)
- [Architecture Docs](https://ed.databayt.org/en/docs/architecture)
- [Pitch Deck](https://ed.databayt.org/en/docs/pitch)
- [libp2p Docs](https://docs.libp2p.io/)

## Quick Commands

```bash
# Build all crates
cargo build --release

# Run tests
cargo test --all

# Run node in dev mode
cargo run --bin dc-node -- --dev

# Check for issues
cargo clippy --all-targets
```

## Project Values

1. **Justice First** - Every design decision supports fair compensation
2. **Transparency** - Git as open ledger, all contributions visible
3. **Decentralization** - No single point of control or failure
4. **Sustainability** - Resource providers are rewarded, not exploited
