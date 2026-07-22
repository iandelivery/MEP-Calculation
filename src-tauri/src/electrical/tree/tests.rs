use super::*;
use super::ops::*;
use crate::electrical::entities::{Circuit, ElectricalFixture, LoadClassification, Panel, Transformer};
use crate::electrical::enums::{
    CableConnectionType, CircuitDestinationType, FixtureType,
    LoadCalculationType, LoadGrade, PanelSupplyMode, PanelType, SldCircuitType,
    WireSizeCalculation,
};
use crate::electrical::project::Project;
use crate::electrical::value_objects::{
    BreakerSpec, FixtureLoad, LoadCalculation, PhaseInfo, Rating, SurgeProtector,
    WiringSpec,
};

// ── Test helpers ──────────────────────────────────────────────────────

fn make_transformer(id: &str) -> Transformer {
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

fn make_panel(id: &str) -> Panel {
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

fn make_fixture(id: &str) -> ElectricalFixture {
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

fn make_circuit(id: &str, src: &str, dests: &[&str], dest_type: CircuitDestinationType) -> Circuit {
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

fn empty_project() -> Project {
    Project::new()
}

// ── build_tree tests ──────────────────────────────────────────────────

#[test]
fn build_tree_empty_project_returns_empty() {
    let proj = empty_project();
    let tree = build_tree(&proj);
    assert!(tree.is_empty());
}

#[test]
fn build_tree_single_transformer() {
    let proj = Project {
        transformers: vec![make_transformer("T1")],
        ..empty_project()
    };
    let tree = build_tree(&proj);
    assert_eq!(tree.len(), 1);
    assert_eq!(tree[0].id, "T1");
    assert_eq!(tree[0].node_type, NodeType::Transformer);
    assert!(tree[0].children.is_empty());
}

#[test]
fn build_tree_three_level_tree() {
    let proj = Project {
        transformers: vec![make_transformer("T1")],
        panels: vec![make_panel("P1")],
        fixtures: vec![make_fixture("F1")],
        circuits: vec![
            make_circuit("c1", "T1", &["P1"], CircuitDestinationType::Pdb),
            make_circuit("c2", "P1", &["F1"], CircuitDestinationType::Fixture),
        ],
        ..empty_project()
    };
    let tree = build_tree(&proj);
    assert_eq!(tree.len(), 1);
    assert_eq!(tree[0].id, "T1");
    assert_eq!(tree[0].children.len(), 1);
    assert_eq!(tree[0].children[0].id, "P1");
    assert_eq!(tree[0].children[0].node_type, NodeType::Panel);
    assert_eq!(tree[0].children[0].children.len(), 1);
    assert_eq!(tree[0].children[0].children[0].id, "F1");
    assert_eq!(tree[0].children[0].children[0].node_type, NodeType::Fixture);
    assert!(tree[0].children[0].children[0].children.is_empty());
}

// ── create_node tests ─────────────────────────────────────────────────

#[test]
fn create_node_transformer_no_parent() {
    let mut proj = empty_project();
    let req = CreateNodeRequest {
        node_type: NodeType::Transformer,
        parent_id: None,
        name: "T1".to_string(),
        mark: Some("T1".to_string()),
    };
    let id = create_node(&mut proj, req).expect("should create transformer");
    assert_eq!(proj.transformers.len(), 1);
    assert_eq!(proj.transformers[0].id, id);
    assert_eq!(proj.transformers[0].name, "T1");
}

#[test]
fn create_node_transformer_with_parent_errors() {
    let mut proj = empty_project();
    let req = CreateNodeRequest {
        node_type: NodeType::Transformer,
        parent_id: Some("P1".to_string()),
        name: "T1".to_string(),
        mark: None,
    };
    assert!(create_node(&mut proj, req).is_err());
}

#[test]
fn create_node_panel_under_transformer() {
    let mut proj = Project {
        transformers: vec![make_transformer("T1")],
        ..empty_project()
    };
    let req = CreateNodeRequest {
        node_type: NodeType::Panel,
        parent_id: Some("T1".to_string()),
        name: "P1".to_string(),
        mark: Some("1AL".to_string()),
    };
    let id = create_node(&mut proj, req).expect("should create panel");
    assert_eq!(proj.panels.len(), 1);
    assert_eq!(proj.panels[0].id, id);
    assert_eq!(proj.circuits.len(), 1);
    assert_eq!(proj.circuits[0].source_panel_id, "T1");
    assert_eq!(proj.circuits[0].destination_ids, vec![id]);
}

#[test]
fn create_node_fixture_under_panel() {
    let mut proj = Project {
        transformers: vec![make_transformer("T1")],
        panels: vec![make_panel("P1")],
        circuits: vec![make_circuit("c0", "T1", &["P1"], CircuitDestinationType::Pdb)],
        ..empty_project()
    };
    let req = CreateNodeRequest {
        node_type: NodeType::Fixture,
        parent_id: Some("P1".to_string()),
        name: "F1".to_string(),
        mark: None,
    };
    let id = create_node(&mut proj, req).expect("should create fixture");
    assert_eq!(proj.fixtures.len(), 1);
    assert_eq!(proj.fixtures[0].id, id);
    assert_eq!(proj.circuits.len(), 2); // original + new
    assert_eq!(proj.circuits[1].destination_type, CircuitDestinationType::Fixture);
}

#[test]
fn create_node_fixture_under_transformer_errors() {
    let mut proj = Project {
        transformers: vec![make_transformer("T1")],
        ..empty_project()
    };
    let req = CreateNodeRequest {
        node_type: NodeType::Fixture,
        parent_id: Some("T1".to_string()),
        name: "F1".to_string(),
        mark: None,
    };
    assert!(create_node(&mut proj, req).is_err());
}

#[test]
fn create_node_invalid_parent_errors() {
    let mut proj = empty_project();
    let req = CreateNodeRequest {
        node_type: NodeType::Panel,
        parent_id: Some("nonexistent".to_string()),
        name: "P1".to_string(),
        mark: None,
    };
    assert!(create_node(&mut proj, req).is_err());
}

// ── delete_node tests ─────────────────────────────────────────────────

#[test]
fn delete_node_leaf() {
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
    delete_node(&mut proj, "F1").expect("should delete fixture");
    assert!(proj.fixtures.is_empty());
    assert_eq!(proj.circuits.len(), 1); // only T1→P1 remains
}

#[test]
fn delete_node_cascade() {
    let mut proj = Project {
        transformers: vec![make_transformer("T1")],
        panels: vec![make_panel("P1")],
        fixtures: vec![make_fixture("F1"), make_fixture("F2")],
        circuits: vec![
            make_circuit("c1", "T1", &["P1"], CircuitDestinationType::Pdb),
            make_circuit("c2", "P1", &["F1"], CircuitDestinationType::Fixture),
            make_circuit("c3", "P1", &["F2"], CircuitDestinationType::Fixture),
        ],
        ..empty_project()
    };
    delete_node(&mut proj, "P1").expect("should cascade delete");
    assert!(proj.panels.is_empty());
    assert!(proj.fixtures.is_empty());
    assert!(proj.circuits.is_empty());
}

#[test]
fn delete_node_transformer_clears_all() {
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
    delete_node(&mut proj, "T1").expect("should delete transformer");
    assert!(proj.transformers.is_empty());
    assert!(proj.panels.is_empty());
    assert!(proj.fixtures.is_empty());
    assert!(proj.circuits.is_empty());
}

#[test]
fn delete_node_not_found_errors() {
    let mut proj = empty_project();
    assert!(delete_node(&mut proj, "nonexistent").is_err());
}

// ── move_node tests ───────────────────────────────────────────────────

#[test]
fn move_node_to_new_parent() {
    let mut proj = Project {
        transformers: vec![make_transformer("T1")],
        panels: vec![make_panel("P1"), make_panel("P2")],
        circuits: vec![
            make_circuit("c1", "T1", &["P1"], CircuitDestinationType::Pdb),
            make_circuit("c2", "T1", &["P2"], CircuitDestinationType::Pdb),
        ],
        ..empty_project()
    };
    // Move P2 from T1 to P1
    move_node(&mut proj, "P2", "P1").expect("should move panel");
    let p2_circuit = proj.circuits.iter().find(|c| c.destination_ids.contains(&"P2".to_string()));
    assert!(p2_circuit.is_some());
    assert_eq!(p2_circuit.unwrap().source_panel_id, "P1");
}

#[test]
fn move_node_to_descendant_errors() {
    let mut proj = Project {
        transformers: vec![make_transformer("T1")],
        panels: vec![make_panel("P1"), make_panel("P2")],
        circuits: vec![
            make_circuit("c1", "T1", &["P1"], CircuitDestinationType::Pdb),
            make_circuit("c2", "P1", &["P2"], CircuitDestinationType::Pdb),
        ],
        ..empty_project()
    };
    // Moving P1 under P2 would create a cycle (P1→P2→P1)
    assert!(move_node(&mut proj, "P1", "P2").is_err());
}

#[test]
fn move_node_transformer_errors() {
    let mut proj = Project {
        transformers: vec![make_transformer("T1"), make_transformer("T2")],
        panels: vec![make_panel("P1")],
        circuits: vec![make_circuit("c1", "T1", &["P1"], CircuitDestinationType::Pdb)],
        ..empty_project()
    };
    assert!(move_node(&mut proj, "T1", "T2").is_err());
}

#[test]
fn move_node_fixture_to_transformer_errors() {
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
    assert!(move_node(&mut proj, "F1", "T1").is_err());
}

// ── update_node tests ─────────────────────────────────────────────────

#[test]
fn update_node_name() {
    let mut proj = Project {
        transformers: vec![make_transformer("T1")],
        ..empty_project()
    };
    let patch = PatchNode::Transformer {
        name: Some("New Name".to_string()),
        mark: None,
        load_calc: None,
        phase_info: None,
        rating: None,
    };
    update_node(&mut proj, "T1", patch).expect("should update");
    assert_eq!(proj.transformers[0].name, "New Name");
}

#[test]
fn update_node_type_mismatch_errors() {
    let mut proj = Project {
        transformers: vec![make_transformer("T1")],
        ..empty_project()
    };
    let patch = PatchNode::Panel {
        name: Some("x".to_string()),
        mark: None,
        panel_type: None,
        supply_mode: None,
        is_manual_override: None,
        load_calc: None,
        phase_info: None,
        rating: None,
        surge_protector: None,
        slots: None,
        max_slot_count: None,
        repeat_count: None,
    };
    assert!(update_node(&mut proj, "T1", patch).is_err());
}

#[test]
fn update_node_not_found_errors() {
    let mut proj = empty_project();
    let patch = PatchNode::Transformer {
        name: Some("x".to_string()),
        mark: None,
        load_calc: None,
        phase_info: None,
        rating: None,
    };
    assert!(update_node(&mut proj, "nonexistent", patch).is_err());
}

// ── reorder_children tests ─────────────────────────────────────────────

#[test]
fn reorder_children_normal() {
    let mut proj = Project {
        transformers: vec![make_transformer("T1")],
        panels: vec![make_panel("P1"), make_panel("P2"), make_panel("P3")],
        circuits: vec![
            make_circuit("c1", "T1", &["P1"], CircuitDestinationType::Pdb),
            make_circuit("c2", "T1", &["P2"], CircuitDestinationType::Pdb),
            make_circuit("c3", "T1", &["P3"], CircuitDestinationType::Pdb),
        ],
        ..empty_project()
    };
    // Reverse order: P3, P2, P1
    reorder_children(&mut proj, "T1", vec!["P3".to_string(), "P2".to_string(), "P1".to_string()])
        .expect("should reorder");
    let tree = build_tree(&proj);
    let children = &tree[0].children;
    assert_eq!(children.len(), 3);
    assert_eq!(children[0].id, "P3");
    assert_eq!(children[1].id, "P2");
    assert_eq!(children[2].id, "P1");
}

#[test]
fn reorder_children_mismatch_errors() {
    let mut proj = Project {
        transformers: vec![make_transformer("T1")],
        panels: vec![make_panel("P1"), make_panel("P2")],
        circuits: vec![
            make_circuit("c1", "T1", &["P1"], CircuitDestinationType::Pdb),
            make_circuit("c2", "T1", &["P2"], CircuitDestinationType::Pdb),
        ],
        ..empty_project()
    };
    // Wrong count
    assert!(reorder_children(&mut proj, "T1", vec!["P1".to_string()]).is_err());
    // Wrong set
    assert!(reorder_children(&mut proj, "T1", vec!["P1".to_string(), "nonexistent".to_string()]).is_err());
}

// ── get_node tests ─────────────────────────────────────────────────────

#[test]
fn get_node_transformer() {
    let proj = Project {
        transformers: vec![make_transformer("T1")],
        ..empty_project()
    };
    let data = get_node(&proj, "T1").expect("should find");
    match data {
        NodeData::Transformer { data: t } => assert_eq!(t.id, "T1"),
        _ => panic!("expected NodeData::Transformer"),
    }
}

#[test]
fn get_node_panel() {
    let proj = Project {
        panels: vec![make_panel("P1")],
        ..empty_project()
    };
    let data = get_node(&proj, "P1").expect("should find");
    match data {
        NodeData::Panel { data: p } => assert_eq!(p.id, "P1"),
        _ => panic!("expected NodeData::Panel"),
    }
}

#[test]
fn get_node_fixture() {
    let proj = Project {
        fixtures: vec![make_fixture("F1")],
        ..empty_project()
    };
    let data = get_node(&proj, "F1").expect("should find");
    match data {
        NodeData::Fixture { data: f } => assert_eq!(f.id, "F1"),
        _ => panic!("expected NodeData::Fixture"),
    }
}

#[test]
fn get_node_not_found_errors() {
    let proj = empty_project();
    assert!(get_node(&proj, "nonexistent").is_err());
}

// ── Reference Data CRUD tests ────────────────────────────────────────

#[test]
fn create_ref_load_classification() {
    let mut proj = empty_project();
    let req = CreateRefRequest {
        ref_type: RefType::LoadClassification,
        name: "Lighting".to_string(),
        load_grade: Some(LoadGrade::Common),
        insulation: None,
        wire_size_calculation: None,
    };
    let id = create_ref(&mut proj, req).expect("should create");
    assert_eq!(proj.load_classifications.len(), 1);
    assert_eq!(proj.load_classifications[0].id, id);
    assert_eq!(proj.load_classifications[0].name, "Lighting");
    assert!(!proj.load_classifications[0].is_system_defined);
}

#[test]
fn create_ref_wire_type() {
    let mut proj = empty_project();
    let req = CreateRefRequest {
        ref_type: RefType::WireType,
        name: "BV-2.5".to_string(),
        load_grade: None,
        insulation: Some("PVC".to_string()),
        wire_size_calculation: Some(WireSizeCalculation::SinglePhase),
    };
    let id = create_ref(&mut proj, req).expect("should create");
    assert_eq!(proj.wire_types.len(), 1);
    assert_eq!(proj.wire_types[0].id, id);
    assert_eq!(proj.wire_types[0].insulation, "PVC");
}

#[test]
fn create_ref_conduit_type() {
    let mut proj = empty_project();
    let req = CreateRefRequest {
        ref_type: RefType::ConduitType,
        name: "SC20".to_string(),
        load_grade: None,
        insulation: None,
        wire_size_calculation: None,
    };
    create_ref(&mut proj, req).expect("should create");
    assert_eq!(proj.conduit_types.len(), 1);
}

#[test]
fn create_ref_cable_tray_type() {
    let mut proj = empty_project();
    let req = CreateRefRequest {
        ref_type: RefType::CableTrayType,
        name: "LQ-100".to_string(),
        load_grade: None,
        insulation: None,
        wire_size_calculation: None,
    };
    create_ref(&mut proj, req).expect("should create");
    assert_eq!(proj.cable_tray_types.len(), 1);
}

#[test]
fn update_ref_name() {
    let mut proj = empty_project();
    let id = create_ref(&mut proj, CreateRefRequest {
        ref_type: RefType::ConduitType,
        name: "Old".to_string(),
        load_grade: None, insulation: None, wire_size_calculation: None,
    }).unwrap();
    update_ref(&mut proj, &id, PatchRef::ConduitType {
        name: Some("New".to_string()),
    }).expect("should update");
    assert_eq!(proj.conduit_types[0].name, "New");
}

#[test]
fn update_ref_system_defined_errors() {
    let mut proj = empty_project();
    proj.load_classifications.push(LoadClassification {
        id: "sys-1".to_string(),
        name: "System".to_string(),
        load_grade: LoadGrade::Common,
        is_system_defined: true,
        user_assignable: true,
    });
    let result = update_ref(&mut proj, "sys-1", PatchRef::LoadClassification {
        name: Some("Hack".to_string()),
        load_grade: None,
        user_assignable: None,
    });
    assert!(result.is_err());
}

#[test]
fn update_ref_system_defined_allows_user_assignable() {
    let mut proj = empty_project();
    proj.load_classifications.push(LoadClassification {
        id: "sys-1".to_string(),
        name: "System".to_string(),
        load_grade: LoadGrade::Common,
        is_system_defined: true,
        user_assignable: true,
    });
    update_ref(&mut proj, "sys-1", PatchRef::LoadClassification {
        name: None,
        load_grade: None,
        user_assignable: Some(false),
    }).expect("should allow user_assignable edit");
    assert!(!proj.load_classifications[0].user_assignable);
}

#[test]
fn delete_ref_no_references() {
    let mut proj = empty_project();
    let id = create_ref(&mut proj, CreateRefRequest {
        ref_type: RefType::ConduitType,
        name: "SC20".to_string(),
        load_grade: None, insulation: None, wire_size_calculation: None,
    }).unwrap();
    delete_ref(&mut proj, &id).expect("should delete");
    assert!(proj.conduit_types.is_empty());
}

#[test]
fn delete_ref_in_use_errors() {
    let mut proj = empty_project();
    let lc_id = create_ref(&mut proj, CreateRefRequest {
        ref_type: RefType::LoadClassification,
        name: "Lighting".to_string(),
        load_grade: Some(LoadGrade::Common),
        insulation: None, wire_size_calculation: None,
    }).unwrap();
    // Simulate usage by a fixture.
    proj.fixtures.push(ElectricalFixture {
        id: "f1".to_string(),
        name: "F1".to_string(),
        category: FixtureType::Lighting,
        load_classification_id: lc_id.clone(),
        load_calc: FixtureLoad::default(),
        load_classification_ids: vec![lc_id.clone()],
        calculation_classification_id: String::new(),
    });
    assert!(delete_ref(&mut proj, &lc_id).is_err());
}

#[test]
fn delete_ref_system_defined_errors() {
    let mut proj = empty_project();
    proj.load_classifications.push(LoadClassification {
        id: "sys-1".to_string(),
        name: "System".to_string(),
        load_grade: LoadGrade::Common,
        is_system_defined: true,
        user_assignable: true,
    });
    assert!(delete_ref(&mut proj, "sys-1").is_err());
}

// ── Circuit edit tests ───────────────────────────────────────────────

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
    // Set a slot first.
    proj.circuits[0].start_slot_index = Some(3);
    // Clear it with Some(None).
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

// ── enrich_derived_fields tests ───────────────────────────────────────

#[test]
fn enrich_derived_fields_populates_panel() {
    let mut proj = Project {
        load_classifications: vec![LoadClassification {
            id: "lc-1".to_string(),
            name: "Lighting".to_string(),
            load_grade: LoadGrade::Common,
            is_system_defined: false,
            user_assignable: true,
        }],
        transformers: vec![make_transformer("T1")],
        panels: vec![make_panel("P1")],
        fixtures: vec![ElectricalFixture {
            id: "f1".to_string(),
            name: "F1".to_string(),
            category: FixtureType::Lighting,
            load_classification_id: "lc-1".to_string(),
            load_calc: FixtureLoad::default(),
            load_classification_ids: vec!["lc-1".to_string()],
            calculation_classification_id: String::new(),
        }],
        circuits: vec![
            make_circuit("c1", "T1", &["P1"], CircuitDestinationType::Pdb),
            make_circuit("c2", "P1", &["f1"], CircuitDestinationType::Fixture),
        ],
        ..empty_project()
    };
    enrich_derived_fields(&mut proj).expect("should enrich");
    let panel = &proj.panels[0];
    assert!(panel.load_classification_ids.contains(&"lc-1".to_string()));
    assert_eq!(panel.calculation_classification_id, "lc-1");
    // Transformer should also have the aggregated ID.
    assert!(proj.transformers[0].load_classification_ids.contains(&"lc-1".to_string()));
}

#[test]
fn enrich_derived_fields_fire_grade_priority() {
    let mut proj = Project {
        load_classifications: vec![
            LoadClassification {
                id: "lc-common".to_string(),
                name: "Common".to_string(),
                load_grade: LoadGrade::Common,
                is_system_defined: false, user_assignable: true,
            },
            LoadClassification {
                id: "lc-fire".to_string(),
                name: "Fire".to_string(),
                load_grade: LoadGrade::Fire,
                is_system_defined: false, user_assignable: true,
            },
        ],
        transformers: vec![make_transformer("T1")],
        panels: vec![make_panel("P1")],
        fixtures: vec![
            ElectricalFixture {
                id: "f1".to_string(), name: "F1".to_string(),
                category: FixtureType::Lighting,
                load_classification_id: "lc-common".to_string(),
                load_calc: FixtureLoad::default(),
                load_classification_ids: vec!["lc-common".to_string()],
                calculation_classification_id: String::new(),
            },
            ElectricalFixture {
                id: "f2".to_string(), name: "F2".to_string(),
                category: FixtureType::Lighting,
                load_classification_id: "lc-fire".to_string(),
                load_calc: FixtureLoad::default(),
                load_classification_ids: vec!["lc-fire".to_string()],
                calculation_classification_id: String::new(),
            },
        ],
        circuits: vec![
            make_circuit("c1", "T1", &["P1"], CircuitDestinationType::Pdb),
            make_circuit("c2", "P1", &["f1"], CircuitDestinationType::Fixture),
            make_circuit("c3", "P1", &["f2"], CircuitDestinationType::Fixture),
        ],
        ..empty_project()
    };
    enrich_derived_fields(&mut proj).expect("should enrich");
    // Panel should have both IDs, with fire taking priority.
    let panel = &proj.panels[0];
    assert!(panel.load_classification_ids.contains(&"lc-common".to_string()));
    assert!(panel.load_classification_ids.contains(&"lc-fire".to_string()));
    assert_eq!(panel.calculation_classification_id, "lc-fire");
}

// ── validate_project tests ───────────────────────────────────────────

#[test]
fn validate_project_clean() {
    let proj = Project {
        transformers: vec![make_transformer("T1")],
        panels: vec![make_panel("P1")],
        fixtures: vec![make_fixture("F1")],
        circuits: vec![
            make_circuit("c1", "T1", &["P1"], CircuitDestinationType::Pdb),
            make_circuit("c2", "P1", &["F1"], CircuitDestinationType::Fixture),
        ],
        ..empty_project()
    };
    assert!(validate_project(&proj).is_ok());
}

#[test]
fn validate_project_dangling_ref() {
    let proj = Project {
        circuits: vec![make_circuit("c1", "nonexistent", &["P1"], CircuitDestinationType::Pdb)],
        ..empty_project()
    };
    let result = validate_project(&proj);
    assert!(result.is_err());
    let errors = result.unwrap_err();
    assert!(errors.iter().any(|e| e.code == "DANGLING_SOURCE_REF"));
}

// ── get_downstream_fixtures tests ────────────────────────────────────

#[test]
fn get_downstream_fixtures_three_level() {
    let proj = Project {
        transformers: vec![make_transformer("T1")],
        panels: vec![make_panel("P1"), make_panel("P2")],
        fixtures: vec![make_fixture("F1"), make_fixture("F2")],
        circuits: vec![
            make_circuit("c1", "T1", &["P1"], CircuitDestinationType::Pdb),
            make_circuit("c2", "P1", &["P2"], CircuitDestinationType::Pdb),
            make_circuit("c3", "P1", &["F1"], CircuitDestinationType::Fixture),
            make_circuit("c4", "P2", &["F2"], CircuitDestinationType::Fixture),
        ],
        ..empty_project()
    };
    let fixtures = get_downstream_fixtures(&proj, "P1");
    assert_eq!(fixtures.len(), 2);
    assert!(fixtures.contains(&"F1".to_string()));
    assert!(fixtures.contains(&"F2".to_string()));
}

#[test]
fn get_downstream_fixtures_empty() {
    let proj = Project {
        panels: vec![make_panel("P1")],
        ..empty_project()
    };
    let fixtures = get_downstream_fixtures(&proj, "P1");
    assert!(fixtures.is_empty());
}

// ── get_refs_by_type tests ───────────────────────────────────────────

#[test]
fn get_refs_by_type_empty_returns_empty() {
    let proj = empty_project();
    let items = get_refs_by_type(&proj, RefType::LoadClassification);
    assert!(items.is_empty());
}

#[test]
fn get_refs_by_type_returns_load_classifications() {
    let proj = Project {
        load_classifications: vec![
            LoadClassification {
                id: "lc1".into(),
                name: "UserLC".into(),
                load_grade: LoadGrade::Common,
                is_system_defined: false,
                user_assignable: true,
            },
            LoadClassification {
                id: "lc2".into(),
                name: "SystemLC".into(),
                load_grade: LoadGrade::Fire,
                is_system_defined: true,
                user_assignable: true,
            },
        ],
        ..empty_project()
    };
    let items = get_refs_by_type(&proj, RefType::LoadClassification);
    assert_eq!(items.len(), 2);
    // System-defined should sort first.
    assert_eq!(items[0].id, "lc2");
    assert_eq!(items[0].is_system_defined, true);
    assert_eq!(items[0].load_grade, Some(LoadGrade::Fire));
    assert_eq!(items[1].id, "lc1");
    assert_eq!(items[1].user_assignable, Some(true));
}

#[test]
fn get_refs_by_type_returns_wire_types() {
    use crate::electrical::entities::WireType;
    let proj = Project {
        wire_types: vec![WireType {
            id: "wt1".into(),
            name: "BV".into(),
            insulation: "PVC".into(),
            is_system_defined: false,
            wire_size_calculation: WireSizeCalculation::ThreePhase,
        }],
        ..empty_project()
    };
    let items = get_refs_by_type(&proj, RefType::WireType);
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].insulation, Some("PVC".to_string()));
    assert_eq!(items[0].wire_size_calculation, Some(WireSizeCalculation::ThreePhase));
    assert_eq!(items[0].user_assignable, None);
}

// ── get_project_summary tests ────────────────────────────────────────

#[test]
fn get_project_summary_empty() {
    let proj = empty_project();
    let s = get_project_summary(&proj);
    assert_eq!(s.transformer_count, 0);
    assert_eq!(s.panel_count, 0);
    assert_eq!(s.fixture_count, 0);
    assert_eq!(s.circuit_count, 0);
    assert_eq!(s.total_pe, 0.0);
}

#[test]
fn get_project_summary_three_level_tree() {
    let proj = Project {
        transformers: vec![make_transformer("T1")],
        panels: vec![make_panel("P1")],
        fixtures: vec![
            ElectricalFixture {
                id: "F1".into(),
                name: "F1".into(),
                category: FixtureType::Lighting,
                load_classification_id: String::new(),
                load_calc: FixtureLoad { kx: 0.8, pe: 1.5, cosphi: 0.9 },
                load_classification_ids: Vec::new(),
                calculation_classification_id: String::new(),
            },
            ElectricalFixture {
                id: "F2".into(),
                name: "F2".into(),
                category: FixtureType::Lighting,
                load_classification_id: String::new(),
                load_calc: FixtureLoad { kx: 0.8, pe: 2.5, cosphi: 0.9 },
                load_classification_ids: Vec::new(),
                calculation_classification_id: String::new(),
            },
        ],
        circuits: vec![
            make_circuit("c1", "T1", &["P1"], CircuitDestinationType::Pdb),
            make_circuit("c2", "P1", &["F1"], CircuitDestinationType::Fixture),
            make_circuit("c3", "P1", &["F2"], CircuitDestinationType::Fixture),
        ],
        ..empty_project()
    };
    let s = get_project_summary(&proj);
    assert_eq!(s.transformer_count, 1);
    assert_eq!(s.panel_count, 1);
    assert_eq!(s.fixture_count, 2);
    assert_eq!(s.circuit_count, 3);
    assert!((s.total_pe - 4.0).abs() < 1e-9);
}

// ── get_node_path tests ──────────────────────────────────────────────

#[test]
fn get_node_path_root_returns_single_element() {
    let proj = Project {
        transformers: vec![make_transformer("T1")],
        ..empty_project()
    };
    let path = get_node_path(&proj, "T1").expect("should return path");
    assert_eq!(path.len(), 1);
    assert_eq!(path[0].id, "T1");
    assert_eq!(path[0].node_type, NodeType::Transformer);
}

#[test]
fn get_node_path_three_level() {
    let proj = Project {
        transformers: vec![make_transformer("T1")],
        panels: vec![make_panel("P1")],
        fixtures: vec![make_fixture("F1")],
        circuits: vec![
            make_circuit("c1", "T1", &["P1"], CircuitDestinationType::Pdb),
            make_circuit("c2", "P1", &["F1"], CircuitDestinationType::Fixture),
        ],
        ..empty_project()
    };
    let path = get_node_path(&proj, "F1").expect("should return path");
    assert_eq!(path.len(), 3);
    assert_eq!(path[0].id, "T1");
    assert_eq!(path[1].id, "P1");
    assert_eq!(path[2].id, "F1");
}

#[test]
fn get_node_path_not_found_errors() {
    let proj = empty_project();
    assert!(get_node_path(&proj, "nonexistent").is_err());
}

// ── search_nodes tests ───────────────────────────────────────────────

#[test]
fn search_nodes_by_name() {
    let proj = Project {
        transformers: vec![make_transformer("T1")],
        panels: vec![Panel { name: "Lighting".into(), ..make_panel("P1") }],
        ..empty_project()
    };
    let results = search_nodes(&proj, "light");
    assert_eq!(results.len(), 1);
    match &results[0] {
        NodeData::Panel { data } => assert_eq!(data.id, "P1"),
        _ => panic!("expected panel"),
    }
}

#[test]
fn search_nodes_by_mark() {
    let proj = Project {
        transformers: vec![Transformer { mark: "T1".into(), ..make_transformer("T-A") }],
        ..empty_project()
    };
    let results = search_nodes(&proj, "T1");
    assert_eq!(results.len(), 1);
}

#[test]
fn search_nodes_empty_query_returns_empty() {
    let proj = Project {
        transformers: vec![make_transformer("T1")],
        ..empty_project()
    };
    assert!(search_nodes(&proj, "").is_empty());
}

// ── get_panel_direct_children tests ──────────────────────────────────

#[test]
fn get_panel_direct_children_returns_panels_and_fixtures() {
    let proj = Project {
        transformers: vec![make_transformer("T1")],
        panels: vec![make_panel("P1"), make_panel("P2")],
        fixtures: vec![make_fixture("F1")],
        circuits: vec![
            make_circuit("c1", "T1", &["P1"], CircuitDestinationType::Pdb),
            make_circuit("c2", "P1", &["P2"], CircuitDestinationType::Pdb),
            make_circuit("c3", "P1", &["F1"], CircuitDestinationType::Fixture),
        ],
        ..empty_project()
    };
    let children = get_panel_direct_children(&proj, "P1").expect("ok");
    assert_eq!(children.panels.len(), 1);
    assert_eq!(children.panels[0].id, "P2");
    assert_eq!(children.fixtures.len(), 1);
    assert_eq!(children.fixtures[0].id, "F1");
}

#[test]
fn get_panel_direct_children_leaf_panel() {
    let proj = Project {
        panels: vec![make_panel("P1")],
        fixtures: vec![make_fixture("F1")],
        circuits: vec![make_circuit("c1", "P1", &["F1"], CircuitDestinationType::Fixture)],
        ..empty_project()
    };
    let children = get_panel_direct_children(&proj, "P1").expect("ok");
    assert!(children.panels.is_empty());
    assert_eq!(children.fixtures.len(), 1);
}

#[test]
fn get_panel_direct_children_not_found_errors() {
    let proj = empty_project();
    assert!(get_panel_direct_children(&proj, "nonexistent").is_err());
}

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
    // Panel.slots should now contain slot 1.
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
    // 0 is invalid.
    assert!(assign_slot(&mut proj, "c1", 0).is_err());
    // 25 > max_slot_count (24) is invalid.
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
    // Try to assign c2 to the same slot 1.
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
    // Move c1 from slot 1 to slot 2.
    assign_slot(&mut proj, "c1", 2).expect("reassign");
    let circuit = proj.circuits.iter().find(|c| c.id == "c1").unwrap();
    assert_eq!(circuit.start_slot_index, Some(2));
    // Slot 1 entry should have been removed (no other circuit uses it).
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
    // No slot assigned — should still succeed.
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
    use crate::electrical::value_objects::PhaseInfo;
    use crate::electrical::enums::{Phase, Voltage};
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
    // Slot 1 → A, slot 2 → B, slot 3 → C, slot 4 → A again.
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
    use crate::electrical::value_objects::PhaseInfo;
    use crate::electrical::enums::{Phase, Voltage};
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
    use crate::electrical::value_objects::PhaseInfo;
    use crate::electrical::enums::{Phase, Voltage};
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
                id: "F1".into(),
                name: "F1".into(),
                category: FixtureType::Lighting,
                load_classification_id: String::new(),
                load_calc: FixtureLoad { kx: 1.0, pe: 3.0, cosphi: 1.0 },
                load_classification_ids: Vec::new(),
                calculation_classification_id: String::new(),
            },
            ElectricalFixture {
                id: "F2".into(),
                name: "F2".into(),
                category: FixtureType::Lighting,
                load_classification_id: String::new(),
                load_calc: FixtureLoad { kx: 1.0, pe: 2.0, cosphi: 1.0 },
                load_classification_ids: Vec::new(),
                calculation_classification_id: String::new(),
            },
            ElectricalFixture {
                id: "F3".into(),
                name: "F3".into(),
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
                c.start_slot_index = Some(1); // Phase A
                c
            },
            {
                let mut c = make_circuit("c2", "P1", &["F2"], CircuitDestinationType::Fixture);
                c.start_slot_index = Some(2); // Phase B
                c
            },
            {
                let mut c = make_circuit("c3", "P1", &["F3"], CircuitDestinationType::Fixture);
                c.start_slot_index = Some(3); // Phase C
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
    // imbalance = max(3,2,1) - min(3,2,1) = 3 - 1 = 2
    assert!((bal.imbalance - 2.0).abs() < 1e-9);
}

#[test]
fn get_phase_balance_skips_unassigned_slot_circuits() {
    let proj = Project {
        panels: vec![make_panel("P1")],
        fixtures: vec![make_fixture("F1")],
        circuits: vec![
            make_circuit("c1", "P1", &["F1"], CircuitDestinationType::Fixture),
            // c1 has no slot assigned.
        ],
        ..empty_project()
    };
    let bal = get_phase_balance(&proj, "P1").expect("ok");
    assert_eq!(bal.circuit_count, 0);
    assert!((bal.single_phase_pj - 0.0).abs() < 1e-9);
}

// ── clone_subtree tests ──────────────────────────────────────────────

#[test]
fn clone_subtree_simple_panel_with_fixture() {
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
    let new_id = clone_subtree(
        &mut proj,
        CloneSubtreeRequest {
            source_node_id: "P1".to_string(),
            new_parent_id: "T1".to_string(),
            new_name: Some("ClonedP1".to_string()),
            new_mark: Some("2AL".to_string()),
        },
    )
    .expect("should clone");
    // Originals still exist.
    assert_eq!(proj.panels.iter().filter(|p| p.id == "P1").count(), 1);
    // Clone added.
    assert_eq!(proj.panels.len(), 2);
    let cloned = proj.panels.iter().find(|p| p.id == new_id).unwrap();
    assert_eq!(cloned.name, "ClonedP1");
    assert_eq!(cloned.mark, "2AL");
    assert!(cloned.slots.is_empty()); // Slots not copied.
    // New circuit connecting T1 → new_id should exist.
    assert!(proj.circuits.iter().any(|c| c.source_panel_id == "T1" && c.destination_ids.contains(&new_id)));
    // Original fixture F1 still there; a new fixture should be present.
    assert_eq!(proj.fixtures.len(), 2);
}

#[test]
fn clone_subtree_nested_panels() {
    let mut proj = Project {
        transformers: vec![make_transformer("T1")],
        panels: vec![make_panel("P1"), make_panel("P2")],
        fixtures: vec![make_fixture("F1")],
        circuits: vec![
            make_circuit("c1", "T1", &["P1"], CircuitDestinationType::Pdb),
            make_circuit("c2", "P1", &["P2"], CircuitDestinationType::Pdb),
            make_circuit("c3", "P2", &["F1"], CircuitDestinationType::Fixture),
        ],
        ..empty_project()
    };
    let new_id = clone_subtree(
        &mut proj,
        CloneSubtreeRequest {
            source_node_id: "P1".to_string(),
            new_parent_id: "T1".to_string(),
            new_name: None,
            new_mark: None,
        },
    )
    .expect("should clone nested");
    // Original: 2 panels + 1 fixture. Cloned: 2 panels + 1 fixture. Total: 4 + 2.
    assert_eq!(proj.panels.len(), 4);
    assert_eq!(proj.fixtures.len(), 2);
    // Circuits: original 3 + cloned internal (c2 equiv) + cloned internal (c3 equiv) + new root edge = 6.
    assert_eq!(proj.circuits.len(), 6);
    // New root connects to T1.
    assert!(proj.circuits.iter().any(|c| c.source_panel_id == "T1" && c.destination_ids.contains(&new_id)));
}

#[test]
fn clone_subtree_transformer_rejected() {
    let mut proj = Project {
        transformers: vec![make_transformer("T1"), make_transformer("T2")],
        ..empty_project()
    };
    let err = clone_subtree(
        &mut proj,
        CloneSubtreeRequest {
            source_node_id: "T1".to_string(),
            new_parent_id: "T2".to_string(),
            new_name: None,
            new_mark: None,
        },
    )
    .unwrap_err();
    match err {
        TreeError::CannotCloneTransformer => {}
        _ => panic!("expected CannotCloneTransformer"),
    }
}

#[test]
fn clone_subtree_invalid_parent_errors() {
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
    // F1 is a fixture — not a valid parent for a Panel.
    assert!(clone_subtree(
        &mut proj,
        CloneSubtreeRequest {
            source_node_id: "P1".to_string(),
            new_parent_id: "F1".to_string(),
            new_name: None,
            new_mark: None,
        }
    )
    .is_err());
}

#[test]
fn clone_subtree_source_not_found_errors() {
    let mut proj = Project {
        transformers: vec![make_transformer("T1")],
        ..empty_project()
    };
    assert!(clone_subtree(
        &mut proj,
        CloneSubtreeRequest {
            source_node_id: "nonexistent".to_string(),
            new_parent_id: "T1".to_string(),
            new_name: None,
            new_mark: None,
        }
    )
    .is_err());
}

// ── batch_delete_nodes tests ─────────────────────────────────────────

#[test]
fn batch_delete_nodes_independent() {
    let mut proj = Project {
        transformers: vec![make_transformer("T1")],
        panels: vec![make_panel("P1"), make_panel("P2")],
        fixtures: vec![make_fixture("F1"), make_fixture("F2")],
        circuits: vec![
            make_circuit("c1", "T1", &["P1"], CircuitDestinationType::Pdb),
            make_circuit("c2", "T1", &["P2"], CircuitDestinationType::Pdb),
            make_circuit("c3", "P1", &["F1"], CircuitDestinationType::Fixture),
            make_circuit("c4", "P2", &["F2"], CircuitDestinationType::Fixture),
        ],
        ..empty_project()
    };
    let count = batch_delete_nodes(&mut proj, &["F1".to_string(), "F2".to_string()]).expect("ok");
    assert_eq!(count, 2);
    assert!(proj.fixtures.is_empty());
    // Circuits c3 and c4 should be removed (referenced F1 and F2).
    assert_eq!(proj.circuits.len(), 2);
}

#[test]
fn batch_delete_nodes_with_subtree() {
    let mut proj = Project {
        transformers: vec![make_transformer("T1")],
        panels: vec![make_panel("P1"), make_panel("P2")],
        fixtures: vec![make_fixture("F1"), make_fixture("F2")],
        circuits: vec![
            make_circuit("c1", "T1", &["P1"], CircuitDestinationType::Pdb),
            make_circuit("c2", "T1", &["P2"], CircuitDestinationType::Pdb),
            make_circuit("c3", "P1", &["F1"], CircuitDestinationType::Fixture),
            make_circuit("c4", "P2", &["F2"], CircuitDestinationType::Fixture),
        ],
        ..empty_project()
    };
    // Delete P1 (cascade to F1) and F2.
    let count = batch_delete_nodes(&mut proj, &["P1".to_string(), "F2".to_string()]).expect("ok");
    // doomed = {P1, F1, F2} = 3.
    assert_eq!(count, 3);
    assert_eq!(proj.panels.len(), 1);
    assert!(proj.panels.iter().any(|p| p.id == "P2"));
    assert!(proj.fixtures.is_empty());
}

#[test]
fn batch_delete_nodes_skips_nonexistent() {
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
    // Mix valid + invalid ids.
    let count = batch_delete_nodes(&mut proj, &["F1".to_string(), "nope".to_string()]).expect("ok");
    assert_eq!(count, 1);
    assert!(proj.fixtures.is_empty());
}

#[test]
fn batch_delete_nodes_empty_input_returns_zero() {
    let mut proj = Project {
        transformers: vec![make_transformer("T1")],
        ..empty_project()
    };
    let count = batch_delete_nodes(&mut proj, &[]).expect("ok");
    assert_eq!(count, 0);
    assert_eq!(proj.transformers.len(), 1);
}
