//! Metric and binary prefix constants.
//!
//! - Metric prefixes are powers of 10, for example `KILO` = 10^3.
//! - Binary prefixes are powers of 2, for example `KIBI` = 2^10.

pub mod binary;
pub mod metric;

pub use binary::*;
pub use metric::*;
