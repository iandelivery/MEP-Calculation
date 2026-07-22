use super::*;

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
