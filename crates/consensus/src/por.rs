//! Proof of Resource (PoR)
//!
//! Validator selection weight based on compute/storage resources contributed.
//! Nodes that provide more resources to the network have more weight.

use crate::ValidatorInfo;

/// Resource contribution metrics
#[derive(Debug, Clone, Default)]
pub struct ResourceMetrics {
    /// Compute units contributed this epoch
    pub compute_contributed: u64,
    /// Storage byte-hours contributed
    pub storage_contributed: u64,
    /// Bandwidth bytes transferred
    pub bandwidth_contributed: u64,
    /// Uptime percentage (0.0 - 1.0)
    pub uptime: f64,
    /// Tasks completed successfully
    pub tasks_completed: u32,
    /// Task failure rate
    pub failure_rate: f64,
}

/// Calculate PoR weight for a node
pub fn calculate_por_weight(metrics: &ResourceMetrics) -> u64 {
    // Weighted sum of resource contributions
    let compute_weight = metrics.compute_contributed;
    let storage_weight = metrics.storage_contributed / 1_000_000; // Per MB-hour
    let bandwidth_weight = metrics.bandwidth_contributed / 1_000_000_000; // Per GB

    // Reliability multiplier
    let reliability = metrics.uptime * (1.0 - metrics.failure_rate);
    let reliability = reliability.max(0.1); // Minimum 10%

    // Task completion bonus
    let task_bonus = (metrics.tasks_completed as f64).sqrt() * 10.0;

    let base_weight = compute_weight + storage_weight + bandwidth_weight;
    let weight = (base_weight as f64) * reliability + task_bonus;

    weight as u64
}

/// Minimum resources required to be a validator
pub struct MinimumResourceRequirements {
    /// Minimum compute units
    pub min_compute: u64,
    /// Minimum storage (bytes)
    pub min_storage: u64,
    /// Minimum uptime
    pub min_uptime: f64,
}

impl Default for MinimumResourceRequirements {
    fn default() -> Self {
        Self {
            min_compute: 100,
            min_storage: 1_000_000_000, // 1 GB
            min_uptime: 0.9,            // 90%
        }
    }
}

impl MinimumResourceRequirements {
    /// Check if metrics meet minimum requirements
    pub fn meets_requirements(&self, metrics: &ResourceMetrics) -> bool {
        metrics.compute_contributed >= self.min_compute
            && metrics.storage_contributed >= self.min_storage
            && metrics.uptime >= self.min_uptime
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_por_weight_calculation() {
        let low_resources = ResourceMetrics {
            compute_contributed: 100,
            storage_contributed: 1_000_000,
            bandwidth_contributed: 100_000_000,
            uptime: 0.5,
            tasks_completed: 5,
            failure_rate: 0.2,
        };

        let high_resources = ResourceMetrics {
            compute_contributed: 10000,
            storage_contributed: 1_000_000_000,
            bandwidth_contributed: 100_000_000_000,
            uptime: 0.99,
            tasks_completed: 500,
            failure_rate: 0.01,
        };

        let low_weight = calculate_por_weight(&low_resources);
        let high_weight = calculate_por_weight(&high_resources);

        assert!(high_weight > low_weight * 10);
    }

    #[test]
    fn test_minimum_requirements() {
        let req = MinimumResourceRequirements::default();

        let good_metrics = ResourceMetrics {
            compute_contributed: 200,
            storage_contributed: 2_000_000_000,
            uptime: 0.95,
            ..Default::default()
        };

        let bad_metrics = ResourceMetrics {
            compute_contributed: 50,
            storage_contributed: 500_000_000,
            uptime: 0.8,
            ..Default::default()
        };

        assert!(req.meets_requirements(&good_metrics));
        assert!(!req.meets_requirements(&bad_metrics));
    }
}
