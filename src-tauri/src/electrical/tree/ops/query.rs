//! Query and validation operations.

use std::collections::{HashSet, VecDeque};

use crate::electrical::enums::{CircuitDestinationType, LoadGrade};
use crate::electrical::project::Project;

use super::helpers::node_exists;
use crate::electrical::tree::model::{
    NodeData, NodeType, PanelDirectChildren, ProjectSummary, RefListItem, RefType, TreeNode,
    ValidationError,
};
use crate::electrical::tree::error::TreeError;

/// Populate derived fields on all nodes:
/// - Fixture: `calculation_classification_id = load_classification_id`
/// - Panel: `load_classification_ids` aggregated from downstream fixtures;
///   `calculation_classification_id` derived (fire-grade takes priority)
/// - Transformer: same as Panel
///
/// This must be called before `calc_load_classification` and similar
/// calculation commands.
pub fn enrich_derived_fields(project: &mut Project) -> Result<(), TreeError> {
    // 1. Fill all fixture derived fields.
    for f in &mut project.fixtures {
        f.calculation_classification_id = f.load_classification_id.clone();
    }

    // 2. Build panel ID → index map for in-place updates.
    let panel_ids: Vec<String> = project.panels.iter().map(|p| p.id.clone()).collect();

    // 3. For each panel, collect downstream fixture classification IDs.
    for panel_id in &panel_ids {
        let downstream_fixtures = collect_downstream_fixtures(project, panel_id);
        let mut ids: Vec<String> = Vec::new();
        for fixture_id in &downstream_fixtures {
            if let Some(fixture) = project.fixtures.iter().find(|f| &f.id == fixture_id) {
                for lc_id in &fixture.load_classification_ids {
                    if !lc_id.is_empty() && !ids.contains(lc_id) {
                        ids.push(lc_id.clone());
                    }
                }
                if !fixture.load_classification_id.is_empty()
                    && !ids.contains(&fixture.load_classification_id)
                {
                    ids.push(fixture.load_classification_id.clone());
                }
            }
        }

        let calc_id = derive_calc_classification(project, &ids);

        if let Some(panel) = project.panels.iter_mut().find(|p| &p.id == panel_id) {
            panel.load_classification_ids = ids;
            panel.calculation_classification_id = calc_id;
        }
    }

    // 4. For each transformer, aggregate from direct child panels.
    let transformer_data: Vec<(String, Vec<String>, String)> = project
        .transformers
        .iter()
        .map(|transformer| {
            let mut ids: Vec<String> = Vec::new();
            for circuit in &project.circuits {
                if circuit.source_panel_id != transformer.id {
                    continue;
                }
                for dest_id in &circuit.destination_ids {
                    if let Some(panel) = project.panels.iter().find(|p| &p.id == dest_id) {
                        for lc_id in &panel.load_classification_ids {
                            if !ids.contains(lc_id) {
                                ids.push(lc_id.clone());
                            }
                        }
                    }
                }
            }
            let calc_id = derive_calc_classification(project, &ids);
            (transformer.id.clone(), ids, calc_id)
        })
        .collect();

    for (tid, ids, calc_id) in transformer_data {
        if let Some(transformer) = project.transformers.iter_mut().find(|t| t.id == tid) {
            transformer.load_classification_ids = ids;
            transformer.calculation_classification_id = calc_id;
        }
    }

    Ok(())
}

/// Collect all downstream fixture IDs from a panel (BFS through the subgraph).
fn collect_downstream_fixtures(project: &Project, panel_id: &str) -> Vec<String> {
    let mut result = Vec::new();
    let mut visited = HashSet::new();
    let mut queue = VecDeque::new();
    queue.push_back(panel_id.to_string());
    while let Some(current) = queue.pop_front() {
        if !visited.insert(current.clone()) {
            continue;
        }
        for circuit in &project.circuits {
            if circuit.source_panel_id != current {
                continue;
            }
            match circuit.destination_type {
                CircuitDestinationType::Fixture => {
                    for dest_id in &circuit.destination_ids {
                        if !result.contains(dest_id) {
                            result.push(dest_id.clone());
                        }
                    }
                }
                CircuitDestinationType::Pdb => {
                    for dest_id in &circuit.destination_ids {
                        if !visited.contains(dest_id) {
                            queue.push_back(dest_id.clone());
                        }
                    }
                }
            }
        }
    }
    result
}

/// Derive the calculation classification ID from a list of classification IDs.
/// Fire-grade takes priority; otherwise the first ID is used.
fn derive_calc_classification(project: &Project, ids: &[String]) -> String {
    for id in ids {
        let is_fire = project
            .load_classifications
            .iter()
            .find(|lc| &lc.id == id)
            .map(|lc| lc.load_grade == LoadGrade::Fire)
            .unwrap_or(false);
        if is_fire {
            return id.clone();
        }
    }
    ids.first().cloned().unwrap_or_default()
}

/// Validate the entire project: DAG integrity, PhaseInfo consistency,
/// and reference integrity.
///
/// Returns `Ok(())` if no issues are found, or `Err(Vec<ValidationError>)`
/// with all issues collected.
pub fn validate_project(project: &Project) -> Result<(), Vec<ValidationError>> {
    let mut errors = Vec::new();

    if let Err(e) = crate::electrical::project::validate_dag(project) {
        errors.push(ValidationError {
            code: "CYCLE_DETECTED".to_string(),
            message: e.to_string(),
            node_id: None,
        });
    }

    for panel in &project.panels {
        if let Err(phase_errors) = panel.phase_info.validate() {
            for ve in phase_errors {
                errors.push(ValidationError {
                    code: "PHASE_MISMATCH".to_string(),
                    message: format!("{}: {}", ve.field, ve.message),
                    node_id: Some(panel.id.clone()),
                });
            }
        }
    }
    for transformer in &project.transformers {
        if let Err(phase_errors) = transformer.phase_info.validate() {
            for ve in phase_errors {
                errors.push(ValidationError {
                    code: "PHASE_MISMATCH".to_string(),
                    message: format!("{}: {}", ve.field, ve.message),
                    node_id: Some(transformer.id.clone()),
                });
            }
        }
    }

    let panel_ids: HashSet<&str> = project.panels.iter().map(|p| p.id.as_str()).collect();
    let transformer_ids: HashSet<&str> = project.transformers.iter().map(|t| t.id.as_str()).collect();
    let fixture_ids: HashSet<&str> = project.fixtures.iter().map(|f| f.id.as_str()).collect();

    for circuit in &project.circuits {
        if !panel_ids.contains(circuit.source_panel_id.as_str())
            && !transformer_ids.contains(circuit.source_panel_id.as_str())
        {
            errors.push(ValidationError {
                code: "DANGLING_SOURCE_REF".to_string(),
                message: format!("circuit {} references unknown source {}", circuit.id, circuit.source_panel_id),
                node_id: Some(circuit.id.clone()),
            });
        }
        for dest_id in &circuit.destination_ids {
            let exists = match circuit.destination_type {
                CircuitDestinationType::Pdb => panel_ids.contains(dest_id.as_str()),
                CircuitDestinationType::Fixture => fixture_ids.contains(dest_id.as_str()),
            };
            if !exists {
                errors.push(ValidationError {
                    code: "DANGLING_DEST_REF".to_string(),
                    message: format!("circuit {} references unknown destination {}", circuit.id, dest_id),
                    node_id: Some(circuit.id.clone()),
                });
            }
        }
    }

    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

/// Get all downstream fixture IDs from a panel (public API).
pub fn get_downstream_fixtures(project: &Project, panel_id: &str) -> Vec<String> {
    collect_downstream_fixtures(project, panel_id)
}

/// Return all reference data entries of the given type, sorted by:
/// 1. `is_system_defined = true` first (common defaults)
/// 2. `name` ascending (lexicographic)
pub fn get_refs_by_type(project: &Project, ref_type: RefType) -> Vec<RefListItem> {
    let mut items: Vec<RefListItem> = match ref_type {
        RefType::LoadClassification => project
            .load_classifications
            .iter()
            .map(|lc| RefListItem {
                id: lc.id.clone(),
                name: lc.name.clone(),
                ref_type: RefType::LoadClassification,
                load_grade: Some(lc.load_grade),
                insulation: None,
                wire_size_calculation: None,
                is_system_defined: lc.is_system_defined,
                user_assignable: Some(lc.user_assignable),
            })
            .collect(),
        RefType::WireType => project
            .wire_types
            .iter()
            .map(|wt| RefListItem {
                id: wt.id.clone(),
                name: wt.name.clone(),
                ref_type: RefType::WireType,
                load_grade: None,
                insulation: Some(wt.insulation.clone()),
                wire_size_calculation: Some(wt.wire_size_calculation),
                is_system_defined: wt.is_system_defined,
                user_assignable: None,
            })
            .collect(),
        RefType::ConduitType => project
            .conduit_types
            .iter()
            .map(|ct| RefListItem {
                id: ct.id.clone(),
                name: ct.name.clone(),
                ref_type: RefType::ConduitType,
                load_grade: None,
                insulation: None,
                wire_size_calculation: None,
                is_system_defined: ct.is_system_defined,
                user_assignable: None,
            })
            .collect(),
        RefType::CableTrayType => project
            .cable_tray_types
            .iter()
            .map(|ct| RefListItem {
                id: ct.id.clone(),
                name: ct.name.clone(),
                ref_type: RefType::CableTrayType,
                load_grade: None,
                insulation: None,
                wire_size_calculation: None,
                is_system_defined: ct.is_system_defined,
                user_assignable: None,
            })
            .collect(),
    };
    items.sort_by(|a, b| {
        b.is_system_defined
            .cmp(&a.is_system_defined)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    items
}

/// Compute a project-level summary: node counts and total device power.
pub fn get_project_summary(project: &Project) -> ProjectSummary {
    let total_pe: f64 = project.fixtures.iter().map(|f| f.load_calc.pe).sum();
    ProjectSummary {
        schema_version: project.schema_version.clone(),
        transformer_count: project.transformers.len(),
        panel_count: project.panels.len(),
        fixture_count: project.fixtures.len(),
        circuit_count: project.circuits.len(),
        load_classification_count: project.load_classifications.len(),
        wire_type_count: project.wire_types.len(),
        conduit_type_count: project.conduit_types.len(),
        cable_tray_type_count: project.cable_tray_types.len(),
        total_pe,
    }
}

/// Build a `TreeNode` snapshot for a single node by id (lightweight,
/// matches the `build_tree` output shape).
fn build_tree_node_for(project: &Project, node_id: &str, node_type: NodeType) -> Option<TreeNode> {
    match node_type {
        NodeType::Transformer => project.transformers.iter().find(|t| t.id == node_id).map(|t| TreeNode {
            node_type: NodeType::Transformer,
            id: t.id.clone(),
            name: t.name.clone(),
            mark: Some(t.mark.clone()),
            children: Vec::new(),
        }),
        NodeType::Panel => project.panels.iter().find(|p| p.id == node_id).map(|p| TreeNode {
            node_type: NodeType::Panel,
            id: p.id.clone(),
            name: p.name.clone(),
            mark: Some(p.mark.clone()),
            children: Vec::new(),
        }),
        NodeType::Fixture => project.fixtures.iter().find(|f| f.id == node_id).map(|f| TreeNode {
            node_type: NodeType::Fixture,
            id: f.id.clone(),
            name: f.name.clone(),
            mark: None,
            children: Vec::new(),
        }),
    }
}

/// Find the parent id of `node_id` by scanning circuits for one whose
/// `destination_ids` contains `node_id`. Returns `None` if the node is
/// a root (transformer) or has no incoming edge.
fn find_parent_id(project: &Project, node_id: &str) -> Option<String> {
    for circuit in &project.circuits {
        if circuit.destination_ids.iter().any(|d| d == node_id) {
            return Some(circuit.source_panel_id.clone());
        }
    }
    None
}

/// Return the path from the root (transformer) down to `node_id`, inclusive.
///
/// The path is ordered root → ... → node. Returns an error if `node_id`
/// does not exist or cannot be reached from any root.
pub fn get_node_path(project: &Project, node_id: &str) -> Result<Vec<TreeNode>, TreeError> {
    let node_type = node_exists(project, node_id)
        .ok_or_else(|| TreeError::NodeNotFound(node_id.to_string()))?;

    let mut path_ids: Vec<(String, NodeType)> = vec![(node_id.to_string(), node_type)];
    let mut current = node_id.to_string();
    while let Some(parent_id) = find_parent_id(project, &current) {
        if parent_id == current {
            break;
        }
        let parent_type = node_exists(project, &parent_id)
            .ok_or_else(|| TreeError::ParentNotFound(parent_id.clone()))?;
        path_ids.push((parent_id.clone(), parent_type));
        current = parent_id;
    }

    path_ids.reverse();

    let path: Vec<TreeNode> = path_ids
        .into_iter()
        .filter_map(|(id, nt)| build_tree_node_for(project, &id, nt))
        .collect();

    if path.is_empty() {
        return Err(TreeError::NodeNotFound(node_id.to_string()));
    }
    Ok(path)
}

/// Case-insensitive substring search over node `name` and `mark`.
///
/// Returns up to 100 matches across all three node collections.
pub fn search_nodes(project: &Project, query: &str) -> Vec<NodeData> {
    if query.is_empty() {
        return Vec::new();
    }
    let q = query.to_lowercase();
    let mut results: Vec<NodeData> = Vec::new();
    let mut count = 0;
    const LIMIT: usize = 100;

    for t in &project.transformers {
        if count >= LIMIT {
            break;
        }
        if t.name.to_lowercase().contains(&q) || t.mark.to_lowercase().contains(&q) {
            results.push(NodeData::Transformer { data: t.clone() });
            count += 1;
        }
    }
    for p in &project.panels {
        if count >= LIMIT {
            break;
        }
        if p.name.to_lowercase().contains(&q) || p.mark.to_lowercase().contains(&q) {
            results.push(NodeData::Panel { data: p.clone() });
            count += 1;
        }
    }
    for f in &project.fixtures {
        if count >= LIMIT {
            break;
        }
        if f.name.to_lowercase().contains(&q) {
            results.push(NodeData::Fixture { data: f.clone() });
            count += 1;
        }
    }
    results
}

/// Return the direct child panels and fixtures of `panel_id`.
///
/// Does not recurse — grandchildren are not included.
pub fn get_panel_direct_children(
    project: &Project,
    panel_id: &str,
) -> Result<PanelDirectChildren, TreeError> {
    match node_exists(project, panel_id) {
        Some(NodeType::Panel) => {}
        Some(other) => {
            return Err(TreeError::TypeMismatch {
                expected: "panel".into(),
                found: format!("{:?}", other).to_lowercase(),
            })
        }
        None => return Err(TreeError::NodeNotFound(panel_id.to_string())),
    }

    let mut panels = Vec::new();
    let mut fixtures = Vec::new();
    for circuit in &project.circuits {
        if circuit.source_panel_id != panel_id {
            continue;
        }
        match circuit.destination_type {
            CircuitDestinationType::Pdb => {
                for dest_id in &circuit.destination_ids {
                    if let Some(p) = project.panels.iter().find(|p| &p.id == dest_id) {
                        panels.push(p.clone());
                    }
                }
            }
            CircuitDestinationType::Fixture => {
                for dest_id in &circuit.destination_ids {
                    if let Some(f) = project.fixtures.iter().find(|f| &f.id == dest_id) {
                        fixtures.push(f.clone());
                    }
                }
            }
        }
    }
    Ok(PanelDirectChildren { panels, fixtures })
}
