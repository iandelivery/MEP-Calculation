use tauri::State;

use crate::electrical::tree::{self, CreateNodeRequest, NodeData, PatchNode, TreeNode};

use super::state::AppState;

/// Build and return the complete tree from the currently open project.
#[tauri::command]
pub fn get_tree(state: State<'_, AppState>) -> Result<Vec<TreeNode>, String> {
    let guard = state.project.lock().unwrap();
    let proj = guard
        .as_ref()
        .ok_or_else(|| "no project open".to_string())?;
    Ok(tree::build_tree(proj))
}

/// Create a new node and (for Panel/Fixture) auto-create a Circuit edge.
/// Returns the new node's UUID.
#[tauri::command]
pub fn create_node(
    state: State<'_, AppState>,
    req: CreateNodeRequest,
) -> Result<String, String> {
    let mut guard = state.project.lock().unwrap();
    let proj = guard
        .as_mut()
        .ok_or_else(|| "no project open".to_string())?;
    tree::create_node(proj, req).map_err(|e| e.to_string())
}

/// Return the full entity data for a single node.
#[tauri::command]
pub fn get_node(state: State<'_, AppState>, node_id: String) -> Result<NodeData, String> {
    let guard = state.project.lock().unwrap();
    let proj = guard
        .as_ref()
        .ok_or_else(|| "no project open".to_string())?;
    tree::get_node(proj, &node_id).map_err(|e| e.to_string())
}

/// Apply a full-field patch to the node identified by `node_id`.
#[tauri::command]
pub fn update_node(
    state: State<'_, AppState>,
    node_id: String,
    patch: PatchNode,
) -> Result<(), String> {
    let mut guard = state.project.lock().unwrap();
    let proj = guard
        .as_mut()
        .ok_or_else(|| "no project open".to_string())?;
    tree::update_node(proj, &node_id, patch).map_err(|e| e.to_string())
}

/// Cascade-delete a node and all its descendants.
#[tauri::command]
pub fn delete_node(state: State<'_, AppState>, node_id: String) -> Result<(), String> {
    let mut guard = state.project.lock().unwrap();
    let proj = guard
        .as_mut()
        .ok_or_else(|| "no project open".to_string())?;
    tree::delete_node(proj, &node_id).map_err(|e| e.to_string())
}

/// Move a node to a new parent (updates the Circuit edge).
#[tauri::command]
pub fn move_node(
    state: State<'_, AppState>,
    node_id: String,
    new_parent_id: String,
) -> Result<(), String> {
    let mut guard = state.project.lock().unwrap();
    let proj = guard
        .as_mut()
        .ok_or_else(|| "no project open".to_string())?;
    tree::move_node(proj, &node_id, &new_parent_id).map_err(|e| e.to_string())
}

/// Reorder the children of `parent_id` to match `ordered_ids`.
#[tauri::command]
pub fn reorder_children(
    state: State<'_, AppState>,
    parent_id: String,
    ordered_ids: Vec<String>,
) -> Result<(), String> {
    let mut guard = state.project.lock().unwrap();
    let proj = guard
        .as_mut()
        .ok_or_else(|| "no project open".to_string())?;
    tree::reorder_children(proj, &parent_id, ordered_ids).map_err(|e| e.to_string())
}
