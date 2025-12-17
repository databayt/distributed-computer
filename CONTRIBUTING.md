# Contributing to Distributed Computer

Thank you for your interest in contributing! This project practices what it preaches—**all contributions earn Hogwarts Coin (HWC)** based on our fair compensation model.

## Contribution Model

### Categories & Weights

| Category | Weight | Examples |
|----------|--------|----------|
| **Technical Work** | 40% | Code, bug fixes, architecture |
| **Community** | 30% | Tutorials, translations, issue help |
| **Strategy** | 20% | Feature proposals, research, audits |
| **Ecosystem** | 10% | Blog posts, integrations, education |

### Point Calculation

```
Final Value = (Base Points × Quality Multiplier × Impact Factor) ÷ Effort Hours

Minimum Floor: $45/hour equivalent (COCOMO standard)
```

### Quality Multipliers (up to 3.9x)

- Has tests: +0.5x
- Has documentation: +0.3x
- Review approvals: +0.2x per approval (up to 3)
- Improves coverage: +0.3x
- CI passes: +0.2x
- Good commit messages: +0.4x × quality

## Anti-Gaming Rules

To ensure fair compensation for genuine contributions:

| Rule | Trigger | Effect |
|------|---------|--------|
| Young Account | < 6 months old | 0.5x multiplier |
| High Velocity | > 100 commits/day | Flagged for review |
| Code Churn | Deleted within 30 days | -50% points |
| High Claim | > 500 points | Peer validation required |

## Getting Started

### Prerequisites

```bash
# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Add WASM target
rustup target add wasm32-unknown-unknown

# Install protobuf
# macOS
brew install protobuf
# Ubuntu
apt install protobuf-compiler
```

### Development Setup

```bash
# Clone the repository
git clone https://github.com/databayt/distributed-computer.git
cd distributed-computer

# Build
cargo build

# Run tests
cargo test --all

# Run lints
cargo clippy --all-targets --all-features

# Format code
cargo fmt --all
```

## Contribution Workflow

### 1. Find or Create an Issue

- Check issues labeled `good-first-issue` for beginners
- Create a new issue if your contribution isn't tracked
- Comment on the issue to claim it

### 2. Create a Branch

```bash
git checkout -b feat/your-feature
# or
git checkout -b fix/bug-description
```

### 3. Make Your Changes

- Follow the code style (run `cargo fmt`)
- Add tests for new functionality
- Update documentation as needed
- Ensure `cargo clippy` passes

### 4. Commit with Conventional Commits

```bash
git commit -m "feat(network): implement peer discovery"
git commit -m "fix(consensus): correct point calculation"
git commit -m "docs(readme): update architecture diagram"
```

Types: `feat`, `fix`, `docs`, `style`, `refactor`, `test`, `chore`

### 5. Submit Pull Request

- Reference the issue number
- Describe what you changed and why
- List any breaking changes
- Include test results

### 6. Claim Your Points

After your PR is merged:
1. Create a [Contribution Claim issue](../../issues/new?template=contribution.yml)
2. Link your PR
3. Provide metrics (lines, hours, complexity)
4. Wait for peer validation (if > 500 points)
5. Receive HWC to your wallet

## Code Standards

### Rust Style

```rust
// Use thiserror for errors
#[derive(Debug, thiserror::Error)]
pub enum MyError {
    #[error("Something went wrong: {0}")]
    Something(String),
}

// Use tracing for logging
use tracing::{info, warn, error};
info!(peer_id = %peer, "Connected");

// Document public APIs
/// Calculates points for a contribution.
///
/// # Arguments
/// * `contribution` - The contribution to calculate
///
/// # Returns
/// Final points after multipliers
pub fn calculate_points(contribution: &Contribution) -> u32 {
    // ...
}
```

### Testing

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_point_calculation() {
        let contribution = create_test_contribution();
        let points = calculate_points(&contribution);
        assert_eq!(points, 100);
    }

    #[tokio::test]
    async fn test_peer_discovery() {
        // Async tests
    }
}
```

### Documentation

- Every public function needs a doc comment
- Include examples for complex APIs
- Update README.md for user-facing changes
- Update CLAUDE.md for developer workflow changes

## Resource Contribution

You can also earn HWC by contributing device resources:

1. Create a [Resource Contribution issue](../../issues/new?template=resource.yml)
2. Run `dc-node` on your device
3. Earn rewards based on:
   - Uptime percentage
   - Resources provided (compute, storage, bandwidth)
   - Device reliability tier

## Community Guidelines

- Be respectful and inclusive
- Give constructive feedback
- Help others learn
- Report issues responsibly
- Celebrate contributions of all sizes

## Questions?

- Open a [Discussion](../../discussions)
- Check existing [Issues](../../issues)
- Read the [Documentation](https://ed.databayt.org/en/docs)

---

**Remember**: Every contribution matters. Whether it's a typo fix or a major feature, you're helping build a more just future for open source.

*Every device is a node. Every contribution is valued. Every contributor is a CEO.*
