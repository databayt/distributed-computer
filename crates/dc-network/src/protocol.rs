//! Network protocol definitions

/// Protocol version
pub const PROTOCOL_VERSION: &str = "/dc/1.0.0";

/// Request-response protocol for direct peer communication
pub const REQ_RES_PROTOCOL: &str = "/dc/req-res/1.0.0";

/// Block sync protocol
pub const BLOCK_SYNC_PROTOCOL: &str = "/dc/block-sync/1.0.0";

/// State sync protocol (for new nodes)
pub const STATE_SYNC_PROTOCOL: &str = "/dc/state-sync/1.0.0";

/// Task distribution protocol
pub const TASK_PROTOCOL: &str = "/dc/task/1.0.0";
