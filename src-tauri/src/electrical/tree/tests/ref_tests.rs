use super::*;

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
