use std::collections::HashSet;

use crate::electrical::entities::{ElectricalNode, Panel};
use crate::electrical::enums::CircuitDestinationType;
use crate::electrical::value_objects::LoadCalculation;
use crate::electrical::project::Project;

/// Running totals for panel load aggregation.
#[derive(Default)]
struct Aggregate {
    pe: f64,
    pj: f64,
    qj: f64,
}

/// Recursively aggregate the active/reactive contributions of every leaf
/// fixture in `panel`'s downstream subgraph.
fn aggregate_panel(panel: &Panel, project: &Project, visited: &mut HashSet<String>) -> Aggregate {
    if !visited.insert(panel.id().to_string()) {
        return Aggregate::default();
    }
    let mut agg = Aggregate::default();
    for circuit in &project.circuits {
        if circuit.source_panel_id != panel.id() {
            continue;
        }
        match circuit.destination_type {
            CircuitDestinationType::Fixture => {
                for fixture in &project.fixtures {
                    if circuit.destination_ids.iter().any(|d| d == fixture.id()) {
                        agg.pe += fixture.load_calc.pe;
                        agg.pj += fixture.load_calc.pj();
                        agg.qj += fixture.load_calc.qj();
                    }
                }
            }
            CircuitDestinationType::Pdb => {
                for dest_id in &circuit.destination_ids {
                    if let Some(sub) = project.panels.iter().find(|p| p.id() == dest_id) {
                        let sub = aggregate_panel(sub, project, visited);
                        agg.pe += sub.pe;
                        agg.pj += sub.pj;
                        agg.qj += sub.qj;
                    }
                }
            }
        }
    }
    agg
}

/// Calculate a panel's [`LoadCalculation`] from its downstream subgraph.
///
/// When `panel.is_manual_override` is set, the panel's stored `load_calc` is
/// returned unchanged. Otherwise the downstream fixtures are aggregated
/// (需要系数法): `pe` is the sum of device powers, `kx` is the overall need
/// factor `Σpj / Σpe`, and `cosphi` is the overall power factor `Σpj / Σsj`
/// where `sj = sqrt(pj² + qj²)`. The panel's existing `rating_coefficient` is
/// preserved.
///
/// Returns `None` if `panel_id` does not match any panel.
pub fn calc_panel(panel_id: &str, project: &Project) -> Option<LoadCalculation> {
    let panel = project
        .panels
        .iter()
        .find(|p| p.id() == panel_id)?;
    if panel.is_manual_override {
        return Some(panel.load_calc.clone());
    }
    let agg = aggregate_panel(panel, project, &mut HashSet::new());
    let kx = if agg.pe > 0.0 { agg.pj / agg.pe } else { 0.0 };
    let sj = (agg.pj * agg.pj + agg.qj * agg.qj).sqrt();
    let cosphi = if sj > 0.0 { agg.pj / sj } else { 0.0 };
    Some(LoadCalculation {
        kx_manual: None,
        cosphi_manual: None,
        pe_manual: None,
        kx_calculated: kx,
        cosphi_calculated: cosphi,
        pe_calculated: agg.pe,
        rating_coefficient: panel.load_calc.rating_coefficient,
    })
}
