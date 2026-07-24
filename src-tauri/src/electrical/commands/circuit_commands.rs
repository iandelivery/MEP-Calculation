use tauri::State;

use crate::electrical::entities::Circuit;
use crate::electrical::tree::{self, PatchCircuit};

use super::state::AppState;

/// Return the full Circuit entity by ID.
#[tauri::command]
pub fn get_circuit(state: State<'_, AppState>, circuit_id: String) -> Result<Circuit, String> {
    let guard = state.project.lock().unwrap();
    let proj = guard.as_ref().ok_or_else(|| "no project open".to_string())?;
    tree::get_circuit(proj, &circuit_id).map_err(|e| e.to_string())
}

/// Return all Circuits whose source_panel_id matches panel_id.
#[tauri::command]
pub fn get_circuits_by_panel(state: State<'_, AppState>, panel_id: String) -> Result<Vec<Circuit>, String> {
    let guard = state.project.lock().unwrap();
    let proj = guard.as_ref().ok_or_else(|| "no project open".to_string())?;
    Ok(tree::get_circuits_by_panel(proj, &panel_id))
}

/// Update a Circuit's business fields (code, breaker_spec, wiring_spec, etc.).
#[tauri::command]
pub fn update_circuit(state: State<'_, AppState>, circuit_id: String, patch: PatchCircuit) -> Result<(), String> {
    let mut guard = state.project.lock().unwrap();
    let proj = guard.as_mut().ok_or_else(|| "no project open".to_string())?;
    tree::update_circuit(proj, &circuit_id, patch).map_err(|e| e.to_string())
}
