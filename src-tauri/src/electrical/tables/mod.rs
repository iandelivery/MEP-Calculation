//! Lookup tables for electrical calculations.
//!
//! Tables are embedded at compile time via `include_str!` and parsed once
//! into `LazyLock` statics. The JSON sources are validated by `build.rs`
//! before the crate compiles, so a failed parse here is a build-time bug.

mod rating;
mod wire_size;

pub use rating::{rating_lookup, rating_table, RatingEntry};
pub use wire_size::{wire_size_lookup, wire_size_table, WireSizeCalcTable, WireSizeEntry};
