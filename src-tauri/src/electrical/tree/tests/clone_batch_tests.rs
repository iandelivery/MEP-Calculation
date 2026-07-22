use super::*;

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
    assert_eq!(proj.panels.iter().filter(|p| p.id == "P1").count(), 1);
    assert_eq!(proj.panels.len(), 2);
    let cloned = proj.panels.iter().find(|p| p.id == new_id).unwrap();
    assert_eq!(cloned.name, "ClonedP1");
    assert_eq!(cloned.mark, "2AL");
    assert!(cloned.slots.is_empty());
    assert!(proj.circuits.iter().any(|c| c.source_panel_id == "T1" && c.destination_ids.contains(&new_id)));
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
    assert_eq!(proj.panels.len(), 4);
    assert_eq!(proj.fixtures.len(), 2);
    assert_eq!(proj.circuits.len(), 6);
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
    let count = batch_delete_nodes(&mut proj, &["P1".to_string(), "F2".to_string()]).expect("ok");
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
