use tauri::State;

use crate::electrical::calc::{self, CalcLoadClassificationVo};
use crate::electrical::enums::WireSizeCalculation;
use crate::electrical::value_objects::LoadCalculation;
use crate::electrical::tables::{RatingEntry, WireSizeEntry};

use super::state::AppState;

/// Resolve the calculation-time load classification of a single circuit.
///
/// Returns `Err("no project open")` when no project is loaded, and
/// `Err("circuit not found")` when `circuit_id` does not match any circuit
/// in the project.
#[tauri::command]
pub fn calc_load_classification(
    state: State<'_, AppState>,
    circuit_id: String,
) -> Result<Option<CalcLoadClassificationVo>, String> {
    let guard = state.project.lock().unwrap();
    let proj = guard
        .as_ref()
        .ok_or_else(|| "no project open".to_string())?;
    let circuit = proj
        .circuits
        .iter()
        .find(|c| c.id == circuit_id)
        .ok_or_else(|| "circuit not found".to_string())?;
    Ok(calc::resolve_calc_load_class(circuit, proj))
}

/// Aggregate the load calculation of a panel by id.
#[tauri::command]
pub fn calc_panel(
    state: State<'_, AppState>,
    panel_id: String,
) -> Result<Option<LoadCalculation>, String> {
    let guard = state.project.lock().unwrap();
    let proj = guard
        .as_ref()
        .ok_or_else(|| "no project open".to_string())?;
    Ok(calc::calc_panel(&panel_id, proj))
}

/// Select a wire-size entry by calculation mode and MCB rating.
#[tauri::command]
pub fn select_wire_size(
    mode: WireSizeCalculation,
    mcb_rating: f64,
) -> Result<Option<WireSizeEntry>, String> {
    Ok(calc::select_wire_size(mode, mcb_rating).cloned())
}

/// Select a standard rated-current entry by calculated current.
#[tauri::command]
pub fn select_rating(current: f64) -> Result<Option<RatingEntry>, String> {
    Ok(calc::select_rating(current).cloned())
}
