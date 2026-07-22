use super::*;

#[test]
fn get_circuit_returns_circuit() {
    let proj = Project {
        circuits: vec![make_circuit("c1", "T1", &["P1"], CircuitDestinationType::Pdb)],
        ..empty_project()
    };
    let c = get_circuit(&proj, "c1").expect("should find");
    assert_eq!(c.id, "c1");
}

#[test]
fn get_circuit_not_found_errors() {
    let proj = empty_project();
    assert!(get_circuit(&proj, "nonexistent").is_err());
}

#[test]
fn get_circuits_by_panel_returns_circuits() {
    let proj = Project {
        circuits: vec![
            make_circuit("c1", "P1", &["F1"], CircuitDestinationType::Fixture),
            make_circuit("c2", "P1", &["F2"], CircuitDestinationType::Fixture),
            make_circuit("c3", "P2", &["F3"], CircuitDestinationType::Fixture),
        ],
        ..empty_project()
    };
    let circuits = get_circuits_by_panel(&proj, "P1");
    assert_eq!(circuits.len(), 2);
}

#[test]
fn update_circuit_code() {
    let mut proj = Project {
        circuits: vec![make_circuit("c1", "P1", &["F1"], CircuitDestinationType::Fixture)],
        ..empty_project()
    };
    let patch = PatchCircuit {
        name: None,
        code: Some("1W1".to_string()),
        cable_connection_type: None,
        sld_circuit_type: None,
        load_calc_type: None,
        start_slot_index: None,
        wiring_spec: None,
        breaker_spec: None,
    };
    update_circuit(&mut proj, "c1", patch).expect("should update");
    assert_eq!(proj.circuits[0].code, "1W1");
}

#[test]
fn update_circuit_clear_slot() {
    let mut proj = Project {
        circuits: vec![make_circuit("c1", "P1", &["F1"], CircuitDestinationType::Fixture)],
        ..empty_project()
    };
    proj.circuits[0].start_slot_index = Some(3);
    let patch = PatchCircuit {
        name: None, code: None, cable_connection_type: None, sld_circuit_type: None,
        load_calc_type: None, start_slot_index: Some(None),
        wiring_spec: None, breaker_spec: None,
    };
    update_circuit(&mut proj, "c1", patch).expect("should clear slot");
    assert_eq!(proj.circuits[0].start_slot_index, None);
}

#[test]
fn update_circuit_not_found_errors() {
    let mut proj = empty_project();
    let patch = PatchCircuit {
        name: None, code: None, cable_connection_type: None, sld_circuit_type: None,
        load_calc_type: None, start_slot_index: None,
        wiring_spec: None, breaker_spec: None,
    };
    assert!(update_circuit(&mut proj, "nonexistent", patch).is_err());
}
