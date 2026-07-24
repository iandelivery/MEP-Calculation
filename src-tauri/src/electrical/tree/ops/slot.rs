//! Panel slot and phase balance operations.

use crate::electrical::enums::{CircuitDestinationType, Phase};
use crate::electrical::project::Project;
use crate::electrical::value_objects::PanelSlot;

use crate::electrical::tree::model::{PanelSlotOverview, PhaseBalance, SlotInfo};
use crate::electrical::tree::error::TreeError;

/// Assign `circuit` to slot `slot_index` of its source panel.
///
/// - `slot_index` must be in `[1, panel.max_slot_count]`.
/// - If the slot is already occupied by another circuit, returns
///   [`TreeError::SlotAlreadyAssigned`].
/// - If the same circuit already had a different slot, the old slot is
///   released first (implicit unassign).
/// - `panel.slots` is kept in sync: a `PanelSlot { index, is_spare: false }`
///   entry is inserted if missing.
pub fn assign_slot(
    project: &mut Project,
    circuit_id: &str,
    slot_index: u32,
) -> Result<(), TreeError> {
    let panel_id = {
        let circuit = project
            .circuits
            .iter()
            .find(|c| c.id == circuit_id)
            .ok_or_else(|| TreeError::CircuitNotFound(circuit_id.to_string()))?;
        circuit.source_panel_id.clone()
    };

    let max_slot_count = {
        let panel = project
            .panels
            .iter()
            .find(|p| p.id == panel_id)
            .ok_or_else(|| TreeError::ParentNotFound(panel_id.clone()))?;
        panel.max_slot_count
    };

    if slot_index == 0 || slot_index > max_slot_count {
        return Err(TreeError::SlotIndexOutOfRange {
            index: slot_index,
            max: max_slot_count,
        });
    }

    for c in &project.circuits {
        if c.id == circuit_id {
            continue;
        }
        if c.source_panel_id == panel_id && c.start_slot_index == Some(slot_index) {
            return Err(TreeError::SlotAlreadyAssigned {
                slot_index,
                existing_circuit_id: c.id.clone(),
            });
        }
    }

    let circuit = project
        .circuits
        .iter_mut()
        .find(|c| c.id == circuit_id)
        .ok_or_else(|| TreeError::CircuitNotFound(circuit_id.to_string()))?;
    let old_slot = circuit.start_slot_index.replace(slot_index);

    let panel = project
        .panels
        .iter_mut()
        .find(|p| p.id == panel_id)
        .ok_or_else(|| TreeError::ParentNotFound(panel_id.clone()))?;

    if let Some(old) = old_slot {
        if old != slot_index {
            panel.slots.retain(|s| s.index != old || s.index == slot_index);
        }
    }
    if !panel.slots.iter().any(|s| s.index == slot_index) {
        panel.slots.push(PanelSlot {
            index: slot_index,
            is_spare: false,
        });
    }
    panel.slots.sort_by_key(|s| s.index);

    Ok(())
}

/// Clear the slot assignment of `circuit_id`. Idempotent — returns Ok if
/// the circuit had no slot.
pub fn unassign_slot(project: &mut Project, circuit_id: &str) -> Result<(), TreeError> {
    let (old_slot, panel_id) = {
        let circuit = project
            .circuits
            .iter()
            .find(|c| c.id == circuit_id)
            .ok_or_else(|| TreeError::CircuitNotFound(circuit_id.to_string()))?;
        (circuit.start_slot_index, circuit.source_panel_id.clone())
    };

    if old_slot.is_some() {
        let circuit = project
            .circuits
            .iter_mut()
            .find(|c| c.id == circuit_id)
            .ok_or_else(|| TreeError::CircuitNotFound(circuit_id.to_string()))?;
        circuit.start_slot_index = None;
    }

    if let Some(slot_index) = old_slot {
        if let Some(panel) = project.panels.iter_mut().find(|p| p.id == panel_id) {
            panel.slots.retain(|s| s.index != slot_index || s.is_spare);
        }
    }
    Ok(())
}

/// Build the full slot overview for a panel: 1..=max_slot_count,
/// each annotated with occupancy and derived phase.
pub fn get_panel_slot_overview(
    project: &Project,
    panel_id: &str,
) -> Result<PanelSlotOverview, TreeError> {
    let panel = project
        .panels
        .iter()
        .find(|p| p.id == panel_id)
        .ok_or_else(|| TreeError::NodeNotFound(panel_id.to_string()))?;

    let max_slot_count = panel.max_slot_count;
    let phase_info = panel.phase_info.clone();
    let panel_name = panel.name.clone();

    let mut occupancy: std::collections::HashMap<u32, (String, String)> = std::collections::HashMap::new();
    for c in &project.circuits {
        if c.source_panel_id != panel_id {
            continue;
        }
        if let Some(slot) = c.start_slot_index {
            occupancy.insert(slot, (c.id.clone(), c.code.clone()));
        }
    }

    let mut slots = Vec::with_capacity(max_slot_count as usize);
    for index in 1..=max_slot_count {
        let is_spare = panel.slots.iter().any(|s| s.index == index && s.is_spare);
        let (assigned_circuit_id, assigned_circuit_code) = occupancy
            .get(&index)
            .map(|(id, code)| (Some(id.clone()), Some(code.clone())))
            .unwrap_or((None, None));
        let phase = PanelSlot {
            index,
            is_spare,
        }
        .phase(&phase_info);
        slots.push(SlotInfo {
            index,
            is_spare,
            assigned_circuit_id,
            assigned_circuit_code,
            phase,
        });
    }

    Ok(PanelSlotOverview {
        panel_id: panel_id.to_string(),
        panel_name,
        max_slot_count,
        slots,
    })
}

/// Compute the three-phase balance for a panel.
///
/// Sums `pj` of all fixtures reachable through direct fixture circuits,
/// grouped by the circuit's slot-derived phase. Only circuits with an
/// assigned slot contribute. Single-phase panels put everything into
/// `single_phase_pj`.
pub fn get_phase_balance(project: &Project, panel_id: &str) -> Result<PhaseBalance, TreeError> {
    let panel = project
        .panels
        .iter()
        .find(|p| p.id == panel_id)
        .ok_or_else(|| TreeError::NodeNotFound(panel_id.to_string()))?;
    let phase_info = panel.phase_info.clone();
    let is_single = phase_info.phase == Phase::Single;

    let mut phase_a_pj = 0.0_f64;
    let mut phase_b_pj = 0.0_f64;
    let mut phase_c_pj = 0.0_f64;
    let mut single_phase_pj = 0.0_f64;
    let mut circuit_count = 0_usize;

    for circuit in &project.circuits {
        if circuit.source_panel_id != panel_id {
            continue;
        }
        if circuit.destination_type != CircuitDestinationType::Fixture {
            continue;
        }
        let slot_index = match circuit.start_slot_index {
            Some(i) => i,
            None => continue,
        };
        let circuit_pj: f64 = project
            .fixtures
            .iter()
            .filter(|f| circuit.destination_ids.contains(&f.id))
            .map(|f| f.load_calc.pj())
            .sum();
        circuit_count += 1;
        if is_single {
            single_phase_pj += circuit_pj;
        } else {
            let phase = PanelSlot {
                index: slot_index,
                is_spare: false,
            }
            .phase(&phase_info);
            match phase {
                Phase::A => phase_a_pj += circuit_pj,
                Phase::B => phase_b_pj += circuit_pj,
                Phase::C => phase_c_pj += circuit_pj,
                _ => single_phase_pj += circuit_pj,
            }
        }
    }

    let imbalance = if is_single {
        0.0
    } else {
        let phases = [phase_a_pj, phase_b_pj, phase_c_pj];
        phases
            .iter()
            .cloned()
            .fold(None::<f64>, |acc, v| {
                acc.map_or(Some(v), |a| Some(a.max(v)))
            })
            .zip(
                phases.iter().cloned().fold(None::<f64>, |acc, v| {
                    acc.map_or(Some(v), |a| Some(a.min(v)))
                }),
            )
            .map(|(mx, mn)| mx - mn)
            .unwrap_or(0.0)
    };

    Ok(PhaseBalance {
        panel_id: panel_id.to_string(),
        phase_a_pj,
        phase_b_pj,
        phase_c_pj,
        single_phase_pj,
        imbalance,
        circuit_count,
    })
}
