use std::collections::{HashSet, VecDeque};

use uuid::Uuid;

use crate::electrical::entities::{
    Circuit, ElectricalFixture, Panel, Transformer,
};
use crate::electrical::enums::{
    CableConnectionType, CircuitDestinationType, FixtureType,
    LoadCalculationType, PanelSupplyMode, PanelType, SldCircuitType,
};
use crate::electrical::project::{validate_dag, Project};
use crate::electrical::value_objects::{
    BreakerSpec, FixtureLoad, LoadCalculation, PhaseInfo, Rating, SurgeProtector,
    WiringSpec,
};

use super::error::TreeError;
use super::model::{CreateNodeRequest, NodeData, NodeType, PatchNode};

// ── Helpers ───────────────────────────────────────────────────────────

/// Generate a new UUID v4 string.
fn new_id() -> String {
    Uuid::new_v4().to_string()
}

/// Check whether `node_id` exists as a Transformer, Panel, or Fixture.
fn node_exists(project: &Project, node_id: &str) -> Option<NodeType> {
    if project.transformers.iter().any(|t| t.id == node_id) {
        return Some(NodeType::Transformer);
    }
    if project.panels.iter().any(|p| p.id == node_id) {
        return Some(NodeType::Panel);
    }
    if project.fixtures.iter().any(|f| f.id == node_id) {
        return Some(NodeType::Fixture);
    }
    None
}

/// Check whether `parent_id` is a Transformer or Panel (valid parent for a Panel).
fn is_valid_panel_parent(project: &Project, parent_id: &str) -> bool {
    project.transformers.iter().any(|t| t.id == parent_id)
        || project.panels.iter().any(|p| p.id == parent_id)
}

/// Check whether `parent_id` is a Panel (valid parent for a Fixture).
fn is_valid_fixture_parent(project: &Project, parent_id: &str) -> bool {
    project.panels.iter().any(|p| p.id == parent_id)
}

/// Create a default Circuit edge connecting `parent_id` to `child_id`.
fn default_circuit(parent_id: &str, child_id: &str, dest_type: CircuitDestinationType) -> Circuit {
    let sld_type = match dest_type {
        CircuitDestinationType::Pdb => SldCircuitType::Pdb,
        CircuitDestinationType::Fixture => SldCircuitType::Lighting,
    };
    Circuit {
        id: new_id(),
        name: String::new(),
        code: String::new(),
        source_panel_id: parent_id.to_string(),
        destination_ids: vec![child_id.to_string()],
        destination_type: dest_type,
        cable_connection_type: CableConnectionType::Radiation,
        sld_circuit_type: sld_type,
        load_calc_type: LoadCalculationType::Common,
        start_slot_index: None,
        wiring_spec: WiringSpec::default(),
        breaker_spec: BreakerSpec::default(),
    }
}

// ── Create ────────────────────────────────────────────────────────────

/// Create a new node and (for Panel/Fixture) a Circuit edge connecting it to
/// its parent. Returns the new node's ID.
pub fn create_node(project: &mut Project, req: CreateNodeRequest) -> Result<String, TreeError> {
    let id = new_id();
    match req.node_type {
        NodeType::Transformer => {
            if req.parent_id.is_some() {
                return Err(TreeError::TransformerCannotHaveParent);
            }
            project.transformers.push(Transformer {
                id: id.clone(),
                name: req.name,
                mark: req.mark.unwrap_or_default(),
                load_calc: LoadCalculation::default(),
                phase_info: PhaseInfo::default(),
                rating: Rating::default(),
            });
        }
        NodeType::Panel => {
            let parent_id = req.parent_id.ok_or(TreeError::ParentNotFound(String::new()))?;
            if !is_valid_panel_parent(project, &parent_id) {
                return Err(TreeError::ParentNotFound(parent_id));
            }
            project.panels.push(Panel {
                id: id.clone(),
                name: req.name,
                mark: req.mark.unwrap_or_default(),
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
            });
            let circuit = default_circuit(&parent_id, &id, CircuitDestinationType::Pdb);
            project.circuits.push(circuit);
        }
        NodeType::Fixture => {
            let parent_id = req.parent_id.ok_or(TreeError::ParentNotFound(String::new()))?;
            if !is_valid_fixture_parent(project, &parent_id) {
                return Err(TreeError::FixtureParentMustBePanel);
            }
            project.fixtures.push(ElectricalFixture {
                id: id.clone(),
                name: req.name,
                category: FixtureType::Lighting,
                load_classification_id: String::new(),
                load_calc: FixtureLoad::default(),
                load_classification_ids: Vec::new(),
                calculation_classification_id: String::new(),
            });
            let circuit = default_circuit(&parent_id, &id, CircuitDestinationType::Fixture);
            project.circuits.push(circuit);
        }
    }
    validate_dag(project).map_err(|e| TreeError::DagValidation(e.to_string()))?;
    Ok(id)
}

// ── Read ──────────────────────────────────────────────────────────────

/// Return the full entity data for `node_id`.
pub fn get_node(project: &Project, node_id: &str) -> Result<NodeData, TreeError> {
    if let Some(t) = project.transformers.iter().find(|t| t.id == node_id) {
        return Ok(NodeData::Transformer { data: t.clone() });
    }
    if let Some(p) = project.panels.iter().find(|p| p.id == node_id) {
        return Ok(NodeData::Panel { data: p.clone() });
    }
    if let Some(f) = project.fixtures.iter().find(|f| f.id == node_id) {
        return Ok(NodeData::Fixture { data: f.clone() });
    }
    Err(TreeError::NodeNotFound(node_id.to_string()))
}

// ── Update ────────────────────────────────────────────────────────────

/// Apply a [`PatchNode`] to the node identified by `node_id`.
///
/// The patch variant must match the entity type; otherwise a
/// [`TreeError::TypeMismatch`] is returned.
pub fn update_node(
    project: &mut Project,
    node_id: &str,
    patch: PatchNode,
) -> Result<(), TreeError> {
    match patch {
        PatchNode::Transformer { name, mark, load_calc, phase_info, rating } => {
            let t = project.transformers
                .iter_mut()
                .find(|t| t.id == node_id)
                .ok_or_else(|| TreeError::NodeNotFound(node_id.to_string()))?;
            if let Some(v) = name { t.name = v; }
            if let Some(v) = mark { t.mark = v; }
            if let Some(v) = load_calc { t.load_calc = v; }
            if let Some(v) = phase_info { t.phase_info = v; }
            if let Some(v) = rating { t.rating = v; }
        }
        PatchNode::Panel {
            name, mark, panel_type, supply_mode, is_manual_override,
            load_calc, phase_info, rating, surge_protector, slots,
            max_slot_count, repeat_count,
        } => {
            // Check existence & type mismatch before mutable borrow.
            match node_exists(project, node_id) {
                Some(NodeType::Panel) => {}
                Some(other) => return Err(TreeError::TypeMismatch {
                    expected: "panel".into(),
                    found: format!("{:?}", other).to_lowercase(),
                }),
                None => return Err(TreeError::NodeNotFound(node_id.to_string())),
            }
            let p = project.panels
                .iter_mut()
                .find(|p| p.id == node_id)
                .ok_or_else(|| TreeError::NodeNotFound(node_id.to_string()))?;
            if let Some(v) = name { p.name = v; }
            if let Some(v) = mark { p.mark = v; }
            if let Some(v) = panel_type { p.panel_type = v; }
            if let Some(v) = supply_mode { p.supply_mode = v; }
            if let Some(v) = is_manual_override { p.is_manual_override = v; }
            if let Some(v) = load_calc { p.load_calc = v; }
            if let Some(v) = phase_info { p.phase_info = v; }
            if let Some(v) = rating { p.rating = v; }
            if let Some(v) = surge_protector { p.surge_protector = v; }
            if let Some(v) = slots { p.slots = v; }
            if let Some(v) = max_slot_count { p.max_slot_count = v; }
            if let Some(v) = repeat_count { p.repeat_count = v; }
        }
        PatchNode::Fixture { name, category, load_classification_id, load_calc, load_classification_ids } => {
            // Check existence & type mismatch before mutable borrow.
            match node_exists(project, node_id) {
                Some(NodeType::Fixture) => {}
                Some(other) => return Err(TreeError::TypeMismatch {
                    expected: "fixture".into(),
                    found: format!("{:?}", other).to_lowercase(),
                }),
                None => return Err(TreeError::NodeNotFound(node_id.to_string())),
            }
            let f = project.fixtures
                .iter_mut()
                .find(|f| f.id == node_id)
                .ok_or_else(|| TreeError::NodeNotFound(node_id.to_string()))?;
            if let Some(v) = name { f.name = v; }
            if let Some(v) = category { f.category = v; }
            if let Some(v) = load_classification_id { f.load_classification_id = v; }
            if let Some(v) = load_calc { f.load_calc = v; }
            if let Some(v) = load_classification_ids { f.load_classification_ids = v; }
        }
    }
    Ok(())
}

// ── Delete ────────────────────────────────────────────────────────────

/// Collect `node_id` and all its descendants (transitive closure via BFS).
fn collect_descendants(project: &Project, node_id: &str) -> HashSet<String> {
    let mut visited = HashSet::new();
    let mut queue = VecDeque::new();
    queue.push_back(node_id.to_string());
    while let Some(current) = queue.pop_front() {
        if !visited.insert(current.clone()) {
            continue;
        }
        for circuit in &project.circuits {
            if circuit.source_panel_id == current {
                for dest_id in &circuit.destination_ids {
                    if !visited.contains(dest_id) {
                        queue.push_back(dest_id.clone());
                    }
                }
            }
        }
    }
    visited
}

/// Cascade-delete `node_id` and all its descendants, including associated Circuits.
pub fn delete_node(project: &mut Project, node_id: &str) -> Result<(), TreeError> {
    if node_exists(project, node_id).is_none() {
        return Err(TreeError::NodeNotFound(node_id.to_string()));
    }
    let doomed = collect_descendants(project, node_id);
    // Remove circuits referencing any doomed node (as source or destination).
    project.circuits.retain(|c| {
        !doomed.contains(&c.source_panel_id)
            && !c.destination_ids.iter().any(|d| doomed.contains(d))
    });
    // Remove entities.
    project.transformers.retain(|t| !doomed.contains(&t.id));
    project.panels.retain(|p| !doomed.contains(&p.id));
    project.fixtures.retain(|f| !doomed.contains(&f.id));
    validate_dag(project).map_err(|e| TreeError::DagValidation(e.to_string()))?;
    Ok(())
}

// ── Move ──────────────────────────────────────────────────────────────

/// Move `node_id` to a new parent `new_parent_id` by updating its Circuit edge.
pub fn move_node(
    project: &mut Project,
    node_id: &str,
    new_parent_id: &str,
) -> Result<(), TreeError> {
    let node_type = node_exists(project, node_id)
        .ok_or_else(|| TreeError::NodeNotFound(node_id.to_string()))?;

    // Transformer cannot be moved (it is always a root).
    if node_type == NodeType::Transformer {
        return Err(TreeError::TransformerCannotHaveParent);
    }

    // Validate new parent type.
    match node_type {
        NodeType::Panel => {
            if !is_valid_panel_parent(project, new_parent_id) {
                return Err(TreeError::ParentNotFound(new_parent_id.to_string()));
            }
        }
        NodeType::Fixture => {
            if !is_valid_fixture_parent(project, new_parent_id) {
                return Err(TreeError::FixtureParentMustBePanel);
            }
        }
        _ => unreachable!(),
    }

    // Cycle detection: new_parent must not be a descendant of node_id.
    let descendants = collect_descendants(project, node_id);
    if descendants.contains(new_parent_id) {
        return Err(TreeError::CycleDetected(node_id.to_string()));
    }

    // Update the Circuit edge's source_panel_id.
    let circuit = project
        .circuits
        .iter_mut()
        .find(|c| c.destination_ids.contains(&node_id.to_string()))
        .ok_or_else(|| TreeError::NodeNotFound(node_id.to_string()))?;
    circuit.source_panel_id = new_parent_id.to_string();

    validate_dag(project).map_err(|e| TreeError::DagValidation(e.to_string()))?;
    Ok(())
}

// ── Reorder ───────────────────────────────────────────────────────────

/// Reorder the children of `parent_id` to match `ordered_ids`.
///
/// This reorders the `project.circuits` array so that `build_tree` produces
/// children in the specified order.
pub fn reorder_children(
    project: &mut Project,
    parent_id: &str,
    ordered_ids: Vec<String>,
) -> Result<(), TreeError> {
    // Collect current child IDs (in current order).
    let current_ids: Vec<String> = project
        .circuits
        .iter()
        .filter(|c| c.source_panel_id == parent_id)
        .flat_map(|c| c.destination_ids.clone())
        .collect();

    // Validate the ordered list matches existing children (same set, same count).
    let current_set: HashSet<&str> = current_ids.iter().map(|s| s.as_str()).collect();
    let ordered_set: HashSet<&str> = ordered_ids.iter().map(|s| s.as_str()).collect();
    if current_set != ordered_set || current_ids.len() != ordered_ids.len() {
        return Err(TreeError::ReorderMismatch);
    }

    // Build a lookup: child_id → desired position.
    let order_map: std::collections::HashMap<&str, usize> = ordered_ids
        .iter()
        .enumerate()
        .map(|(i, id)| (id.as_str(), i))
        .collect();

    // Sort circuits for this parent by the desired order of their first destination.
    // Circuits not belonging to this parent stay in place.
    let mut parent_circuits: Vec<(usize, Circuit)> = project
        .circuits
        .iter()
        .enumerate()
        .filter(|(_, c)| c.source_panel_id == parent_id)
        .map(|(i, c)| (i, c.clone()))
        .collect();

    parent_circuits.sort_by_key(|(_, c)| {
        c.destination_ids
            .first()
            .and_then(|id| order_map.get(id.as_str()))
            .copied()
            .unwrap_or(usize::MAX)
    });

    // Also sort destination_ids within each circuit.
    for (_, circuit) in &mut parent_circuits {
        circuit.destination_ids.sort_by_key(|id| {
            order_map.get(id.as_str()).copied().unwrap_or(usize::MAX)
        });
    }

    // Rebuild the circuits array: replace parent circuits in-place at their
    // original positions (preserving relative order among non-parent circuits).
    let mut new_circuits = Vec::with_capacity(project.circuits.len());
    let mut parent_idx = 0;
    for circuit in project.circuits.iter() {
        if circuit.source_panel_id == parent_id {
            if parent_idx < parent_circuits.len() {
                new_circuits.push(parent_circuits[parent_idx].1.clone());
                parent_idx += 1;
            }
        } else {
            new_circuits.push(circuit.clone());
        }
    }
    project.circuits = new_circuits;

    Ok(())
}
