use std::collections::HashSet;

use crate::electrical::entities::{Circuit, Panel};
use crate::electrical::enums::{CircuitDestinationType, LoadGrade};
use crate::electrical::project::Project;

/// Resolve the calculation-time load classification of a [`Circuit`].
///
/// Returns the `load_classification_id` of the most critical downstream
/// fixture — derived on the fly from the DAG topology, never persisted:
/// - **Fixture circuit**: among the destination fixtures, pick the one with
///   the largest `pe` (device power) and return its `load_classification_id`.
/// - **PDB circuit**: recursively collect every downstream fixture's
///   `load_classification_id`. If any references a fire-grade
///   [`LoadClassification`](crate::electrical::entities::LoadClassification),
///   return that id; otherwise return the first collected id.
///
/// Returns `None` when the circuit has no resolvable downstream fixture.
pub fn resolve_calc_load_class(circuit: &Circuit, project: &Project) -> Option<String> {
    match circuit.destination_type {
        CircuitDestinationType::Fixture => {
            let chosen = project
                .fixtures
                .iter()
                .filter(|f| circuit.destination_ids.contains(&f.id))
                .max_by(|a, b| {
                    a.load_calc
                        .pe
                        .partial_cmp(&b.load_calc.pe)
                        .unwrap_or(std::cmp::Ordering::Equal)
                })?;
            Some(chosen.load_classification_id.clone())
        }
        CircuitDestinationType::Pdb => {
            let mut ids = Vec::new();
            for dest_id in &circuit.destination_ids {
                if let Some(panel) = project.panels.iter().find(|p| &p.id == dest_id) {
                    collect_downstream_classifications(
                        panel,
                        project,
                        &mut HashSet::new(),
                        &mut ids,
                    );
                }
            }
            if ids.is_empty() {
                return None;
            }
            // Prefer a fire-grade classification if any downstream fixture has one.
            let fire_id = ids.iter().find_map(|id| {
                let is_fire = project
                    .load_classifications
                    .iter()
                    .find(|lc| &lc.id == id)
                    .map(|lc| lc.load_grade == LoadGrade::Fire)
                    .unwrap_or(false);
                if is_fire {
                    Some(id.clone())
                } else {
                    None
                }
            });
            Some(fire_id.unwrap_or_else(|| ids.remove(0)))
        }
    }
}

/// Recursively collect every downstream fixture's `load_classification_id`
/// from `panel`'s subgraph. A `visited` set guards against cycles in
/// projects that have not yet been validated by
/// [`validate_dag`](crate::electrical::project::validate_dag).
fn collect_downstream_classifications(
    panel: &Panel,
    project: &Project,
    visited: &mut HashSet<String>,
    out: &mut Vec<String>,
) {
    if !visited.insert(panel.id.clone()) {
        return;
    }
    for circuit in &project.circuits {
        if circuit.source_panel_id != panel.id {
            continue;
        }
        match circuit.destination_type {
            CircuitDestinationType::Fixture => {
                for fixture in &project.fixtures {
                    if circuit.destination_ids.contains(&fixture.id) {
                        out.push(fixture.load_classification_id.clone());
                    }
                }
            }
            CircuitDestinationType::Pdb => {
                for dest_id in &circuit.destination_ids {
                    if let Some(sub) = project.panels.iter().find(|p| &p.id == dest_id) {
                        collect_downstream_classifications(sub, project, visited, out);
                    }
                }
            }
        }
    }
}
