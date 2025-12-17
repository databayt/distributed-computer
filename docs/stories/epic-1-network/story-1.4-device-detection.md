# Story 1.4: Device Type Detection

**Epic**: 1 - P2P Network Foundation
**Status**: Planned
**Points**: 300
**Sprint**: 1

---

## Context

Different devices have different capabilities. A server can do more than a mobile phone. We need to detect device capabilities to assign appropriate tasks, set expectations for uptime, and calculate resource contribution scores.

## Acceptance Criteria

- [ ] Detect CPU cores and speed
- [ ] Detect available RAM
- [ ] Detect available storage
- [ ] Detect network bandwidth (estimated)
- [ ] Assign device tier (Server/Desktop/Laptop/Tablet/Mobile)
- [ ] Expose capabilities to network via Identify protocol
- [ ] Tests for tier assignment logic

## Technical Notes

### Device Tiers

| Tier | Type | Min CPU | Min RAM | Min Storage | Uptime Expectation |
|------|------|---------|---------|-------------|-------------------|
| 5 | Server | 4+ cores | 16GB+ | 500GB+ | 99%+ |
| 4 | Desktop | 4+ cores | 8GB+ | 200GB+ | 80%+ |
| 3 | Laptop | 2+ cores | 4GB+ | 100GB+ | 50%+ |
| 2 | Tablet | 2+ cores | 2GB+ | 32GB+ | 30%+ |
| 1 | Mobile | 1+ core | 1GB+ | 8GB+ | 10%+ |

### Capability Detection

```rust
use sysinfo::{System, SystemExt, CpuExt, DiskExt};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceCapabilities {
    pub tier: DeviceTier,
    pub cpu_cores: u32,
    pub cpu_speed_mhz: u32,
    pub ram_gb: f32,
    pub storage_available_gb: f32,
    pub gpu: Option<GpuInfo>,
    pub estimated_bandwidth_mbps: u32,
}

pub fn detect_capabilities() -> DeviceCapabilities {
    let mut sys = System::new_all();
    sys.refresh_all();

    let cpu_cores = sys.cpus().len() as u32;
    let ram_gb = sys.total_memory() as f32 / 1024.0 / 1024.0 / 1024.0;
    let storage_gb = sys.disks().iter()
        .map(|d| d.available_space())
        .sum::<u64>() as f32 / 1024.0 / 1024.0 / 1024.0;

    let tier = assign_tier(cpu_cores, ram_gb, storage_gb);

    DeviceCapabilities {
        tier,
        cpu_cores,
        cpu_speed_mhz: sys.cpus().first().map(|c| c.frequency() as u32).unwrap_or(0),
        ram_gb,
        storage_available_gb: storage_gb,
        gpu: detect_gpu(),
        estimated_bandwidth_mbps: estimate_bandwidth(),
    }
}

pub fn assign_tier(cores: u32, ram_gb: f32, storage_gb: f32) -> DeviceTier {
    if cores >= 4 && ram_gb >= 16.0 && storage_gb >= 500.0 {
        DeviceTier::Server
    } else if cores >= 4 && ram_gb >= 8.0 && storage_gb >= 200.0 {
        DeviceTier::Desktop
    } else if cores >= 2 && ram_gb >= 4.0 && storage_gb >= 100.0 {
        DeviceTier::Laptop
    } else if cores >= 2 && ram_gb >= 2.0 && storage_gb >= 32.0 {
        DeviceTier::Tablet
    } else {
        DeviceTier::Mobile
    }
}
```

### Network Advertisement

```rust
// Include capabilities in Identify protocol
impl NetworkBehaviour {
    pub fn advertise_capabilities(&mut self, caps: &DeviceCapabilities) {
        // Encode capabilities and include in identify info
        let encoded = bincode::serialize(caps).unwrap();
        self.identify.push_info(encoded);
    }
}
```

### Dependencies

```toml
[dependencies]
sysinfo = "0.30"
```

## Files to Modify

| File | Action |
|------|--------|
| `crates/dc-core/Cargo.toml` | Add sysinfo dependency |
| `crates/dc-core/src/device.rs` | Device detection logic |
| `crates/dc-core/src/lib.rs` | Export device module |
| `crates/dc-network/src/behaviour.rs` | Advertise capabilities |

## Dependencies

- Story 1.1 (libp2p setup)

## Definition of Done

- [ ] All acceptance criteria met
- [ ] Correct tier assignment on test devices
- [ ] Capabilities visible to peers
- [ ] Tests cover edge cases
- [ ] Documentation for device tiers

---

## Implementation Checklist

1. [ ] Add sysinfo to dc-core
2. [ ] Create `device.rs` in dc-core
3. [ ] Implement capability detection
4. [ ] Implement tier assignment
5. [ ] Add GPU detection (optional)
6. [ ] Integrate with Identify protocol
7. [ ] Write unit tests
8. [ ] Test on different device types
