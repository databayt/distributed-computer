//! DC Core - Core types and traits for Distributed Computer
//!
//! This crate defines the fundamental data structures for justice-based
//! contribution tracking, including:
//!
//! - Contribution types and categories
//! - Point calculation formulas
//! - Identity and reputation
//! - Governance structures

pub mod contribution;
pub mod identity;
pub mod points;
pub mod governance;
pub mod block;
pub mod error;

pub use contribution::*;
pub use identity::*;
pub use points::*;
pub use governance::*;
pub use block::*;
pub use error::*;
