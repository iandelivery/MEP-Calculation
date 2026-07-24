use crate::electrical::entities::{Circuit, ElectricalNode};
use crate::electrical::enums::{CircuitDestinationType, LoadGrade};
use crate::electrical::project::Project;

/// Resolve the calculation-time load classification of a [`Circuit`].
///
/// Reads the pre-populated `calculation_classification_id` of the downstream
/// [`ElectricalNode`]s — the value is derived (see entity `#[serde(skip)]`
/// fields) and never persisted. Callers must ensure nodes have been enriched
/// before invoking this function.
///
/// - **Fixture circuit**: among the destination fixtures, pick the one with
///   the largest `pe` (device power) and return its
///   [`calculation_classification_id`](ElectricalNode::calculation_classification_id).
/// - **PDB circuit**: collect each destination panel's
///   [`calculation_classification_id`](ElectricalNode::calculation_classification_id);
///   if any references a fire-grade
///   [`LoadClassification`](crate::electrical::entities::LoadClassification),
///   return that id; otherwise return the first collected id.
///
/// Returns `None` when the circuit has no resolvable destination node.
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
            Some(chosen.calculation_classification_id().to_string())
        }
        CircuitDestinationType::Pdb => {
            let mut ids: Vec<String> = project
                .panels
                .iter()
                .filter(|p| circuit.destination_ids.contains(&p.id))
                .map(|p| p.calculation_classification_id().to_string())
                .collect();
            if ids.is_empty() {
                return None;
            }
            // Prefer a fire-grade classification if any destination panel has one.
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
