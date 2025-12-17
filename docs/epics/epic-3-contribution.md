# Epic 3: Contribution Tracking

**Status**: Planned (Partial Complete)
**Priority**: P0 (Critical Path)
**Sprint**: 3
**Total Points**: 2,800

---

## Overview

Implement the contribution tracking system that records, validates, and calculates points for all forms of work (code, community, strategy, ecosystem).

## Business Value

- Enables fair compensation for all contributors
- Creates immutable record of work
- Enforces anti-gaming rules
- Foundation for governance voting weight

## Success Criteria

1. Contributions are recorded immutably
2. Points are calculated correctly per formula
3. Anti-gaming rules prevent exploitation
4. Peer validation works for high-value claims
5. $45/hour minimum floor is enforced

---

## Stories

| ID | Name | Points | Status | Dependencies |
|----|------|--------|--------|--------------|
| 3.1 | Contribution types & categories | 500 | **Complete** | None |
| 3.2 | Point calculation engine | 800 | **Complete** | 3.1 |
| 3.3 | Anti-gaming rules | 600 | **Complete** | 3.2 |
| 3.4 | Peer validation | 500 | Planned | 3.3, Epic 1 |
| 3.5 | Contribution submission API | 400 | Planned | 3.4 |

---

## Technical Architecture

### Contribution Categories

| Category | Weight | Base Points |
|----------|--------|-------------|
| Technical Work | 40% | lines × complexity |
| Community | 30% | per action |
| Strategy | 20% | flat + variable |
| Ecosystem | 10% | viewership scaled |

### Point Formula

```rust
pub fn calculate_points(contribution: &Contribution) -> f32 {
    let base = calculate_base_points(&contribution.contribution_type);
    let quality = calculate_quality_multiplier(&contribution.metrics);
    let impact = calculate_impact_factor(&contribution);
    let hours = contribution.metrics.effort_hours;

    let raw_value = (base as f32 * quality * impact) / hours;

    // $45/hour floor
    let floor_value = 45.0 * hours;
    raw_value.max(floor_value)
}

pub fn calculate_quality_multiplier(metrics: &ContributionMetrics) -> f32 {
    let mut multiplier = 1.0;

    if metrics.has_tests { multiplier += 0.5; }
    if metrics.has_docs { multiplier += 0.3; }
    multiplier += metrics.review_approvals.min(3) as f32 * 0.2;
    if metrics.improves_coverage { multiplier += 0.3; }
    if metrics.ci_passes { multiplier += 0.2; }
    multiplier += metrics.commit_quality * 0.4;

    multiplier.min(3.9)  // Cap at 3.9x
}
```

### Anti-Gaming Rules

```rust
pub fn apply_anti_gaming_rules(
    contribution: &Contribution,
    identity: &Identity,
) -> Result<f32, AntiGamingViolation> {
    let mut multiplier = 1.0;

    // Young account: 0.5x
    if identity.account_age_days < 180 {
        multiplier *= 0.5;
    }

    // High velocity: flag for review
    if identity.recent_commits_today > 100 {
        return Err(AntiGamingViolation::HighVelocity);
    }

    // Code churn: -50%
    if contribution.metrics.churn_within_30_days {
        multiplier *= 0.5;
    }

    // Peer validation required for > 500 points
    if contribution.metrics.final_value > 500.0 {
        if contribution.validators.len() < 3 {
            return Err(AntiGamingViolation::ValidationRequired);
        }
    }

    Ok(multiplier)
}
```

---

## Already Implemented (dc-core)

The following are already implemented in `crates/dc-core/src/`:

1. **contribution.rs**: Contribution types, categories, data structures
2. **points.rs**: Point calculation engine with formula
3. **antigaming.rs**: Anti-gaming rule enforcement

Remaining work:
- Peer validation network protocol
- Contribution submission API

---

## References

- [Shared Economy Model](https://ed.databayt.org/en/docs/shared-economy)
- [CONTRIBUTING.md](../../CONTRIBUTING.md)
