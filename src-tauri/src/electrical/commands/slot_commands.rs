use tauri::State;

use crate::electrical::tree::{self, PanelSlotOverview, PhaseBalance};

use super::state::AppState;

/// Assign a circuit to a panel slot (1-indexed). Auto-reassigns if the circuit
/// already has a slot assignment.
#[tauri::command]
pub fn assign_slot(
    state: State<'_, AppState>,
    circuit_id: String,
    slot_index: u32,
) -> Result<(), String> {
    let mut guard = state.project.lock().unwrap();
    let proj = guard
        .as_mut()
        .ok_or_else(|| "no project open".to_string())?;
    tree::assign_slot(proj, &circuit_id, slot_index).map_err(|e| e.to_string())
}

/// Clear a circuit's slot assignment. Idempotent — returns `Ok(())` if the
/// circuit has no slot.
#[tauri::command]
pub fn unassign_slot(
    state: State<'_, AppState>,
    circuit_id: String,
) -> Result<(), String> {
    let mut guard = state.project.lock().unwrap();
    let proj = guard
        .as_mut()
        .ok_or_else(|| "no project open".to_string())?;
    tree::unassign_slot(proj, &circuit_id).map_err(|e| e.to_string())
}

/// Return the full slot overview (1..=max) for a panel, including occupancy
/// and derived phase for each slot.
#[tauri::command]
pub fn get_panel_slot_overview(
    state: State<'_, AppState>,
    panel_id: String,
) -> Result<PanelSlotOverview, String> {
    let guard = state.project.lock().unwrap();
    let proj = guard
        .as_ref()
        .ok_or_else(|| "no project open".to_string())?;
    tree::get_panel_slot_overview(proj, &panel_id).map_err(|e| e.to_string())
}

/// Return the A/B/C/single-phase load distribution for a panel based on
/// slot-derived phase assignments.
#[tauri::command]
pub fn get_phase_balance(
    state: State<'_, AppState>,
    panel_id: String,
) -> Result<PhaseBalance, String> {
    let guard = state.project.lock().unwrap();
    let proj = guard
        .as_ref()
        .ok_or_else(|| "no project open".to_string())?;
    tree::get_phase_balance(proj, &panel_id).map_err(|e| e.to_string())
}
