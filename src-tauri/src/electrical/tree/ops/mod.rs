//! Tree operations module.
//!
//! Re-exports all public operations from sub-modules so that external callers
//! (commands, tests) can continue to use `tree::op_name` without change.

mod batch;
mod circuit_ops;
mod clone;
mod crud;
pub(crate) mod helpers;
mod query;
mod ref_ops;
mod slot;

pub use batch::batch_delete_nodes;
pub use circuit_ops::{get_circuit, get_circuits_by_panel, update_circuit};
pub use clone::clone_subtree;
pub use crud::{create_node, delete_node, get_node, move_node, reorder_children, update_node};
pub use query::{
    enrich_derived_fields, get_downstream_fixtures, get_node_path, get_panel_direct_children,
    get_project_summary, get_refs_by_type, search_nodes, validate_project,
};
pub use ref_ops::{create_ref, delete_ref, get_ref_type, update_ref};
pub use slot::{assign_slot, get_panel_slot_overview, get_phase_balance, unassign_slot};
