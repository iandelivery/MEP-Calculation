//! Shared test helpers.

pub(crate) use crate::electrical::entities::{Circuit, ElectricalFixture, LoadClassification, Panel, Transformer};
pub(crate) use crate::electrical::enums::{
    CableConnectionType, CircuitDestinationType, FixtureType,
    LoadCalculationType, LoadGrade, PanelSupplyMode, PanelType, SldCircuitType,
    WireSizeCalculation,
};
pub(crate) use crate::electrical::project::Project;
pub(crate) use crate::electrical::value_objects::{
    BreakerSpec, FixtureLoad, LoadCalculation, PhaseInfo, Rating, SurgeProtector,
    WiringSpec,
};
pub(crate) use crate::electrical::tree::model::*;
pub(crate) use crate::electrical::tree::ops::*;
pub(crate) use crate::electrical::tree::*;

pub(crate) fn make_transformer(id: &str) -> Transformer {
    Transformer {
        id: id.to_string(),
        name: id.to_string(),
        mark: id.to_string(),
        load_calc: LoadCalculation::default(),
        phase_info: PhaseInfo::default(),
        rating: Rating::default(),
        load_classification_ids: Vec::new(),
        calculation_classification_id: String::new(),
    }
}

pub(crate) fn make_panel(id: &str) -> Panel {
    Panel {
        id: id.to_string(),
        name: id.to_string(),
        mark: id.to_string(),
        panel_type: PanelType::PowerDistributionBoxAc,
        supply_mode: PanelSupplyMode::Single,
        is_manual_override: false,
        load_calc: LoadCalculation::default(),
        phase_info: PhaseInfo::default(),
        rating: Rating::default(),
        surge_protector: SurgeProtector::default(),
        slots: Vec::new(),
        max_slot_count: 24,
        repeat_count: 1,
        load_classification_ids: Vec::new(),
        calculation_classification_id: String::new(),
    }
}

pub(crate) fn make_fixture(id: &str) -> ElectricalFixture {
    ElectricalFixture {
        id: id.to_string(),
        name: id.to_string(),
        category: FixtureType::Lighting,
        load_classification_id: String::new(),
        load_calc: FixtureLoad::default(),
        load_classification_ids: Vec::new(),
        calculation_classification_id: String::new(),
    }
}

pub(crate) fn make_circuit(id: &str, src: &str, dests: &[&str], dest_type: CircuitDestinationType) -> Circuit {
    Circuit {
        id: id.to_string(),
        name: String::new(),
        code: String::new(),
        source_panel_id: src.to_string(),
        destination_ids: dests.iter().map(|s| s.to_string()).collect(),
        destination_type: dest_type,
        cable_connection_type: CableConnectionType::Radiation,
        sld_circuit_type: if dest_type == CircuitDestinationType::Pdb {
            SldCircuitType::Pdb
        } else {
            SldCircuitType::Lighting
        },
        load_calc_type: LoadCalculationType::Common,
        start_slot_index: None,
        wiring_spec: WiringSpec::default(),
        breaker_spec: BreakerSpec::default(),
    }
}

pub(crate) fn empty_project() -> Project {
    Project::new()
}

mod builder_tests;
mod clone_batch_tests;
mod circuit_tests;
mod crud_tests;
mod query_tests;
mod ref_tests;
mod slot_tests;
