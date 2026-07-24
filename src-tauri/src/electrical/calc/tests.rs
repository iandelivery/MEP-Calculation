use super::*;
use crate::electrical::entities::{Circuit, ElectricalFixture, LoadClassification, Panel};
use crate::electrical::enums::{
    CableConnectionType, CircuitBreakerType, CircuitDestinationType, FixtureType,
    LoadCalculationType, LoadGrade, PanelSupplyMode, PanelType, Phase,
    PhaseDistributionMode, RacewayType, RatingCoefficient, RatingCoefficientType,
    SldCircuitType, Voltage, WiringInstallationType, WireSizeCalculation,
};
use crate::electrical::value_objects::{
    BreakerSpec, FixtureLoad, LoadCalculation, PanelSlot, PhaseInfo, Rating, SurgeProtector,
    WiringSpec,
};
use crate::electrical::project::Project;

fn lc(id: &str, grade: LoadGrade) -> LoadClassification {
    LoadClassification {
        id: id.to_string(),
        name: id.to_string(),
        load_grade: grade,
        is_system_defined: false,
        user_assignable: true,
    }
}

fn fixture(id: &str, category: FixtureType, pe: f64, lc_id: &str) -> ElectricalFixture {
    ElectricalFixture {
        id: id.to_string(),
        name: id.to_string(),
        category,
        load_classification_id: lc_id.to_string(),
        load_calc: FixtureLoad {
            kx: 0.8,
            pe,
            cosphi: 0.9,
        },
        load_classification_ids: vec![lc_id.to_string()],
        calculation_classification_id: lc_id.to_string(),
    }
}

fn panel(id: &str) -> Panel {
    panel_with_calc(id, "")
}

fn panel_with_calc(id: &str, calc_id: &str) -> Panel {
    Panel {
        id: id.to_string(),
        name: id.to_string(),
        mark: id.to_string(),
        panel_type: PanelType::PowerDistributionBoxAc,
        supply_mode: PanelSupplyMode::Single,
        is_manual_override: false,
        load_calc: LoadCalculation {
            kx_manual: None,
            cosphi_manual: None,
            pe_manual: None,
            kx_calculated: 0.0,
            cosphi_calculated: 0.0,
            pe_calculated: 0.0,
            rating_coefficient: RatingCoefficient::Common,
        },
        phase_info: PhaseInfo {
            voltage: Voltage::V380,
            phase: Phase::Three,
            phase_distribution_mode: PhaseDistributionMode::Auto,
        },
        rating: Rating {
            rating_current: 100.0,
            frame_current: 125.0,
            coefficient_type: RatingCoefficientType::Uniform,
        },
        surge_protector: SurgeProtector {
            is_present: false,
            pole_count: None,
            voltage_protection_level: None,
        },
        slots: vec![PanelSlot {
            index: 1,
            is_spare: false,
        }],
        max_slot_count: 24,
        repeat_count: 1,
        load_classification_ids: vec![],
        calculation_classification_id: calc_id.to_string(),
    }
}

fn fixture_circuit(id: &str, src: &str, dests: &[&str]) -> Circuit {
    Circuit {
        id: id.to_string(),
        name: id.to_string(),
        code: id.to_string(),
        source_panel_id: src.to_string(),
        destination_ids: dests.iter().map(|s| s.to_string()).collect(),
        destination_type: CircuitDestinationType::Fixture,
        cable_connection_type: CableConnectionType::Radiation,
        sld_circuit_type: SldCircuitType::Lighting,
        load_calc_type: LoadCalculationType::Common,
        start_slot_index: None,
        wiring_spec: WiringSpec {
            wire_type_id: "wt-1".to_string(),
            raceway_type: RacewayType::Conduit,
            conduit_type_id: Some("ct-1".to_string()),
            cable_tray_type_id: None,
            installation_type_1: WiringInstallationType::Ws,
            installation_type_2: None,
        },
        breaker_spec: BreakerSpec {
            circuit_switch_type: CircuitBreakerType::Breaker,
            has_meter: false,
            has_transformer: false,
            has_contactor: false,
            has_thermal_relay: false,
            has_fuse: false,
        },
    }
}

fn pdb_circuit(id: &str, src: &str, dests: &[&str]) -> Circuit {
    let mut c = fixture_circuit(id, src, dests);
    c.destination_type = CircuitDestinationType::Pdb;
    c.sld_circuit_type = SldCircuitType::Pdb;
    c
}

#[test]
fn fixture_circuit_picks_largest_pe_classification() {
    let proj = Project {
        schema_version: "0.1.0".to_string(),
        load_classifications: vec![lc("lc-common", LoadGrade::Common)],
        wire_types: vec![],
        conduit_types: vec![],
        cable_tray_types: vec![],
        transformers: vec![],
        panels: vec![panel("A")],
        fixtures: vec![
            fixture("f1", FixtureType::Lighting, 5.0, "lc-a"),
            fixture("f2", FixtureType::Motor, 10.0, "lc-b"),
        ],
        circuits: vec![fixture_circuit("c1", "A", &["f1", "f2"])],
    };
    let circuit = &proj.circuits[0];
    // f2 has the larger pe, so its load_classification_id is returned.
    let result = resolve_calc_load_class(circuit, &proj).expect("should resolve");
    assert_eq!(result, "lc-b");
}

#[test]
fn fixture_circuit_returns_fixture_classification_id() {
    let proj = Project {
        schema_version: "0.1.0".to_string(),
        load_classifications: vec![lc("lc-fire", LoadGrade::Fire)],
        wire_types: vec![],
        conduit_types: vec![],
        cable_tray_types: vec![],
        transformers: vec![],
        panels: vec![panel("A")],
        fixtures: vec![fixture("f1", FixtureType::Lighting, 3.0, "lc-fire")],
        circuits: vec![fixture_circuit("c1", "A", &["f1"])],
    };
    let result = resolve_calc_load_class(&proj.circuits[0], &proj).expect("should resolve");
    assert_eq!(result, "lc-fire");
}

#[test]
fn pdb_circuit_prefers_fire_grade_downstream() {
    // A -> PDB(B); B's derived calculation_classification_id is "lc-fire".
    let proj = Project {
        schema_version: "0.1.0".to_string(),
        load_classifications: vec![lc("lc-fire", LoadGrade::Fire)],
        wire_types: vec![],
        conduit_types: vec![],
        cable_tray_types: vec![],
        transformers: vec![],
        panels: vec![panel("A"), panel_with_calc("B", "lc-fire")],
        fixtures: vec![fixture("f1", FixtureType::Lighting, 3.0, "lc-fire")],
        circuits: vec![
            pdb_circuit("c1", "A", &["B"]),
            fixture_circuit("c2", "B", &["f1"]),
        ],
    };
    let result = resolve_calc_load_class(&proj.circuits[0], &proj).expect("should resolve");
    assert_eq!(result, "lc-fire");
}

#[test]
fn pdb_circuit_returns_common_when_no_fire_downstream() {
    let proj = Project {
        schema_version: "0.1.0".to_string(),
        load_classifications: vec![lc("lc-common", LoadGrade::Common)],
        wire_types: vec![],
        conduit_types: vec![],
        cable_tray_types: vec![],
        transformers: vec![],
        panels: vec![panel("A"), panel_with_calc("B", "lc-common")],
        fixtures: vec![fixture("f1", FixtureType::Lighting, 3.0, "lc-common")],
        circuits: vec![
            pdb_circuit("c1", "A", &["B"]),
            fixture_circuit("c2", "B", &["f1"]),
        ],
    };
    let result = resolve_calc_load_class(&proj.circuits[0], &proj).expect("should resolve");
    assert_eq!(result, "lc-common");
}

#[test]
fn calc_panel_aggregates_downstream_fixtures() {
    let proj = Project {
        schema_version: "0.1.0".to_string(),
        load_classifications: vec![lc("lc-common", LoadGrade::Common)],
        wire_types: vec![],
        conduit_types: vec![],
        cable_tray_types: vec![],
        transformers: vec![],
        panels: vec![panel("A")],
        fixtures: vec![
            fixture("f1", FixtureType::Lighting, 5.0, "lc-common"),
            fixture("f2", FixtureType::Lighting, 10.0, "lc-common"),
        ],
        circuits: vec![fixture_circuit("c1", "A", &["f1", "f2"])],
    };
    let result = calc_panel("A", &proj).expect("should calculate");
    assert!((result.pe_calculated - 15.0).abs() < 1e-6);
    // kx = Σpj / Σpe = (5*0.8 + 10*0.8) / 15 = 12/15 = 0.8
    assert!((result.kx_calculated - 0.8).abs() < 1e-6);
}

#[test]
fn select_rating_returns_entry() {
    let entry = select_rating(50.0).expect("should find entry");
    assert_eq!(entry.rating, 50.0);
}

#[test]
fn select_wire_size_returns_entry() {
    let entry =
        select_wire_size(WireSizeCalculation::ThreePhase, 50.0).expect("should find entry");
    assert_eq!(entry.mcb_rating, 50.0);
}
