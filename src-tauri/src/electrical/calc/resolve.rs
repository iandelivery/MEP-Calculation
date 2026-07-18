use std::collections::HashSet;

use crate::electrical::entities::{Circuit, ElectricalFixture, Panel};
use crate::electrical::enums::{
    CircuitDestinationType, FixtureType, LoadCalculationType, LoadGrade,
};
use crate::electrical::project::Project;

use super::vo::CalcLoadClassificationVo;

/// Resolve the calculation-time load classification of a [`Circuit`].
///
/// Implements the scratch rule:
/// - If the circuit feeds fixtures: among the destination fixtures, pick the one
///   with the largest `pe` (device power) and return its derived
///   [`LoadCalculationType`]. A fixture's type is `Motor` when its category is
///   [`FixtureType::Motor`]; otherwise it is derived from the fixture's
///   [`LoadClassification`](crate::electrical::entities::LoadClassification)
///   grade — `Fire` → [`LoadCalculationType::Fire`], else
///   [`LoadCalculationType::Common`].
/// - If the circuit feeds panels (PDB): if any fixture in the downstream
///   subgraph is fire-grade, return [`LoadCalculationType::Fire`], otherwise
///   [`LoadCalculationType::Common`].
///
/// Returns `None` when the circuit has no resolvable destination fixtures.
pub fn resolve_calc_load_class(
    circuit: &Circuit,
    project: &Project,
) -> Option<CalcLoadClassificationVo> {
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
            Some(CalcLoadClassificationVo::new(fixture_calc_type(chosen, project)))
        }
        CircuitDestinationType::Pdb => {
            let has_fire = project
                .panels
                .iter()
                .filter(|p| circuit.destination_ids.contains(&p.id))
                .any(|panel| panel_has_fire_downstream(panel, project, &mut HashSet::new()));
            if has_fire {
                Some(CalcLoadClassificationVo::new(LoadCalculationType::Fire))
            } else {
                Some(CalcLoadClassificationVo::new(LoadCalculationType::Common))
            }
        }
    }
}

/// Derive the [`LoadCalculationType`] of a single fixture.
fn fixture_calc_type(fixture: &ElectricalFixture, project: &Project) -> LoadCalculationType {
    if fixture.category == FixtureType::Motor {
        return LoadCalculationType::Motor;
    }
    let is_fire = project
        .load_classifications
        .iter()
        .find(|lc| lc.id == fixture.load_classification_id)
        .map(|lc| lc.load_grade == LoadGrade::Fire)
        .unwrap_or(false);
    if is_fire {
        LoadCalculationType::Fire
    } else {
        LoadCalculationType::Common
    }
}

/// Whether a fixture counts as fire-grade for calculation purposes.
///
/// [`FixtureType::EmergencyLighting`] and [`FixtureType::Shutter`] are always
/// fire per the fixture-type constraints; otherwise the fixture's
/// [`LoadClassification`](crate::electrical::entities::LoadClassification)
/// grade determines it.
fn is_fire_fixture(fixture: &ElectricalFixture, project: &Project) -> bool {
    match fixture.category {
        FixtureType::EmergencyLighting | FixtureType::Shutter => true,
        _ => project
            .load_classifications
            .iter()
            .find(|lc| lc.id == fixture.load_classification_id)
            .map(|lc| lc.load_grade == LoadGrade::Fire)
            .unwrap_or(false),
    }
}

/// Recursively determine whether any fixture in `panel`'s downstream subgraph
/// is fire-grade. A `visited` set guards against cycles in projects that have
/// not yet been validated by [`validate_dag`](crate::electrical::project::validate_dag).
fn panel_has_fire_downstream(panel: &Panel, project: &Project, visited: &mut HashSet<String>) -> bool {
    if !visited.insert(panel.id.clone()) {
        return false;
    }
    for circuit in &project.circuits {
        if circuit.source_panel_id != panel.id {
            continue;
        }
        match circuit.destination_type {
            CircuitDestinationType::Fixture => {
                for fixture in &project.fixtures {
                    if circuit.destination_ids.contains(&fixture.id) && is_fire_fixture(fixture, project) {
                        return true;
                    }
                }
            }
            CircuitDestinationType::Pdb => {
                for dest_id in &circuit.destination_ids {
                    if let Some(sub) = project.panels.iter().find(|p| &p.id == dest_id) {
                        if panel_has_fire_downstream(sub, project, visited) {
                            return true;
                        }
                    }
                }
            }
        }
    }
    false
}
