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
pub use model::{
    CloneSubtreeRequest, CreateNodeRequest, CreateRefRequest, NodeData, NodeType,
    PanelDirectChildren, PanelSlotOverview, PatchCircuit, PatchNode, PatchRef, PhaseBalance,
    ProjectSummary, RefListItem, RefType, SlotInfo, TreeNode, ValidationError,
};
pub use ops::{
    assign_slot, batch_delete_nodes, clone_subtree, create_node, create_ref, delete_node,
    delete_ref, enrich_derived_fields, get_circuit, get_circuits_by_panel, get_downstream_fixtures,
    get_node, get_node_path, get_panel_direct_children, get_panel_slot_overview, get_phase_balance,
    get_project_summary, get_ref_type, get_refs_by_type, move_node, reorder_children, search_nodes,
    unassign_slot, update_circuit, update_node, update_ref, validate_project,
};
