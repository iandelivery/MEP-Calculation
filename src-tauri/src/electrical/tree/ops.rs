use std::collections::{HashSet, VecDeque};

use uuid::Uuid;

use crate::electrical::entities::{
    CableTrayType, Circuit, ConduitType, ElectricalFixture, LoadClassification, Panel,
    Transformer, WireType,
};
use crate::electrical::enums::{
    CableConnectionType, CircuitDestinationType, FixtureType, LoadCalculationType,
    LoadGrade, PanelSupplyMode, PanelType, Phase, SldCircuitType,
};
use crate::electrical::project::{validate_dag, Project};
use crate::electrical::value_objects::{
    BreakerSpec, FixtureLoad, LoadCalculation, PanelSlot, PhaseInfo, Rating, SurgeProtector,
    WiringSpec,
};

use super::error::TreeError;
use super::model::{
    CloneSubtreeRequest, CreateNodeRequest, CreateRefRequest, NodeData, NodeType,
    PanelDirectChildren, PanelSlotOverview, PatchCircuit, PatchNode, PatchRef, PhaseBalance,
    ProjectSummary, RefListItem, RefType, SlotInfo, TreeNode, ValidationError,
};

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
                load_classification_ids: Vec::new(),
                calculation_classification_id: String::new(),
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

// ── Reference Data CRUD ───────────────────────────────────────────────

/// Determine which reference data collection contains `ref_id`.
pub fn get_ref_type(project: &Project, ref_id: &str) -> Option<RefType> {
    if project.load_classifications.iter().any(|r| r.id == ref_id) {
        Some(RefType::LoadClassification)
    } else if project.wire_types.iter().any(|r| r.id == ref_id) {
        Some(RefType::WireType)
    } else if project.conduit_types.iter().any(|r| r.id == ref_id) {
        Some(RefType::ConduitType)
    } else if project.cable_tray_types.iter().any(|r| r.id == ref_id) {
        Some(RefType::CableTrayType)
    } else {
        None
    }
}

/// Create a new reference data entry. Returns the new ID.
pub fn create_ref(project: &mut Project, req: CreateRefRequest) -> Result<String, TreeError> {
    let id = new_id();
    match req.ref_type {
        RefType::LoadClassification => {
            project.load_classifications.push(LoadClassification {
                id: id.clone(),
                name: req.name,
                load_grade: req.load_grade.unwrap_or(LoadGrade::Common),
                is_system_defined: false,
                user_assignable: true,
            });
        }
        RefType::WireType => {
            project.wire_types.push(WireType {
                id: id.clone(),
                name: req.name,
                insulation: req.insulation.unwrap_or_default(),
                is_system_defined: false,
                wire_size_calculation: req.wire_size_calculation.unwrap_or_default(),
            });
        }
        RefType::ConduitType => {
            project.conduit_types.push(ConduitType {
                id: id.clone(),
                name: req.name,
                is_system_defined: false,
            });
        }
        RefType::CableTrayType => {
            project.cable_tray_types.push(CableTrayType {
                id: id.clone(),
                name: req.name,
                is_system_defined: false,
            });
        }
    }
    Ok(id)
}

/// Update a reference data entry. System-defined entries' core fields
/// cannot be modified.
pub fn update_ref(
    project: &mut Project,
    ref_id: &str,
    patch: PatchRef,
) -> Result<(), TreeError> {
    match patch {
        PatchRef::LoadClassification { name, load_grade, user_assignable } => {
            let lc = project.load_classifications
                .iter_mut()
                .find(|r| r.id == ref_id)
                .ok_or_else(|| TreeError::RefNotFound(ref_id.to_string()))?;
            if lc.is_system_defined {
                if name.is_some() || load_grade.is_some() {
                    return Err(TreeError::SystemDefinedProtected(ref_id.to_string()));
                }
            }
            if let Some(v) = name { lc.name = v; }
            if let Some(v) = load_grade { lc.load_grade = v; }
            if let Some(v) = user_assignable { lc.user_assignable = v; }
        }
        PatchRef::WireType { name, insulation, wire_size_calculation } => {
            let wt = project.wire_types
                .iter_mut()
                .find(|r| r.id == ref_id)
                .ok_or_else(|| TreeError::RefNotFound(ref_id.to_string()))?;
            if wt.is_system_defined {
                if name.is_some() || insulation.is_some() || wire_size_calculation.is_some() {
                    return Err(TreeError::SystemDefinedProtected(ref_id.to_string()));
                }
            }
            if let Some(v) = name { wt.name = v; }
            if let Some(v) = insulation { wt.insulation = v; }
            if let Some(v) = wire_size_calculation { wt.wire_size_calculation = v; }
        }
        PatchRef::ConduitType { name } => {
            let ct = project.conduit_types
                .iter_mut()
                .find(|r| r.id == ref_id)
                .ok_or_else(|| TreeError::RefNotFound(ref_id.to_string()))?;
            if ct.is_system_defined && name.is_some() {
                return Err(TreeError::SystemDefinedProtected(ref_id.to_string()));
            }
            if let Some(v) = name { ct.name = v; }
        }
        PatchRef::CableTrayType { name } => {
            let ct = project.cable_tray_types
                .iter_mut()
                .find(|r| r.id == ref_id)
                .ok_or_else(|| TreeError::RefNotFound(ref_id.to_string()))?;
            if ct.is_system_defined && name.is_some() {
                return Err(TreeError::SystemDefinedProtected(ref_id.to_string()));
            }
            if let Some(v) = name { ct.name = v; }
        }
    }
    Ok(())
}

/// Delete a reference data entry. System-defined entries cannot be deleted.
/// Entries referenced by fixtures/circuits cannot be deleted.
pub fn delete_ref(project: &mut Project, ref_id: &str) -> Result<(), TreeError> {
    let ref_type = get_ref_type(project, ref_id)
        .ok_or_else(|| TreeError::RefNotFound(ref_id.to_string()))?;

    // Check system-defined protection.
    let is_system = match ref_type {
        RefType::LoadClassification => {
            project.load_classifications.iter().find(|r| r.id == ref_id).map(|r| r.is_system_defined).unwrap_or(false)
        }
        RefType::WireType => {
            project.wire_types.iter().find(|r| r.id == ref_id).map(|r| r.is_system_defined).unwrap_or(false)
        }
        RefType::ConduitType => {
            project.conduit_types.iter().find(|r| r.id == ref_id).map(|r| r.is_system_defined).unwrap_or(false)
        }
        RefType::CableTrayType => {
            project.cable_tray_types.iter().find(|r| r.id == ref_id).map(|r| r.is_system_defined).unwrap_or(false)
        }
    };
    if is_system {
        return Err(TreeError::SystemDefinedProtected(ref_id.to_string()));
    }

    // Check references.
    let ref_count = count_ref_usage(project, ref_id, ref_type);
    if ref_count > 0 {
        return Err(TreeError::RefInUse { ref_count });
    }

    // Remove.
    match ref_type {
        RefType::LoadClassification => {
            project.load_classifications.retain(|r| r.id != ref_id);
        }
        RefType::WireType => {
            project.wire_types.retain(|r| r.id != ref_id);
        }
        RefType::ConduitType => {
            project.conduit_types.retain(|r| r.id != ref_id);
        }
        RefType::CableTrayType => {
            project.cable_tray_types.retain(|r| r.id != ref_id);
        }
    }
    Ok(())
}

/// Count how many entities reference `ref_id`.
fn count_ref_usage(project: &Project, ref_id: &str, ref_type: RefType) -> usize {
    match ref_type {
        RefType::LoadClassification => {
            project.fixtures.iter()
                .filter(|f| f.load_classification_id == ref_id || f.load_classification_ids.contains(&ref_id.to_string()))
                .count()
        }
        RefType::WireType => {
            project.circuits.iter()
                .filter(|c| c.wiring_spec.wire_type_id == ref_id)
                .count()
        }
        RefType::ConduitType => {
            project.circuits.iter()
                .filter(|c| c.wiring_spec.conduit_type_id.as_deref() == Some(ref_id))
                .count()
        }
        RefType::CableTrayType => {
            project.circuits.iter()
                .filter(|c| c.wiring_spec.cable_tray_type_id.as_deref() == Some(ref_id))
                .count()
        }
    }
}

// ── Circuit Edit ─────────────────────────────────────────────────────

/// Return a clone of the Circuit identified by `circuit_id`.
pub fn get_circuit(project: &Project, circuit_id: &str) -> Result<Circuit, TreeError> {
    project.circuits
        .iter()
        .find(|c| c.id == circuit_id)
        .cloned()
        .ok_or_else(|| TreeError::CircuitNotFound(circuit_id.to_string()))
}

/// Return all Circuits whose `source_panel_id` matches `panel_id`.
pub fn get_circuits_by_panel(project: &Project, panel_id: &str) -> Vec<Circuit> {
    project.circuits
        .iter()
        .filter(|c| c.source_panel_id == panel_id)
        .cloned()
        .collect()
}

/// Apply a [`PatchCircuit`] to the Circuit identified by `circuit_id`.
pub fn update_circuit(
    project: &mut Project,
    circuit_id: &str,
    patch: PatchCircuit,
) -> Result<(), TreeError> {
    let circuit = project.circuits
        .iter_mut()
        .find(|c| c.id == circuit_id)
        .ok_or_else(|| TreeError::CircuitNotFound(circuit_id.to_string()))?;
    if let Some(v) = patch.name { circuit.name = v; }
    if let Some(v) = patch.code { circuit.code = v; }
    if let Some(v) = patch.cable_connection_type { circuit.cable_connection_type = v; }
    if let Some(v) = patch.sld_circuit_type { circuit.sld_circuit_type = v; }
    if let Some(v) = patch.load_calc_type { circuit.load_calc_type = v; }
    if let Some(v) = patch.start_slot_index { circuit.start_slot_index = v; }
    if let Some(v) = patch.wiring_spec { circuit.wiring_spec = v; }
    if let Some(v) = patch.breaker_spec { circuit.breaker_spec = v; }
    Ok(())
}

// ── Enrich Derived Fields ─────────────────────────────────────────────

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
                // Also include load_classification_id if not already in list.
                if !fixture.load_classification_id.is_empty()
                    && !ids.contains(&fixture.load_classification_id)
                {
                    ids.push(fixture.load_classification_id.clone());
                }
            }
        }

        // Derive calculation_classification_id: fire-grade takes priority.
        let calc_id = derive_calc_classification(project, &ids);

        if let Some(panel) = project.panels.iter_mut().find(|p| &p.id == panel_id) {
            panel.load_classification_ids = ids;
            panel.calculation_classification_id = calc_id;
        }
    }

    // 4. For each transformer, aggregate from direct child panels.
    // Collect (transformer_id, ids) pairs first to avoid borrow conflict.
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

    // Apply collected data.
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

// ── Validation & Query ────────────────────────────────────────────────

/// Validate the entire project: DAG integrity, PhaseInfo consistency,
/// and reference integrity.
///
/// Returns `Ok(())` if no issues are found, or `Err(Vec<ValidationError>)`
/// with all issues collected.
pub fn validate_project(project: &Project) -> Result<(), Vec<ValidationError>> {
    let mut errors = Vec::new();

    // 1. DAG validation.
    if let Err(e) = validate_dag(project) {
        errors.push(ValidationError {
            code: "CYCLE_DETECTED".to_string(),
            message: e.to_string(),
            node_id: None,
        });
    }

    // 2. PhaseInfo validation for panels and transformers.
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

    // 3. Reference integrity: circuits reference valid source/destination IDs.
    let panel_ids: HashSet<&str> = project.panels.iter().map(|p| p.id.as_str()).collect();
    let transformer_ids: HashSet<&str> = project.transformers.iter().map(|t| t.id.as_str()).collect();
    let fixture_ids: HashSet<&str> = project.fixtures.iter().map(|f| f.id.as_str()).collect();

    for circuit in &project.circuits {
        // Source must be a panel or transformer.
        if !panel_ids.contains(circuit.source_panel_id.as_str())
            && !transformer_ids.contains(circuit.source_panel_id.as_str())
        {
            errors.push(ValidationError {
                code: "DANGLING_SOURCE_REF".to_string(),
                message: format!("circuit {} references unknown source {}", circuit.id, circuit.source_panel_id),
                node_id: Some(circuit.id.clone()),
            });
        }
        // Destinations must exist.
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

// ── Query Operations ─────────────────────────────────────────────────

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
    // Sort: system-defined first, then by name ascending.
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

    // Walk upward from node_id to the root, collecting ids.
    let mut path_ids: Vec<(String, NodeType)> = vec![(node_id.to_string(), node_type)];
    let mut current = node_id.to_string();
    while let Some(parent_id) = find_parent_id(project, &current) {
        if parent_id == current {
            // Defensive: self-loop should not happen (DAG validated).
            break;
        }
        let parent_type = node_exists(project, &parent_id)
            .ok_or_else(|| TreeError::ParentNotFound(parent_id.clone()))?;
        path_ids.push((parent_id.clone(), parent_type));
        current = parent_id;
    }

    // Reverse so root is first.
    path_ids.reverse();

    // Build TreeNode for each path entry.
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

// ── Slot Operations ──────────────────────────────────────────────────

/// Assign `circuit` to slot `slot_index` of its source panel.
///
/// - `slot_index` must be in `[1, panel.max_slot_count]`.
/// - If the slot is already occupied by another circuit, returns
///   [`TreeError::SlotAlreadyAssigned`].
/// - If the same circuit already had a different slot, the old slot is
///   released first (implicit unassign).
/// - `panel.slots` is kept in sync: a `PanelSlot { index, is_spare: false }`
///   entry is inserted if missing.
pub fn assign_slot(
    project: &mut Project,
    circuit_id: &str,
    slot_index: u32,
) -> Result<(), TreeError> {
    // Locate the circuit's source panel.
    let panel_id = {
        let circuit = project
            .circuits
            .iter()
            .find(|c| c.id == circuit_id)
            .ok_or_else(|| TreeError::CircuitNotFound(circuit_id.to_string()))?;
        circuit.source_panel_id.clone()
    };

    let max_slot_count = {
        let panel = project
            .panels
            .iter()
            .find(|p| p.id == panel_id)
            .ok_or_else(|| TreeError::ParentNotFound(panel_id.clone()))?;
        panel.max_slot_count
    };

    if slot_index == 0 || slot_index > max_slot_count {
        return Err(TreeError::SlotIndexOutOfRange {
            index: slot_index,
            max: max_slot_count,
        });
    }

    // Check if slot is occupied by *another* circuit.
    for c in &project.circuits {
        if c.id == circuit_id {
            continue;
        }
        if c.source_panel_id == panel_id && c.start_slot_index == Some(slot_index) {
            return Err(TreeError::SlotAlreadyAssigned {
                slot_index,
                existing_circuit_id: c.id.clone(),
            });
        }
    }

    // Apply the new slot to the circuit.
    let circuit = project
        .circuits
        .iter_mut()
        .find(|c| c.id == circuit_id)
        .ok_or_else(|| TreeError::CircuitNotFound(circuit_id.to_string()))?;
    let old_slot = circuit.start_slot_index.replace(slot_index);

    // Sync panel.slots: remove the old slot entry belonging to this circuit
    // (if any) and ensure the new slot exists.
    let panel = project
        .panels
        .iter_mut()
        .find(|p| p.id == panel_id)
        .ok_or_else(|| TreeError::ParentNotFound(panel_id.clone()))?;

    // Remove any prior entry for the old slot (only if it belonged to this circuit).
    if let Some(old) = old_slot {
        if old != slot_index {
            panel.slots.retain(|s| s.index != old || s.index == slot_index);
        }
    }
    // Ensure the new slot exists.
    if !panel.slots.iter().any(|s| s.index == slot_index) {
        panel.slots.push(PanelSlot {
            index: slot_index,
            is_spare: false,
        });
    }
    // Sort slots by index for stable output.
    panel.slots.sort_by_key(|s| s.index);

    Ok(())
}

/// Clear the slot assignment of `circuit_id`. Idempotent — returns Ok if
/// the circuit had no slot.
pub fn unassign_slot(project: &mut Project, circuit_id: &str) -> Result<(), TreeError> {
    // First pass: read the current slot_index and panel_id immutably.
    let (old_slot, panel_id) = {
        let circuit = project
            .circuits
            .iter()
            .find(|c| c.id == circuit_id)
            .ok_or_else(|| TreeError::CircuitNotFound(circuit_id.to_string()))?;
        (circuit.start_slot_index, circuit.source_panel_id.clone())
    };

    // Second pass: clear the slot on the circuit (mutable).
    if old_slot.is_some() {
        let circuit = project
            .circuits
            .iter_mut()
            .find(|c| c.id == circuit_id)
            .ok_or_else(|| TreeError::CircuitNotFound(circuit_id.to_string()))?;
        circuit.start_slot_index = None;
    }

    // Third pass: sync panel.slots.
    if let Some(slot_index) = old_slot {
        if let Some(panel) = project.panels.iter_mut().find(|p| p.id == panel_id) {
            // Remove the slot entry that belonged to this circuit. We only
            // drop the entry if it is not marked as spare — spare slots are
            // user-declared and should be preserved.
            panel.slots.retain(|s| s.index != slot_index || s.is_spare);
        }
    }
    Ok(())
}

/// Build the full slot overview for a panel: 1..=max_slot_count,
/// each annotated with occupancy and derived phase.
pub fn get_panel_slot_overview(
    project: &Project,
    panel_id: &str,
) -> Result<PanelSlotOverview, TreeError> {
    let panel = project
        .panels
        .iter()
        .find(|p| p.id == panel_id)
        .ok_or_else(|| TreeError::NodeNotFound(panel_id.to_string()))?;

    let max_slot_count = panel.max_slot_count;
    let phase_info = panel.phase_info.clone();
    let panel_name = panel.name.clone();

    // Build a map: slot_index → (circuit_id, circuit_code)
    let mut occupancy: std::collections::HashMap<u32, (String, String)> = std::collections::HashMap::new();
    for c in &project.circuits {
        if c.source_panel_id != panel_id {
            continue;
        }
        if let Some(slot) = c.start_slot_index {
            occupancy.insert(slot, (c.id.clone(), c.code.clone()));
        }
    }

    // Build slots 1..=max.
    let mut slots = Vec::with_capacity(max_slot_count as usize);
    for index in 1..=max_slot_count {
        let is_spare = panel.slots.iter().any(|s| s.index == index && s.is_spare);
        let (assigned_circuit_id, assigned_circuit_code) = occupancy
            .get(&index)
            .map(|(id, code)| (Some(id.clone()), Some(code.clone())))
            .unwrap_or((None, None));
        let phase = PanelSlot {
            index,
            is_spare,
        }
        .phase(&phase_info);
        slots.push(SlotInfo {
            index,
            is_spare,
            assigned_circuit_id,
            assigned_circuit_code,
            phase,
        });
    }

    Ok(PanelSlotOverview {
        panel_id: panel_id.to_string(),
        panel_name,
        max_slot_count,
        slots,
    })
}

/// Compute the three-phase balance for a panel.
///
/// Sums `pj` of all fixtures reachable through direct fixture circuits,
/// grouped by the circuit's slot-derived phase. Only circuits with an
/// assigned slot contribute. Single-phase panels put everything into
/// `single_phase_pj`.
pub fn get_phase_balance(project: &Project, panel_id: &str) -> Result<PhaseBalance, TreeError> {
    let panel = project
        .panels
        .iter()
        .find(|p| p.id == panel_id)
        .ok_or_else(|| TreeError::NodeNotFound(panel_id.to_string()))?;
    let phase_info = panel.phase_info.clone();
    let is_single = phase_info.phase == Phase::Single;

    let mut phase_a_pj = 0.0_f64;
    let mut phase_b_pj = 0.0_f64;
    let mut phase_c_pj = 0.0_f64;
    let mut single_phase_pj = 0.0_f64;
    let mut circuit_count = 0_usize;

    for circuit in &project.circuits {
        if circuit.source_panel_id != panel_id {
            continue;
        }
        if circuit.destination_type != CircuitDestinationType::Fixture {
            continue;
        }
        let slot_index = match circuit.start_slot_index {
            Some(i) => i,
            None => continue,
        };
        // Sum pj of all fixtures in this circuit.
        let circuit_pj: f64 = project
            .fixtures
            .iter()
            .filter(|f| circuit.destination_ids.contains(&f.id))
            .map(|f| f.load_calc.pj())
            .sum();
        circuit_count += 1;
        if is_single {
            single_phase_pj += circuit_pj;
        } else {
            let phase = PanelSlot {
                index: slot_index,
                is_spare: false,
            }
            .phase(&phase_info);
            match phase {
                Phase::A => phase_a_pj += circuit_pj,
                Phase::B => phase_b_pj += circuit_pj,
                Phase::C => phase_c_pj += circuit_pj,
                _ => single_phase_pj += circuit_pj,
            }
        }
    }

    let imbalance = if is_single {
        0.0
    } else {
        let phases = [phase_a_pj, phase_b_pj, phase_c_pj];
        phases
            .iter()
            .cloned()
            .fold(None::<f64>, |acc, v| {
                acc.map_or(Some(v), |a| Some(a.max(v)))
            })
            .zip(
                phases.iter().cloned().fold(None::<f64>, |acc, v| {
                    acc.map_or(Some(v), |a| Some(a.min(v)))
                }),
            )
            .map(|(mx, mn)| mx - mn)
            .unwrap_or(0.0)
    };

    Ok(PhaseBalance {
        panel_id: panel_id.to_string(),
        phase_a_pj,
        phase_b_pj,
        phase_c_pj,
        single_phase_pj,
        imbalance,
        circuit_count,
    })
}

// ── Clone Subtree ────────────────────────────────────────────────────

/// Deep-clone a subtree rooted at `source_node_id`, attaching the copy
/// to `new_parent_id`. All nodes receive fresh UUIDs; the source subtree
/// is left unchanged.
///
/// Rules:
/// - `source_node_id` must be a Panel. Cloning a Transformer is rejected
///   with [`TreeError::CannotCloneTransformer`].
/// - `new_parent_id` must be a valid parent for a Panel (Transformer or
///   Panel).
/// - Foreign-key references to project-level reference data
///   (`load_classification_id`, `wire_type_id`, etc.) are preserved —
///   reference data is shared across the project.
/// - Panel `slots` configuration is NOT copied — physical slot assignments
///   are panel-instance-specific and must be re-assigned after cloning.
/// - Panel `load_classification_ids` and `calculation_classification_id`
///   are reset to empty (derived fields; call `enrich_derived_fields` later).
///
/// Returns the new root Panel ID.
pub fn clone_subtree(
    project: &mut Project,
    req: CloneSubtreeRequest,
) -> Result<String, TreeError> {
    // Validate source: must be a Panel.
    let source_type = node_exists(project, &req.source_node_id)
        .ok_or_else(|| TreeError::NodeNotFound(req.source_node_id.clone()))?;
    if source_type == NodeType::Transformer {
        return Err(TreeError::CannotCloneTransformer);
    }
    if source_type != NodeType::Panel {
        return Err(TreeError::TypeMismatch {
            expected: "panel".into(),
            found: format!("{:?}", source_type).to_lowercase(),
        });
    }

    // Validate new parent: must be a Transformer or Panel.
    if !is_valid_panel_parent(project, &req.new_parent_id) {
        return Err(TreeError::ParentNotFound(req.new_parent_id.clone()));
    }

    // Step 1: BFS to collect all node ids in the source subtree, grouped by type.
    let mut subtree_panel_ids: Vec<String> = Vec::new();
    let mut subtree_fixture_ids: Vec<String> = Vec::new();
    {
        let mut visited: HashSet<String> = HashSet::new();
        let mut queue: VecDeque<String> = VecDeque::new();
        queue.push_back(req.source_node_id.clone());
        while let Some(current) = queue.pop_front() {
            if !visited.insert(current.clone()) {
                continue;
            }
            // Classify current node.
            if project.panels.iter().any(|p| p.id == current) {
                subtree_panel_ids.push(current.clone());
            } else if project.fixtures.iter().any(|f| f.id == current) {
                subtree_fixture_ids.push(current.clone());
            }
            // Enqueue children via circuits.
            for circuit in &project.circuits {
                if circuit.source_panel_id != current {
                    continue;
                }
                for dest_id in &circuit.destination_ids {
                    if !visited.contains(dest_id) {
                        queue.push_back(dest_id.clone());
                    }
                }
            }
        }
    }

    // Step 2: Build old_id → new_id mapping for panels and fixtures.
    let mut id_map: std::collections::HashMap<String, String> = std::collections::HashMap::new();
    for old_id in &subtree_panel_ids {
        id_map.insert(old_id.clone(), new_id());
    }
    for old_id in &subtree_fixture_ids {
        id_map.insert(old_id.clone(), new_id());
    }

    // Step 3: Clone panels (with derived fields reset and slots dropped).
    let mut cloned_panels: Vec<Panel> = Vec::new();
    for old_id in &subtree_panel_ids {
        let src = project
            .panels
            .iter()
            .find(|p| &p.id == old_id)
            .ok_or_else(|| TreeError::NodeNotFound(old_id.clone()))?;
        let new_id = id_map.get(old_id).cloned().unwrap_or_default();
        let is_root = old_id == &req.source_node_id;
        let name = if is_root {
            req.new_name.clone().unwrap_or_else(|| src.name.clone())
        } else {
            src.name.clone()
        };
        let mark = if is_root {
            req.new_mark.clone().unwrap_or_else(|| src.mark.clone())
        } else {
            src.mark.clone()
        };
        cloned_panels.push(Panel {
            id: new_id,
            name,
            mark,
            panel_type: src.panel_type,
            supply_mode: src.supply_mode,
            is_manual_override: src.is_manual_override,
            load_calc: src.load_calc.clone(),
            phase_info: src.phase_info.clone(),
            rating: src.rating.clone(),
            surge_protector: src.surge_protector.clone(),
            slots: Vec::new(), // Slots NOT copied.
            max_slot_count: src.max_slot_count,
            repeat_count: src.repeat_count,
            load_classification_ids: Vec::new(), // Derived — reset.
            calculation_classification_id: String::new(), // Derived — reset.
        });
    }

    // Step 4: Clone fixtures (derived fields reset).
    let mut cloned_fixtures: Vec<ElectricalFixture> = Vec::new();
    for old_id in &subtree_fixture_ids {
        let src = project
            .fixtures
            .iter()
            .find(|f| &f.id == old_id)
            .ok_or_else(|| TreeError::NodeNotFound(old_id.clone()))?;
        let new_id = id_map.get(old_id).cloned().unwrap_or_default();
        cloned_fixtures.push(ElectricalFixture {
            id: new_id,
            name: src.name.clone(),
            category: src.category,
            load_classification_id: src.load_classification_id.clone(), // FK preserved.
            load_calc: src.load_calc.clone(),
            load_classification_ids: src.load_classification_ids.clone(), // Persisted source-of-truth.
            calculation_classification_id: String::new(), // Derived — reset.
        });
    }

    // Step 5: Clone circuits that connect nodes within the subtree, plus
    // the root circuit that will connect new_parent_id → new root panel.
    let mut cloned_circuits: Vec<Circuit> = Vec::new();

    // Root edge: from new_parent_id to the cloned root panel.
    let new_root_id = id_map
        .get(&req.source_node_id)
        .cloned()
        .ok_or_else(|| TreeError::NodeNotFound(req.source_node_id.clone()))?;
    cloned_circuits.push(default_circuit(
        &req.new_parent_id,
        &new_root_id,
        CircuitDestinationType::Pdb,
    ));

    // Internal edges: any circuit whose source is in the subtree and
    // whose destinations are also in the subtree.
    for circuit in &project.circuits {
        // Source must be in subtree.
        if !id_map.contains_key(&circuit.source_panel_id) {
            continue;
        }
        // All destinations must be in subtree (otherwise it's an edge
        // leaving the subtree, which we don't clone).
        let all_in_subtree = circuit
            .destination_ids
            .iter()
            .all(|d| id_map.contains_key(d));
        if !all_in_subtree {
            continue;
        }
        let new_source = id_map
            .get(&circuit.source_panel_id)
            .cloned()
            .unwrap_or_default();
        let new_dests: Vec<String> = circuit
            .destination_ids
            .iter()
            .map(|d| id_map.get(d).cloned().unwrap_or_default())
            .collect();
        cloned_circuits.push(Circuit {
            id: new_id(),
            name: circuit.name.clone(),
            code: circuit.code.clone(),
            source_panel_id: new_source,
            destination_ids: new_dests,
            destination_type: circuit.destination_type,
            cable_connection_type: circuit.cable_connection_type,
            sld_circuit_type: circuit.sld_circuit_type,
            load_calc_type: circuit.load_calc_type,
            // Slot assignment is panel-instance-specific — drop on clone.
            start_slot_index: None,
            wiring_spec: circuit.wiring_spec.clone(),
            breaker_spec: circuit.breaker_spec.clone(),
        });
    }

    // Step 6: Append cloned entities to the project.
    project.panels.append(&mut cloned_panels);
    project.fixtures.append(&mut cloned_fixtures);
    project.circuits.append(&mut cloned_circuits);

    // Step 7: Validate the resulting DAG.
    validate_dag(project).map_err(|e| TreeError::DagValidation(e.to_string()))?;

    Ok(new_root_id)
}

// ── Batch Delete ────────────────────────────────────────────────────

/// Batch-delete multiple nodes and all their descendants.
///
/// Non-existent ids are silently skipped. Returns the total number of
/// nodes removed (including cascade-deleted descendants).
///
/// Internally this performs a single BFS over all input ids to collect
/// the doomed set, then a single `retain` pass and a single DAG
/// validation — more efficient than calling `delete_node` per id.
pub fn batch_delete_nodes(project: &mut Project, node_ids: &[String]) -> Result<usize, TreeError> {
    let mut doomed: HashSet<String> = HashSet::new();
    for node_id in node_ids {
        if node_exists(project, node_id).is_none() {
            continue; // Skip non-existent ids.
        }
        // Collect this node's descendants (BFS) and merge into doomed.
        let descendants = collect_descendants(project, node_id);
        doomed.extend(descendants);
    }

    let deleted_count = doomed.len();
    if deleted_count == 0 {
        return Ok(0);
    }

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
    Ok(deleted_count)
}
