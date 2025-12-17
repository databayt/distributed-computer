//! Resource contribution and task scheduling
//!
//! Manages distributed computing resources across the network:
//! - Resource announcement
//! - Task scheduling
//! - Result verification

use serde::{Deserialize, Serialize};
use borsh::{BorshDeserialize, BorshSerialize};

/// A distributed computing task
#[derive(Debug, Clone, Serialize, Deserialize, BorshSerialize, BorshDeserialize)]
pub struct ComputeTask {
    /// Unique task ID
    pub id: [u8; 32],
    /// Task creator
    pub creator: [u8; 32],
    /// Type of computation
    pub task_type: TaskType,
    /// WASM bytecode hash (stored in network)
    pub code_hash: [u8; 32],
    /// Input data hash
    pub input_hash: [u8; 32],
    /// Compute units required (estimated)
    pub compute_required: u64,
    /// Memory required (bytes)
    pub memory_required: u64,
    /// Deadline (Unix timestamp)
    pub deadline: i64,
    /// Reward in points
    pub reward_points: u32,
    /// Minimum replication factor
    pub replication: u8,
    /// Status
    pub status: TaskStatus,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, BorshSerialize, BorshDeserialize)]
pub enum TaskType {
    /// General WASM execution
    WasmExecution,
    /// Build/compilation task
    Build,
    /// Test execution
    Test,
    /// Data processing
    DataProcessing,
    /// Machine learning inference
    MLInference,
    /// Rendering
    Render,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, BorshSerialize, BorshDeserialize)]
pub enum TaskStatus {
    /// Waiting for executors
    Pending,
    /// Being executed
    Running,
    /// Completed successfully
    Completed,
    /// Failed
    Failed,
    /// Cancelled
    Cancelled,
}

/// Result of a compute task
#[derive(Debug, Clone, Serialize, Deserialize, BorshSerialize, BorshDeserialize)]
pub struct TaskResult {
    /// Task ID
    pub task_id: [u8; 32],
    /// Executor who completed it
    pub executor: [u8; 32],
    /// Output hash
    pub output_hash: [u8; 32],
    /// Actual compute units used
    pub compute_used: u64,
    /// Execution time (ms)
    pub execution_time_ms: u64,
    /// Proof of execution (for verification)
    pub execution_proof: Vec<u8>,
    /// Executor signature
    pub signature: [u8; 64],
}

/// Resource contribution record
#[derive(Debug, Clone, Serialize, Deserialize, BorshSerialize, BorshDeserialize)]
pub struct ResourceContribution {
    /// Contributor public key
    pub contributor: [u8; 32],
    /// Time period (start timestamp)
    pub period_start: i64,
    /// Time period (end timestamp)
    pub period_end: i64,
    /// Compute units contributed
    pub compute_contributed: u64,
    /// Storage byte-hours contributed
    pub storage_contributed: u64,
    /// Bandwidth bytes contributed
    pub bandwidth_contributed: u64,
    /// Uptime percentage during period
    pub uptime: f64,
    /// Points earned from resources
    pub points_earned: u32,
}

/// Scheduler for distributing tasks to nodes
pub struct TaskScheduler {
    /// Pending tasks waiting for execution
    pending_tasks: Vec<ComputeTask>,
    /// Tasks currently running
    running_tasks: Vec<(ComputeTask, [u8; 32])>, // (task, executor)
}

impl TaskScheduler {
    pub fn new() -> Self {
        Self {
            pending_tasks: Vec::new(),
            running_tasks: Vec::new(),
        }
    }

    /// Submit a new task
    pub fn submit_task(&mut self, task: ComputeTask) {
        self.pending_tasks.push(task);
    }

    /// Get tasks suitable for a node's capabilities
    pub fn get_tasks_for_node(
        &self,
        compute_available: u64,
        memory_available: u64,
    ) -> Vec<&ComputeTask> {
        self.pending_tasks
            .iter()
            .filter(|t| {
                t.status == TaskStatus::Pending
                    && t.compute_required <= compute_available
                    && t.memory_required <= memory_available
            })
            .collect()
    }

    /// Assign task to executor
    pub fn assign_task(&mut self, task_id: [u8; 32], executor: [u8; 32]) -> Option<ComputeTask> {
        if let Some(pos) = self.pending_tasks.iter().position(|t| t.id == task_id) {
            let mut task = self.pending_tasks.remove(pos);
            task.status = TaskStatus::Running;
            self.running_tasks.push((task.clone(), executor));
            Some(task)
        } else {
            None
        }
    }

    /// Complete a task
    pub fn complete_task(&mut self, task_id: [u8; 32], _result: TaskResult) {
        if let Some(pos) = self.running_tasks.iter().position(|(t, _)| t.id == task_id) {
            let (mut task, _) = self.running_tasks.remove(pos);
            task.status = TaskStatus::Completed;
            // Result would be stored and verified
        }
    }
}

impl Default for TaskScheduler {
    fn default() -> Self {
        Self::new()
    }
}
