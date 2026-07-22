//! Circuit read/update operations.

use crate::electrical::entities::Circuit;
use crate::electrical::project::Project;

use crate::electrical::tree::model::PatchCircuit;
use crate::electrical::tree::error::TreeError;

/// Return a clone of the Circuit identified by `circuit_id`.
pub fn get_circuit(project: &Project, circuit_id: &str) -> Result<Circuit, TreeError> {
    project.circuits
        .iter()
        .find(|c| c.id == circuit_id)
        .cloned()
        .ok_or_else(|| TreeError::CircuitNotFound(circuit_id.to_string()))
}

/// Return all Circuits whose `source_panel_id` matches `panel_id`.
pub fn get_circuits_by_panel(project: &Project, panel_id: &str) -> Vec<Circuit> {
    project.circuits
        .iter()
        .filter(|c| c.source_panel_id == panel_id)
        .cloned()
        .collect()
}

/// Apply a [`PatchCircuit`] to the Circuit identified by `circuit_id`.
pub fn update_circuit(
    project: &mut Project,
    circuit_id: &str,
    patch: PatchCircuit,
) -> Result<(), TreeError> {
    let circuit = project.circuits
        .iter_mut()
        .find(|c| c.id == circuit_id)
        .ok_or_else(|| TreeError::CircuitNotFound(circuit_id.to_string()))?;
    if let Some(v) = patch.name { circuit.name = v; }
    if let Some(v) = patch.code { circuit.code = v; }
    if let Some(v) = patch.cable_connection_type { circuit.cable_connection_type = v; }
    if let Some(v) = patch.sld_circuit_type { circuit.sld_circuit_type = v; }
    if let Some(v) = patch.load_calc_type { circuit.load_calc_type = v; }
    if let Some(v) = patch.start_slot_index { circuit.start_slot_index = v; }
    if let Some(v) = patch.wiring_spec { circuit.wiring_spec = v; }
    if let Some(v) = patch.breaker_spec { circuit.breaker_spec = v; }
    Ok(())
}
