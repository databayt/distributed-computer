# Epic 2: Consensus Implementation

**Status**: Planned
**Priority**: P0 (Critical Path)
**Sprint**: 2
**Total Points**: 4,100

---

## Overview

Implement the hybrid Proof of Contribution (PoC) + Proof of Resource (PoR) + Stake consensus mechanism that determines validator selection and block production.

## Business Value

- Enables fair validator selection based on contribution history
- Rewards resource providers (compute, storage, bandwidth)
- Prevents plutocratic control (stake is only 20%)
- Creates immutable record of contributions

## Success Criteria

1. Blocks are produced at target interval (6 seconds)
2. Validator selection is weighted correctly (50% PoC, 30% PoR, 20% Stake)
3. Blocks achieve finality after 3 confirmations
4. Rewards are distributed correctly

---

## Stories

| ID | Name | Points | Status | Dependencies |
|----|------|--------|--------|--------------|
| 2.1 | Block structure | 400 | Planned | Epic 1 |
| 2.2 | PoC weight calculation | 600 | Planned | 2.1 |
| 2.3 | PoR weight calculation | 600 | Planned | 2.1 |
| 2.4 | Validator selection | 500 | Planned | 2.2, 2.3 |
| 2.5 | Block production | 700 | Planned | 2.4 |
| 2.6 | Finality rules | 400 | Planned | 2.5 |
| 2.7 | Validator rewards | 300 | Planned | 2.6 |
| 2.8 | Consensus tests | 600 | Planned | 2.1-2.7 |

---

## Technical Architecture

### Consensus Formula

```rust
pub fn calculate_validator_weight(
    poc_score: u64,    // Historical contribution points
    por_score: u64,    // Resource provision score
    stake: u64,        // Staked HWC tokens
) -> u64 {
    let poc_weight = poc_score * 50 / 100;  // 50%
    let por_weight = por_score * 30 / 100;  // 30%
    let stake_weight = stake * 20 / 100;    // 20%

    poc_weight + por_weight + stake_weight
}
```

### Block Structure

```rust
pub struct Block {
    pub header: BlockHeader,
    pub contributions: Vec<Contribution>,
    pub resource_proofs: Vec<ResourceProof>,
    pub governance_actions: Vec<GovernanceAction>,
}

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

### Finality Rules

- Blocks are final after 3 confirmations (18 seconds)
- Max reorg depth: 10 blocks
- Validators who sign conflicting blocks are slashed

---

## References

- [Proof of Stake FAQ](https://ethereum.org/en/developers/docs/consensus-mechanisms/pos/)
- [docs/architecture.md](../architecture.md)
