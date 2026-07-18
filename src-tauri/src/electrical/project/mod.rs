//! Project persistence module.
//!
//! Serializes a [`Project`] to disk as pretty-printed JSON and validates
//! that the panel-to-panel circuit graph is a DAG (no cycles).

mod dag;
mod error;
mod model;
mod persistence;

pub use dag::validate_dag;
pub use error::ProjectError;
pub use model::{Project, SUPPORTED_SCHEMA_VERSION};
pub use persistence::{close, open, save, save_as};

#[cfg(test)]
mod tests;
