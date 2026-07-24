use tauri::State;

use crate::electrical::tree::{self, NodeData, PanelDirectChildren, ProjectSummary, RefListItem, RefType, TreeNode};

use super::state::AppState;

/// Populate derived fields (load_classification_ids, calculation_classification_id)
/// on all Panels and Transformers. Must be called before calculation commands.
#[tauri::command]
pub fn enrich_derived_fields(state: State<'_, AppState>) -> Result<(), String> {
    let mut guard = state.project.lock().unwrap();
    let proj = guard.as_mut().ok_or_else(|| "no project open".to_string())?;
    tree::enrich_derived_fields(proj).map_err(|e| e.to_string())
}

/// Validate the entire project: DAG integrity, PhaseInfo consistency,
/// and reference integrity. Returns all errors found.
#[tauri::command]
pub fn validate_project(state: State<'_, AppState>) -> Result<(), String> {
    let guard = state.project.lock().unwrap();
    let proj = guard.as_ref().ok_or_else(|| "no project open".to_string())?;
    match tree::validate_project(proj) {
        Ok(()) => Ok(()),
        Err(errors) => Err(serde_json::to_string(&errors).unwrap_or_else(|_| "validation errors".to_string())),
    }
}

/// Return all downstream fixture IDs from a given panel (recursive BFS).
#[tauri::command]
pub fn get_downstream_fixtures(state: State<'_, AppState>, panel_id: String) -> Result<Vec<String>, String> {
    let guard = state.project.lock().unwrap();
    let proj = guard.as_ref().ok_or_else(|| "no project open".to_string())?;
    Ok(tree::get_downstream_fixtures(proj, &panel_id))
}

/// Return all reference data entries of the given type (load classifications,
/// wire types, conduit types, or cable tray types). Sorted with system-defined
/// entries first, then by name.
#[tauri::command]
pub fn get_refs_by_type(
    state: State<'_, AppState>,
    ref_type: RefType,
) -> Result<Vec<RefListItem>, String> {
    let guard = state.project.lock().unwrap();
    let proj = guard
        .as_ref()
        .ok_or_else(|| "no project open".to_string())?;
    Ok(tree::get_refs_by_type(proj, ref_type))
}

/// Return a project-level summary (node counts and total device power).
#[tauri::command]
pub fn get_project_summary(state: State<'_, AppState>) -> Result<ProjectSummary, String> {
    let guard = state.project.lock().unwrap();
    let proj = guard
        .as_ref()
        .ok_or_else(|| "no project open".to_string())?;
    Ok(tree::get_project_summary(proj))
}

/// Return the path from root (transformer) to `node_id` as an ordered list of
/// `TreeNode` (root first, target last). Used for breadcrumb navigation.
#[tauri::command]
pub fn get_node_path(
    state: State<'_, AppState>,
    node_id: String,
) -> Result<Vec<TreeNode>, String> {
    let guard = state.project.lock().unwrap();
    let proj = guard
        .as_ref()
        .ok_or_else(|| "no project open".to_string())?;
    tree::get_node_path(proj, &node_id).map_err(|e| e.to_string())
}

/// Search nodes by name or mark substring (case-insensitive). Returns at most
/// 100 matches.
#[tauri::command]
pub fn search_nodes(
    state: State<'_, AppState>,
    query: String,
) -> Result<Vec<NodeData>, String> {
    let guard = state.project.lock().unwrap();
    let proj = guard
        .as_ref()
        .ok_or_else(|| "no project open".to_string())?;
    Ok(tree::search_nodes(proj, &query))
}

/// Return the direct children (panels and fixtures) of a panel, without
/// recursing into sub-panels.
#[tauri::command]
pub fn get_panel_direct_children(
    state: State<'_, AppState>,
    panel_id: String,
) -> Result<PanelDirectChildren, String> {
    let guard = state.project.lock().unwrap();
    let proj = guard
        .as_ref()
        .ok_or_else(|| "no project open".to_string())?;
    tree::get_panel_direct_children(proj, &panel_id).map_err(|e| e.to_string())
}
