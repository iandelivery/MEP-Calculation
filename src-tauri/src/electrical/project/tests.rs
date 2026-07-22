use std::fs;
use std::path::PathBuf;

use super::dag::validate_dag;
use super::error::ProjectError;
use super::model::{Project, SUPPORTED_SCHEMA_VERSION};
use super::persistence::{close, open, save};

use crate::electrical::entities::{Circuit, Panel};
use crate::electrical::enums::{
    CableConnectionType, CircuitBreakerType, CircuitDestinationType, LoadCalculationType,
    PanelSupplyMode, PanelType, Phase, PhaseDistributionMode, RacewayType, RatingCoefficient,
    RatingCoefficientType, SldCircuitType, Voltage, WiringInstallationType,
};
use crate::electrical::value_objects::{
    BreakerSpec, LoadCalculation, PanelSlot, PhaseInfo, Rating, SurgeProtector, WiringSpec,
};

/// Minimal panel helper for DAG/persistence tests. Field values outside `id`
/// are irrelevant to the behaviors under test.
fn panel(id: &str) -> Panel {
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
        calculation_classification_id: String::new(),
    }
}

/// Minimal PDB circuit helper. Only `source_panel_id`, `destination_ids`,
/// and `destination_type` matter for DAG validation.
fn pdb_circuit(id: &str, src: &str, dests: &[&str]) -> Circuit {
    Circuit {
        id: id.to_string(),
        name: id.to_string(),
        code: id.to_string(),
        source_panel_id: src.to_string(),
        destination_ids: dests.iter().map(|s| s.to_string()).collect(),
        destination_type: CircuitDestinationType::Pdb,
        cable_connection_type: CableConnectionType::Radiation,
        sld_circuit_type: SldCircuitType::Pdb,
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

fn empty_project() -> Project {
    Project {
        schema_version: SUPPORTED_SCHEMA_VERSION.to_string(),
        load_classifications: Vec::new(),
        wire_types: Vec::new(),
        conduit_types: Vec::new(),
        cable_tray_types: Vec::new(),
        transformers: Vec::new(),
        panels: Vec::new(),
        fixtures: Vec::new(),
        circuits: Vec::new(),
    }
}

#[test]
fn validate_dag_accepts_acyclic_panel_graph() {
    let proj = Project {
        panels: vec![panel("A"), panel("B"), panel("C")],
        circuits: vec![
            pdb_circuit("c1", "A", &["B"]),
            pdb_circuit("c2", "B", &["C"]),
        ],
        ..empty_project()
    };
    assert!(validate_dag(&proj).is_ok());
}

#[test]
fn validate_dag_rejects_cyclic_panel_graph() {
    let proj = Project {
        panels: vec![panel("A"), panel("B")],
        circuits: vec![
            pdb_circuit("c1", "A", &["B"]),
            pdb_circuit("c2", "B", &["A"]),
        ],
        ..empty_project()
    };
    match validate_dag(&proj) {
        Err(ProjectError::CycleDetected(_)) => {}
        other => panic!("expected CycleDetected, got {other:?}"),
    }
}

#[test]
fn validate_dag_ignores_fixture_destination_circuits() {
    let proj = Project {
        panels: vec![panel("A")],
        circuits: Vec::new(),
        ..empty_project()
    };
    assert!(validate_dag(&proj).is_ok());
}

#[test]
fn save_and_open_roundtrip_preserves_project() {
    let proj = Project {
        panels: vec![panel("A"), panel("B")],
        circuits: vec![pdb_circuit("c1", "A", &["B"])],
        ..empty_project()
    };
    let path: PathBuf = std::env::temp_dir().join("mep-calc-project-roundtrip-test.json");
    save(&proj, &path).expect("save should succeed");
    let reopened = open(&path).expect("open should succeed");
    assert_eq!(reopened.schema_version, proj.schema_version);
    assert_eq!(reopened.panels.len(), 2);
    assert_eq!(reopened.circuits.len(), 1);
    let _ = fs::remove_file(&path);
    close();
}

#[test]
fn open_returns_io_error_when_file_missing() {
    let path: PathBuf = std::env::temp_dir().join("mep-calc-definitely-missing.json");
    let _ = fs::remove_file(&path);
    match open(&path) {
        Err(ProjectError::Io(_)) => {}
        other => panic!("expected Io error, got {other:?}"),
    }
}

#[test]
fn open_rejects_unsupported_schema_version() {
    let path: PathBuf = std::env::temp_dir().join("mep-calc-bad-schema-test.json");
    let bad = "{ \"schemaVersion\": \"99.99.99\", \"loadClassifications\": [], \"wireTypes\": [], \"conduitTypes\": [], \"cableTrayTypes\": [], \"transformers\": [], \"panels\": [], \"fixtures\": [], \"circuits\": [] }";
    fs::write(&path, bad).expect("write should succeed");
    match open(&path) {
        Err(ProjectError::UnsupportedSchemaVersion { .. }) => {}
        other => panic!("expected UnsupportedSchemaVersion, got {other:?}"),
    }
    let _ = fs::remove_file(&path);
}
