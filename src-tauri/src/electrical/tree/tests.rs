use super::*;
use super::ops::*;
use crate::electrical::entities::{Circuit, ElectricalFixture, Panel, Transformer};
use crate::electrical::enums::{
    CableConnectionType, CircuitDestinationType, FixtureType,
    LoadCalculationType, PanelSupplyMode, PanelType, SldCircuitType,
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
