use super::*;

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
