use tauri::State;

use crate::electrical::tree::{self, CreateRefRequest, PatchRef};

use super::state::AppState;

/// Create a new reference data entry (LoadClassification, WireType, ConduitType, or CableTrayType).
#[tauri::command]
pub fn create_ref(state: State<'_, AppState>, req: CreateRefRequest) -> Result<String, String> {
    let mut guard = state.project.lock().unwrap();
    let proj = guard.as_mut().ok_or_else(|| "no project open".to_string())?;
    tree::create_ref(proj, req).map_err(|e| e.to_string())
}

/// Update a reference data entry. System-defined entries' core fields cannot be modified.
#[tauri::command]
pub fn update_ref(state: State<'_, AppState>, ref_id: String, patch: PatchRef) -> Result<(), String> {
    let mut guard = state.project.lock().unwrap();
    let proj = guard.as_mut().ok_or_else(|| "no project open".to_string())?;
    tree::update_ref(proj, &ref_id, patch).map_err(|e| e.to_string())
}

/// Delete a reference data entry. System-defined entries and entries in use cannot be deleted.
#[tauri::command]
pub fn delete_ref(state: State<'_, AppState>, ref_id: String) -> Result<(), String> {
    let mut guard = state.project.lock().unwrap();
    let proj = guard.as_mut().ok_or_else(|| "no project open".to_string())?;
    tree::delete_ref(proj, &ref_id).map_err(|e| e.to_string())
}
