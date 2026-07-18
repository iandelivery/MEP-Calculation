//! Electrical load-calculation engine.
//!
//! Orchestrates the existing value objects ([`LoadCalculation`], [`FixtureLoad`])
//! and the embedded lookup tables ([`crate::tables`]) into higher-level
//! calculations: resolving the calculation-time load classification of a
//! circuit, aggregating a panel's load, and selecting wire size / rating.
//!
//! All functions are pure (no I/O, no panics) and operate on an immutable
//! [`Project`](crate::project::Project) reference.

pub mod panel;
pub mod resolve;
pub mod select;
pub mod vo;

pub use panel::calc_panel;
pub use resolve::resolve_calc_load_class;
pub use select::{select_rating, select_wire_size};
pub use vo::CalcLoadClassificationVo;

#[cfg(test)]
mod tests;
