//! Tree CRUD module — provides tree-structured data access and manipulation
//! for the frontend tree UI.
//!
//! The module builds a nested [`TreeNode`] tree from the flat
//! [`Project`](crate::electrical::project::Project) arrays and exposes
//! CRUD + hierarchy operations (create, delete, move, update, reorder).

pub mod builder;
pub mod error;
pub mod model;
pub mod ops;

#[cfg(test)]
mod tests;

pub use builder::build_tree;
pub use error::TreeError;
pub use model::{CreateNodeRequest, NodeData, NodeType, PatchNode, TreeNode};
pub use ops::{create_node, delete_node, get_node, move_node, reorder_children, update_node};
