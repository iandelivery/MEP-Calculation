use super::*;
use crate::electrical::enums::{Phase, Voltage};
use crate::electrical::value_objects::PhaseInfo;

// ── assign_slot tests ────────────────────────────────────────────────

#[test]
fn assign_slot_normal() {
    let mut proj = Project {
        transformers: vec![make_transformer("T1")],
        panels: vec![make_panel("P1")],
        fixtures: vec![make_fixture("F1")],
        circuits: vec![
            make_circuit("c1", "T1", &["P1"], CircuitDestinationType::Pdb),
            make_circuit("c2", "P1", &["F1"], CircuitDestinationType::Fixture),
        ],
        ..empty_project()
    };
    assign_slot(&mut proj, "c2", 1).expect("should assign slot");
    let circuit = proj.circuits.iter().find(|c| c.id == "c2").unwrap();
    assert_eq!(circuit.start_slot_index, Some(1));
    let panel = proj.panels.iter().find(|p| p.id == "P1").unwrap();
    assert!(panel.slots.iter().any(|s| s.index == 1));
}

#[test]
fn assign_slot_out_of_range_errors() {
    let mut proj = Project {
        panels: vec![make_panel("P1")],
        circuits: vec![make_circuit("c1", "P1", &["F1"], CircuitDestinationType::Fixture)],
        fixtures: vec![make_fixture("F1")],
        ..empty_project()
    };
    assert!(assign_slot(&mut proj, "c1", 0).is_err());
    assert!(assign_slot(&mut proj, "c1", 25).is_err());
}

#[test]
fn assign_slot_already_occupied_errors() {
    let mut proj = Project {
        panels: vec![make_panel("P1")],
        fixtures: vec![make_fixture("F1"), make_fixture("F2")],
        circuits: vec![
            make_circuit("c1", "P1", &["F1"], CircuitDestinationType::Fixture),
            make_circuit("c2", "P1", &["F2"], CircuitDestinationType::Fixture),
        ],
        ..empty_project()
    };
    assign_slot(&mut proj, "c1", 1).expect("assign c1 → slot 1");
    let err = assign_slot(&mut proj, "c2", 1).unwrap_err();
    match err {
        TreeError::SlotAlreadyAssigned { slot_index, existing_circuit_id } => {
            assert_eq!(slot_index, 1);
            assert_eq!(existing_circuit_id, "c1");
        }
        _ => panic!("expected SlotAlreadyAssigned"),
    }
}

#[test]
fn assign_slot_circuit_not_found_errors() {
    let mut proj = empty_project();
    assert!(assign_slot(&mut proj, "nonexistent", 1).is_err());
}

#[test]
fn assign_slot_reassigns_same_circuit() {
    let mut proj = Project {
        panels: vec![make_panel("P1")],
        fixtures: vec![make_fixture("F1")],
        circuits: vec![make_circuit("c1", "P1", &["F1"], CircuitDestinationType::Fixture)],
        ..empty_project()
    };
    assign_slot(&mut proj, "c1", 1).expect("first assign");
    assign_slot(&mut proj, "c1", 2).expect("reassign");
    let circuit = proj.circuits.iter().find(|c| c.id == "c1").unwrap();
    assert_eq!(circuit.start_slot_index, Some(2));
    let panel = proj.panels.iter().find(|p| p.id == "P1").unwrap();
    assert!(!panel.slots.iter().any(|s| s.index == 1));
    assert!(panel.slots.iter().any(|s| s.index == 2));
}

// ── unassign_slot tests ──────────────────────────────────────────────

#[test]
fn unassign_slot_clears_assignment() {
    let mut proj = Project {
        panels: vec![make_panel("P1")],
        fixtures: vec![make_fixture("F1")],
        circuits: vec![make_circuit("c1", "P1", &["F1"], CircuitDestinationType::Fixture)],
        ..empty_project()
    };
    assign_slot(&mut proj, "c1", 3).expect("assign");
    unassign_slot(&mut proj, "c1").expect("unassign");
    let circuit = proj.circuits.iter().find(|c| c.id == "c1").unwrap();
    assert_eq!(circuit.start_slot_index, None);
    let panel = proj.panels.iter().find(|p| p.id == "P1").unwrap();
    assert!(!panel.slots.iter().any(|s| s.index == 3));
}

#[test]
fn unassign_slot_idempotent() {
    let mut proj = Project {
        panels: vec![make_panel("P1")],
        fixtures: vec![make_fixture("F1")],
        circuits: vec![make_circuit("c1", "P1", &["F1"], CircuitDestinationType::Fixture)],
        ..empty_project()
    };
    unassign_slot(&mut proj, "c1").expect("idempotent");
    let circuit = proj.circuits.iter().find(|c| c.id == "c1").unwrap();
    assert_eq!(circuit.start_slot_index, None);
}

#[test]
fn unassign_slot_circuit_not_found_errors() {
    let mut proj = empty_project();
    assert!(unassign_slot(&mut proj, "nonexistent").is_err());
}

// ── get_panel_slot_overview tests ────────────────────────────────────

#[test]
fn get_panel_slot_overview_empty_panel() {
    let proj = Project {
        panels: vec![make_panel("P1")],
        ..empty_project()
    };
    let overview = get_panel_slot_overview(&proj, "P1").expect("ok");
    assert_eq!(overview.panel_id, "P1");
    assert_eq!(overview.max_slot_count, 24);
    assert_eq!(overview.slots.len(), 24);
    assert_eq!(overview.slots[0].index, 1);
    assert!(overview.slots[0].assigned_circuit_id.is_none());
}

#[test]
fn get_panel_slot_overview_with_assigned_slot() {
    let proj = Project {
        panels: vec![make_panel("P1")],
        fixtures: vec![make_fixture("F1")],
        circuits: vec![
            {
                let mut c = make_circuit("c1", "P1", &["F1"], CircuitDestinationType::Fixture);
                c.start_slot_index = Some(2);
                c.code = "1W1".into();
                c
            },
        ],
        ..empty_project()
    };
    let overview = get_panel_slot_overview(&proj, "P1").expect("ok");
    assert_eq!(overview.slots[1].assigned_circuit_id, Some("c1".to_string()));
    assert_eq!(overview.slots[1].assigned_circuit_code, Some("1W1".to_string()));
    assert!(overview.slots[0].assigned_circuit_id.is_none());
}

#[test]
fn get_panel_slot_overview_three_phase_phase_rotation() {
    let proj = Project {
        panels: vec![Panel {
            phase_info: PhaseInfo {
                voltage: Voltage::V380,
                phase: Phase::Three,
                ..PhaseInfo::default()
            },
            ..make_panel("P1")
        }],
        ..empty_project()
    };
    let overview = get_panel_slot_overview(&proj, "P1").expect("ok");
    assert_eq!(overview.slots[0].phase, Phase::A);
    assert_eq!(overview.slots[1].phase, Phase::B);
    assert_eq!(overview.slots[2].phase, Phase::C);
    assert_eq!(overview.slots[3].phase, Phase::A);
}

#[test]
fn get_panel_slot_overview_panel_not_found_errors() {
    let proj = empty_project();
    assert!(get_panel_slot_overview(&proj, "nonexistent").is_err());
}

// ── get_phase_balance tests ──────────────────────────────────────────

#[test]
fn get_phase_balance_single_phase_panel() {
    let proj = Project {
        panels: vec![Panel {
            phase_info: PhaseInfo {
                voltage: Voltage::V220,
                phase: Phase::Single,
                ..PhaseInfo::default()
            },
            ..make_panel("P1")
        }],
        fixtures: vec![
            ElectricalFixture {
                id: "F1".into(),
                name: "F1".into(),
                category: FixtureType::Lighting,
                load_classification_id: String::new(),
                load_calc: FixtureLoad { kx: 1.0, pe: 1.0, cosphi: 1.0 },
                load_classification_ids: Vec::new(),
                calculation_classification_id: String::new(),
            },
        ],
        circuits: vec![{
            let mut c = make_circuit("c1", "P1", &["F1"], CircuitDestinationType::Fixture);
            c.start_slot_index = Some(1);
            c
        }],
        ..empty_project()
    };
    let bal = get_phase_balance(&proj, "P1").expect("ok");
    assert!((bal.single_phase_pj - 1.0).abs() < 1e-9);
    assert_eq!(bal.circuit_count, 1);
    assert!((bal.imbalance - 0.0).abs() < 1e-9);
}

#[test]
fn get_phase_balance_three_phase_distribution() {
    let proj = Project {
        panels: vec![Panel {
            phase_info: PhaseInfo {
                voltage: Voltage::V380,
                phase: Phase::Three,
                ..PhaseInfo::default()
            },
            ..make_panel("P1")
        }],
        fixtures: vec![
            ElectricalFixture {
                id: "F1".into(), name: "F1".into(),
                category: FixtureType::Lighting,
                load_classification_id: String::new(),
                load_calc: FixtureLoad { kx: 1.0, pe: 3.0, cosphi: 1.0 },
                load_classification_ids: Vec::new(),
                calculation_classification_id: String::new(),
            },
            ElectricalFixture {
                id: "F2".into(), name: "F2".into(),
                category: FixtureType::Lighting,
                load_classification_id: String::new(),
                load_calc: FixtureLoad { kx: 1.0, pe: 2.0, cosphi: 1.0 },
                load_classification_ids: Vec::new(),
                calculation_classification_id: String::new(),
            },
            ElectricalFixture {
                id: "F3".into(), name: "F3".into(),
                category: FixtureType::Lighting,
                load_classification_id: String::new(),
                load_calc: FixtureLoad { kx: 1.0, pe: 1.0, cosphi: 1.0 },
                load_classification_ids: Vec::new(),
                calculation_classification_id: String::new(),
            },
        ],
        circuits: vec![
            {
                let mut c = make_circuit("c1", "P1", &["F1"], CircuitDestinationType::Fixture);
                c.start_slot_index = Some(1);
                c
            },
            {
                let mut c = make_circuit("c2", "P1", &["F2"], CircuitDestinationType::Fixture);
                c.start_slot_index = Some(2);
                c
            },
            {
                let mut c = make_circuit("c3", "P1", &["F3"], CircuitDestinationType::Fixture);
                c.start_slot_index = Some(3);
                c
            },
        ],
        ..empty_project()
    };
    let bal = get_phase_balance(&proj, "P1").expect("ok");
    assert!((bal.phase_a_pj - 3.0).abs() < 1e-9);
    assert!((bal.phase_b_pj - 2.0).abs() < 1e-9);
    assert!((bal.phase_c_pj - 1.0).abs() < 1e-9);
    assert_eq!(bal.circuit_count, 3);
    assert!((bal.imbalance - 2.0).abs() < 1e-9);
}

#[test]
fn get_phase_balance_skips_unassigned_slot_circuits() {
    let proj = Project {
        panels: vec![make_panel("P1")],
        fixtures: vec![make_fixture("F1")],
        circuits: vec![
            make_circuit("c1", "P1", &["F1"], CircuitDestinationType::Fixture),
        ],
        ..empty_project()
    };
    let bal = get_phase_balance(&proj, "P1").expect("ok");
    assert_eq!(bal.circuit_count, 0);
    assert!((bal.single_phase_pj - 0.0).abs() < 1e-9);
}
