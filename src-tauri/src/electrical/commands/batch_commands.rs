use tauri::State;

use crate::electrical::tree::{self, CloneSubtreeRequest};

use super::state::AppState;

/// Deep-clone a subtree (typical floor scenario). Returns the new root node ID.
#[tauri::command]
pub fn clone_subtree(
    state: State<'_, AppState>,
    req: CloneSubtreeRequest,
) -> Result<String, String> {
    let mut guard = state.project.lock().unwrap();
    let proj = guard
        .as_mut()
        .ok_or_else(|| "no project open".to_string())?;
    tree::clone_subtree(proj, req).map_err(|e| e.to_string())
}

/// Batch-delete multiple nodes (with cascade). Returns the total deleted count.
#[tauri::command]
pub fn batch_delete_nodes(
    state: State<'_, AppState>,
    node_ids: Vec<String>,
) -> Result<usize, String> {
    let mut guard = state.project.lock().unwrap();
    let proj = guard
        .as_mut()
        .ok_or_else(|| "no project open".to_string())?;
    tree::batch_delete_nodes(proj, &node_ids).map_err(|e| e.to_string())
}
