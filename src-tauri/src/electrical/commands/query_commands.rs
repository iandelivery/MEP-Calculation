use tauri::State;

use crate::electrical::tree;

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
