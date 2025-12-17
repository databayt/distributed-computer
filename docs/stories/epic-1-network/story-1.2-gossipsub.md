# Story 1.2: Gossipsub Implementation

**Epic**: 1 - P2P Network Foundation
**Status**: Planned
**Points**: 600
**Sprint**: 1

---

## Context

Gossipsub is the publish-subscribe protocol for broadcasting messages across the network. This enables contribution announcements, block propagation, and governance messages to reach all interested peers efficiently.

## Acceptance Criteria

- [ ] Gossipsub protocol added to network behaviour
- [ ] Three topics created:
  - `/dc/contributions/1.0`
  - `/dc/blocks/1.0`
  - `/dc/governance/1.0`
- [ ] Topic subscription working
- [ ] Message broadcast between 3+ peers
- [ ] Message validation hooks configured
- [ ] Duplicate message detection
- [ ] Tests for pub/sub functionality

## Technical Notes

### Gossipsub Configuration

```rust
use libp2p::gossipsub::{
    Behaviour, Config, IdentTopic, Message, MessageAuthenticity,
    ValidationMode,
};

pub fn create_gossipsub(key: &identity::Keypair) -> Behaviour {
    let config = Config::default();

    let mut gossipsub = Behaviour::new(
        MessageAuthenticity::Signed(key.clone()),
        config,
    ).expect("Valid config");

    // Subscribe to topics
    gossipsub.subscribe(&IdentTopic::new("/dc/contributions/1.0")).unwrap();
    gossipsub.subscribe(&IdentTopic::new("/dc/blocks/1.0")).unwrap();
    gossipsub.subscribe(&IdentTopic::new("/dc/governance/1.0")).unwrap();

    gossipsub
}
```

### Message Types

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum GossipMessage {
    // Contribution announcements
    NewContribution(Contribution),
    ContributionValidated { id: [u8; 32], validators: Vec<PublicKey> },

    // Block propagation
    NewBlock(Block),
    BlockVote { hash: [u8; 32], validator: PublicKey, vote: bool },

    // Governance
    NewProposal(Proposal),
    ProposalVote { id: [u8; 32], voter: PublicKey, vote: Vote },
}
```

### Validation

```rust
impl Behaviour {
    pub fn validate_message(&self, msg: &Message) -> ValidationResult {
        // Deserialize and validate
        match bincode::deserialize::<GossipMessage>(&msg.data) {
            Ok(gossip_msg) => {
                // Validate signature, format, etc.
                ValidationResult::Accept
            }
            Err(_) => ValidationResult::Reject,
        }
    }
}
```

## Files to Modify

| File | Action |
|------|--------|
| `crates/dc-network/Cargo.toml` | Add gossipsub feature |
| `crates/dc-network/src/behaviour.rs` | Add gossipsub to behaviour |
| `crates/dc-network/src/gossip.rs` | Create gossip module |
| `crates/dc-network/src/messages.rs` | Define message types |
| `crates/dc-network/src/lib.rs` | Export new modules |

## Dependencies

- Story 1.1 (libp2p setup)

## Definition of Done

- [ ] All acceptance criteria met
- [ ] Unit tests pass
- [ ] Integration test with 3+ nodes
- [ ] Messages propagate within 2 seconds
- [ ] No duplicate processing
- [ ] Clippy clean, formatted

---

## Implementation Checklist

1. [ ] Add gossipsub to Cargo.toml features
2. [ ] Create `gossip.rs` with configuration
3. [ ] Create `messages.rs` with GossipMessage enum
4. [ ] Add Gossipsub to NetworkBehaviour
5. [ ] Implement topic subscription
6. [ ] Add message validation
7. [ ] Write unit tests
8. [ ] Integration test with multiple nodes
