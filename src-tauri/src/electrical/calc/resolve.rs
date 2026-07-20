use crate::electrical::entities::Circuit;
use crate::electrical::enums::{CircuitDestinationType, LoadGrade};
use crate::electrical::project::Project;

/// Resolve the calculation-time load classification of a [`Circuit`].
///
/// Returns the `calculation_classification_id` of the most critical
/// downstream node:
/// - Fixture circuit: among the destination fixtures, pick the one with the
///   largest `pe` (device power) and return its `calculation_classification_id`.
/// - PDB circuit: among the destination panels, if any panel's
///   `calculation_classification_id` references a fire-grade
///   [`LoadClassification`](crate::electrical::entities::LoadClassification),
///   return that id; otherwise return the first destination panel's
///   `calculation_classification_id`.
///
/// Returns `None` when the circuit has no resolvable destination.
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
            Some(chosen.calculation_classification_id.clone())
        }
        CircuitDestinationType::Pdb => {
            let dest_panels: Vec<_> = project
                .panels
                .iter()
                .filter(|p| circuit.destination_ids.contains(&p.id))
                .collect();
            if dest_panels.is_empty() {
                return None;
            }
            // Prefer a fire-grade classification if any destination panel has one.
            let fire_id = dest_panels.iter().find_map(|p| {
                let is_fire = project
                    .load_classifications
                    .iter()
                    .find(|lc| lc.id == p.calculation_classification_id)
                    .map(|lc| lc.load_grade == LoadGrade::Fire)
                    .unwrap_or(false);
                if is_fire {
                    Some(p.calculation_classification_id.clone())
                } else {
                    None
                }
            });
            Some(fire_id.unwrap_or_else(|| dest_panels[0].calculation_classification_id.clone()))
        }
    }
}
