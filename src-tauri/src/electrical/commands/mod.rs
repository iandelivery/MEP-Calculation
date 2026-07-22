//! Tauri command handlers exposing the project store and calc engine to the
//! frontend via `invoke`.
//!
//! Every command returns `Result<T, String>` where the `Err` variant carries
//! the underlying error's `Display` string, so the frontend receives a
//! human-readable message. Rust argument names use `snake_case` and are
//! auto-converted to `camelCase` for JS by Tauri's default renaming — so
//! `circuit_id` is seen as `circuitId` on the JS side.

pub mod batch_commands;
pub mod calc_commands;
pub mod circuit_commands;
pub mod project_commands;
pub mod query_commands;
pub mod ref_commands;
pub mod slot_commands;
pub mod state;
pub mod tree_commands;

pub use batch_commands::{batch_delete_nodes, clone_subtree};
pub use calc_commands::{calc_load_classification, calc_panel, select_rating, select_wire_size};
pub use circuit_commands::{get_circuit, get_circuits_by_panel, update_circuit};
pub use project_commands::{
    close_project, get_project, new_project, open_project, save_project, save_project_as,
};
pub use query_commands::{
    enrich_derived_fields, get_downstream_fixtures, get_node_path, get_panel_direct_children,
    get_project_summary, get_refs_by_type, search_nodes, validate_project,
};
pub use ref_commands::{create_ref, delete_ref, update_ref};
pub use slot_commands::{assign_slot, get_panel_slot_overview, get_phase_balance, unassign_slot};
pub use state::default_state;
pub use tree_commands::{
    create_node, delete_node, get_node, get_tree, move_node, reorder_children, update_node,
};
