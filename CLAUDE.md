# Distributed Computer - Project Orchestration

## Vision Statement

> "Justice = Fair Access to Resources Based on Evidence of Contribution"

Native Rust infrastructure for a justice-based sharing economy where:
- Every device is a node
- Every contribution is valued
- Every contributor is a CEO
- Value flows to those who create it

### Token: Hogwarts Coin (HWC)

| Allocation | Percentage | Purpose |
|------------|------------|---------|
| Contributors | 60% | Earned through work |
| Treasury | 15% | DAO-governed fund |
| Resource Providers | 10% | Compute/storage rewards |
| Development Fund | 10% | Core infrastructure |
| Emergency Reserve | 5% | Security/recovery |

---

## Rust API Guidelines (Official)

This project follows the [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/) from rust-lang.

### Naming Conventions (C-CASE)

| Item | Convention | Example |
|------|------------|---------|
| Types, Traits, Enums | `UpperCamelCase` | `ContributionType`, `ValidatorInfo` |
| Functions, Methods | `snake_case` | `calculate_points`, `verify_signature` |
| Constants, Statics | `SCREAMING_SNAKE_CASE` | `MAX_VALIDATORS`, `DEFAULT_BLOCK_TIME` |
| Modules | `snake_case` | `contribution`, `block_producer` |
| Lifetimes | Short lowercase | `'a`, `'de`, `'ctx` |
| Type Parameters | Single uppercase | `T`, `E`, `K`, `V` |

**Acronyms count as one word**: `Uuid` not `UUID`, `Stdin` not `StdIn`

### Method Naming (C-CONV)

| Prefix | Cost | Ownership | Example |
|--------|------|-----------|---------|
| `as_` | Free | Borrowed → Borrowed | `as_bytes()`, `as_str()` |
| `to_` | Expensive | Borrowed → Owned | `to_string()`, `to_vec()` |
| `into_` | Variable | Owned → Owned | `into_inner()`, `into_iter()` |

### Getter Convention (C-GETTER)

```rust
// Good - direct names
impl Block {
    fn hash(&self) -> &[u8; 32] { &self.hash }
    fn timestamp(&self) -> i64 { self.timestamp }
}

// Avoid - unnecessary get_ prefix
fn get_hash(&self) -> &[u8; 32] // Don't do this
```

### Iterator Methods (C-ITER)

Always provide the trio when applicable:
```rust
impl ValidatorSet {
    fn iter(&self) -> Iter<'_, ValidatorInfo> { ... }
    fn iter_mut(&mut self) -> IterMut<'_, ValidatorInfo> { ... }
    fn into_iter(self) -> IntoIter<ValidatorInfo> { ... }
}
```

### Required Trait Implementations (C-COMMON-TRAITS)

All public types MUST implement:
- `Debug` - Always (C-DEBUG)
- `Clone` - If possible
- `PartialEq`, `Eq` - If equality makes sense
- `Hash` - If used as map keys
- `Default` - If sensible default exists
- `Serialize`, `Deserialize` - For network/storage types

### Error Handling (C-GOOD-ERR)

```rust
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ConsensusError {
    #[error("invalid block: {reason}")]
    InvalidBlock { reason: String },

    #[error("insufficient validators: need {required}, have {actual}")]
    InsufficientValidators { required: usize, actual: usize },

    #[error(transparent)]
    Network(#[from] NetworkError),
}
```

### Documentation (C-CRATE-DOC, C-EXAMPLE)

Every public item needs:
1. Summary line
2. Examples with `?` (not `unwrap`)
3. `# Errors` section if returns Result
4. `# Panics` section if can panic
5. `# Safety` section if unsafe

```rust
/// Validates a contribution claim against the network.
///
/// # Arguments
///
/// * `contribution` - The contribution to validate
/// * `validators` - Set of active validators
///
/// # Returns
///
/// Returns `Ok(points)` if valid, `Err` with reason if invalid.
///
/// # Errors
///
/// Returns [`ValidationError::InsufficientValidators`] if fewer than
/// `MIN_VALIDATORS` approve the contribution.
///
/// # Examples
///
/// ```
/// use dc_consensus::validate_contribution;
///
/// let points = validate_contribution(&contribution, &validators)?;
/// println!("Awarded {} points", points);
/// ```
pub fn validate_contribution(
    contribution: &Contribution,
    validators: &ValidatorSet,
) -> Result<u32, ValidationError> {
    // ...
}
```

### Type Safety (C-NEWTYPE, C-CUSTOM-TYPE)

Use newtypes for domain concepts:
```rust
// Good - distinct types
pub struct PeerId([u8; 32]);
pub struct ContributionId([u8; 32]);
pub struct BlockHash([u8; 32]);

// Avoid - raw arrays everywhere
fn process(peer: [u8; 32], contrib: [u8; 32]) // Confusing!
```

Avoid boolean parameters:
```rust
// Good - clear intent
enum ValidationMode { Strict, Lenient }
fn validate(mode: ValidationMode) { ... }

// Avoid - unclear meaning
fn validate(strict: bool) { ... }
```

### Builder Pattern (C-BUILDER)

For complex construction:
```rust
let config = NetworkConfig::builder()
    .listen_addr("/ip4/0.0.0.0/tcp/30333")
    .bootnodes(&bootstrap_peers)
    .max_peers(50)
    .build()?;
```

### Future Proofing (C-STRUCT-PRIVATE)

Structs should have private fields with constructors:
```rust
pub struct Contribution {
    id: ContributionId,        // Private
    contributor: PeerId,       // Private
    // ...
}

impl Contribution {
    pub fn new(...) -> Self { ... }
    pub fn id(&self) -> &ContributionId { &self.id }
}
```

### Send + Sync (C-SEND-SYNC)

Types should be `Send + Sync` where possible for async compatibility:
```rust
// Ensure thread-safety for async contexts
pub struct NetworkHandle {
    sender: mpsc::Sender<Command>,  // Send + Sync
}
```

---

## Subagent Matrix

| Agent | Command | Skills | Phase | Trigger |
|-------|---------|--------|-------|---------|
| Analyst | `/analyst` | Research, Requirements | 1 | Project start |
| PM | `/pm` | PRD, Backlog, MVP Scope | 2 | After analysis |
| Architect | `/architect` | System Design, APIs | 3 | After planning |
| **Rust Expert** | `/rust` | API Guidelines, Patterns, Reviews | All | Code quality |
| Scrum Master | `/sm` | Story Breakdown, Sprint Planning | 4 | Before sprint |
| Developer | `/dev` | Implementation, Tests | 4 | Per story |
| QA | `/qa` | Testing, Validation, Coverage | 4 | After development |
| Oracle | `/oracle` | GitHub API, Points | All | Continuous |
| Status | `/status` | Workflow Status, Metrics | All | Anytime |
| Next | `/next` | Phase Advancement | All | After completion |

---

## BMAD Workflow (4 Phases)

```
Analysis → Planning → Solutioning → Implementation
    ↓          ↓           ↓              ↓
 Research    PRD      Architecture    Code + Tests
 Vision     Epics      API Spec      Story by Story
           Stories    Data Model
```

| Phase | Agent | Status | Deliverables |
|-------|-------|--------|--------------|
| 1. Analysis | `/analyst` | Complete | README.md, Research |
| 2. Planning | `/pm` | In Progress | PRD, Epics, Stories |
| 3. Solutioning | `/architect` | Not Started | Architecture, APIs |
| 4. Implementation | `/sm` → `/dev` → `/qa` | Not Started | Code, Tests |

---

## Technology Stack

### Core Network (Rust)

| Component | Technology | Version |
|-----------|------------|---------|
| Language | Rust | 2024 Edition |
| Async Runtime | Tokio | 1.40 |
| Networking | libp2p | 0.54 |
| Storage | RocksDB | 0.22 |
| Serialization | borsh | 1.5 |
| Cryptography | ed25519-dalek | 2.1 |
| CLI | clap | 4.5 |
| Logging | tracing | 0.1 |

### Crate Structure

| Crate | Purpose |
|-------|---------|
| `dc-node` | CLI binary, entry point |
| `dc-core` | Types: Contribution, Identity, Block, Governance |
| `dc-consensus` | Proof of Contribution + Proof of Resource |
| `dc-network` | P2P: libp2p, DHT, Gossipsub |
| `dc-storage` | RocksDB persistence layer |
| `dc-oracle` | GitHub integration, contribution tracking |

---

## Contribution Model

### Categories & Weights

| Category | Weight | Examples |
|----------|--------|----------|
| Technical Work | 40% | Code, bugs, architecture |
| Community | 30% | Tutorials, translations |
| Strategy | 20% | Proposals, research |
| Ecosystem | 10% | Blog posts, integrations |

### Point Formula

```
Final Value = (Base Points × Quality × Impact) ÷ Hours
Minimum Floor: $45/hour equivalent
```

### Quality Multipliers (up to 3.9x)

| Factor | Bonus |
|--------|-------|
| Has tests | +0.5x |
| Has documentation | +0.3x |
| Review approvals | +0.2x each (max 3) |
| Improves coverage | +0.3x |
| CI passes | +0.2x |
| Good commits | +0.4x × quality |

---

## Build Commands

```bash
# Build all crates
cargo build --release

# Run tests
cargo test --all

# Lint with clippy
cargo clippy --all-targets --all-features -- -D warnings

# Format code
cargo fmt --all

# Check without building
cargo check --all

# Run node in dev mode
cargo run --bin dc-node -- --dev

# Generate docs
cargo doc --no-deps --open
```

---

## Definition of Done

### Story Level
- [ ] All acceptance criteria met
- [ ] Unit tests pass (`cargo test`)
- [ ] No clippy warnings (`cargo clippy`)
- [ ] Code formatted (`cargo fmt`)
- [ ] Docs updated if API changed
- [ ] PR reviewed and approved

### Code Quality Checklist (from Rust API Guidelines)
- [ ] All public types implement `Debug` (C-DEBUG)
- [ ] Common traits implemented (C-COMMON-TRAITS)
- [ ] Naming follows conventions (C-CASE)
- [ ] Conversions use `as_/to_/into_` (C-CONV)
- [ ] Examples use `?` not `unwrap` (C-QUESTION-MARK)
- [ ] Error types are meaningful (C-GOOD-ERR)
- [ ] Structs have private fields (C-STRUCT-PRIVATE)

---

## Conventional Commits

```
feat(network): implement peer discovery
fix(consensus): correct point calculation
docs(readme): update architecture diagram
test(core): add contribution validation tests
refactor(storage): optimize RocksDB queries
chore(deps): update libp2p to 0.54
```

---

## References

### Official Rust Resources
- [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/)
- [Rust API Guidelines Checklist](https://rust-lang.github.io/api-guidelines/checklist.html)
- [The Rust Programming Language](https://doc.rust-lang.org/book/)
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/)

### Project Documentation
- [Shared Economy Model](https://ed.databayt.org/en/docs/shared-economy)
- [Architecture Overview](https://ed.databayt.org/en/docs/architecture)

### Technical References
- [libp2p Documentation](https://docs.libp2p.io/)
- [Rust-libp2p](https://github.com/libp2p/rust-libp2p)
- [Tokio](https://tokio.rs/)
