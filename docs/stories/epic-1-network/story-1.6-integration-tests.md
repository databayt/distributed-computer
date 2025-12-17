# Story 1.6: Integration Tests

**Epic**: 1 - P2P Network Foundation
**Status**: Planned
**Points**: 500
**Sprint**: 1

---

## Context

Integration tests verify that all network components work together correctly. These tests are critical for confidence in the network layer before building higher-level features.

## Acceptance Criteria

- [ ] Multi-node test harness created
- [ ] Peer discovery test (nodes find each other)
- [ ] Message propagation test (gossipsub)
- [ ] NAT simulation test
- [ ] Bootstrap failure recovery test
- [ ] CI/CD integration with GitHub Actions
- [ ] Test coverage report generated

## Technical Notes

### Test Harness

```rust
// tests/network_integration.rs

use dc_network::{NetworkService, NetworkConfig};
use std::time::Duration;
use tokio::time::timeout;

/// Spawns multiple nodes for testing
pub struct TestNetwork {
    nodes: Vec<NetworkService>,
}

impl TestNetwork {
    pub async fn new(count: usize) -> Self {
        let mut nodes = Vec::with_capacity(count);

        for i in 0..count {
            let config = NetworkConfig {
                port: 30333 + i as u16,
                bootstrap: if i == 0 { vec![] } else {
                    vec![nodes[0].local_addr().clone()]
                },
                ..Default::default()
            };

            let node = NetworkService::new(config).await.unwrap();
            nodes.push(node);
        }

        // Wait for connections
        tokio::time::sleep(Duration::from_secs(2)).await;

        Self { nodes }
    }

    pub fn node(&self, index: usize) -> &NetworkService {
        &self.nodes[index]
    }
}

impl Drop for TestNetwork {
    fn drop(&mut self) {
        for node in &mut self.nodes {
            node.shutdown();
        }
    }
}
```

### Test Cases

```rust
#[tokio::test]
async fn test_peer_discovery() {
    let network = TestNetwork::new(3).await;

    // All nodes should discover each other
    for node in &network.nodes {
        let peers = node.connected_peers().await;
        assert!(peers.len() >= 2, "Node should have at least 2 peers");
    }
}

#[tokio::test]
async fn test_message_propagation() {
    let network = TestNetwork::new(5).await;

    // Node 0 publishes a message
    let message = b"test message".to_vec();
    network.node(0).publish("/dc/test/1.0", message.clone()).await.unwrap();

    // All other nodes should receive it
    for i in 1..5 {
        let received = timeout(
            Duration::from_secs(5),
            network.node(i).receive_message("/dc/test/1.0"),
        ).await.unwrap().unwrap();

        assert_eq!(received.data, message);
    }
}

#[tokio::test]
async fn test_bootstrap_recovery() {
    // Start bootstrap node
    let bootstrap = NetworkService::new(NetworkConfig {
        port: 30333,
        ..Default::default()
    }).await.unwrap();

    // Start client that connects to bootstrap
    let client = NetworkService::new(NetworkConfig {
        port: 30334,
        bootstrap: vec![bootstrap.local_addr().clone()],
        ..Default::default()
    }).await.unwrap();

    // Verify connection
    assert!(!client.connected_peers().await.is_empty());

    // Shutdown bootstrap
    drop(bootstrap);

    // Client should handle gracefully
    tokio::time::sleep(Duration::from_secs(2)).await;

    // Client is still running (though isolated)
    assert!(client.is_running());
}

#[tokio::test]
async fn test_device_capabilities_exchange() {
    let network = TestNetwork::new(2).await;

    // Get peer capabilities
    let peer_id = network.node(0).connected_peers().await[0];
    let caps = network.node(1).get_peer_capabilities(&peer_id).await.unwrap();

    // Should have valid capabilities
    assert!(caps.cpu_cores > 0);
    assert!(caps.ram_gb > 0.0);
}
```

### CI Configuration

```yaml
# .github/workflows/test.yml
name: Tests

on: [push, pull_request]

jobs:
  test:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
      - uses: Swatinem/rust-cache@v2

      - name: Run unit tests
        run: cargo test --all

      - name: Run integration tests
        run: cargo test --test '*' -- --test-threads=1

      - name: Generate coverage
        run: |
          cargo install cargo-llvm-cov
          cargo llvm-cov --all --lcov --output-path lcov.info

      - name: Upload coverage
        uses: codecov/codecov-action@v3
        with:
          files: lcov.info
```

## Files to Create/Modify

| File | Action |
|------|--------|
| `tests/network_integration.rs` | Integration tests |
| `tests/common/mod.rs` | Test utilities |
| `.github/workflows/test.yml` | CI configuration |
| `Cargo.toml` | Add dev-dependencies |

## Dependencies

- Stories 1.1-1.5 (all previous stories)

## Definition of Done

- [ ] All acceptance criteria met
- [ ] All tests pass locally
- [ ] CI pipeline green
- [ ] Coverage > 70% for dc-network
- [ ] Tests documented
- [ ] Performance benchmarks added

---

## Implementation Checklist

1. [ ] Create `tests/` directory structure
2. [ ] Implement TestNetwork harness
3. [ ] Write peer discovery test
4. [ ] Write message propagation test
5. [ ] Write bootstrap recovery test
6. [ ] Write device capabilities test
7. [ ] Create GitHub Actions workflow
8. [ ] Set up coverage reporting
9. [ ] Add performance benchmarks
10. [ ] Document test running instructions
