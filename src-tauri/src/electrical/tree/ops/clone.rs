//! Deep-clone subtree operation.

use std::collections::{HashSet, VecDeque};

use crate::electrical::entities::{Circuit, ElectricalFixture, Panel};
use crate::electrical::enums::CircuitDestinationType;
use crate::electrical::project::{validate_dag, Project};

use super::helpers::{default_circuit, is_valid_panel_parent, new_id, node_exists};
use crate::electrical::tree::model::{CloneSubtreeRequest, NodeType};
use crate::electrical::tree::error::TreeError;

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
///   (`load_classification_id`, `wire_type_id`, etc.) are preserved.
/// - Panel `slots` configuration is NOT copied.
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
            if project.panels.iter().any(|p| p.id == current) {
                subtree_panel_ids.push(current.clone());
            } else if project.fixtures.iter().any(|f| f.id == current) {
                subtree_fixture_ids.push(current.clone());
            }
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
            slots: Vec::new(),
            max_slot_count: src.max_slot_count,
            repeat_count: src.repeat_count,
            load_classification_ids: Vec::new(),
            calculation_classification_id: String::new(),
        });
    }

    // Step 4: Clone fixtures (derived fields reset).
    let mut cloned_fixtures: Vec<ElectricalFixture> = Vec::new();
    for old_id in &subtree_fixture_ids {
        let src = project
            .fixtures
            .iter()
            .find(|f| f.id == *old_id)
            .ok_or_else(|| TreeError::NodeNotFound(old_id.clone()))?;
        let new_id = id_map.get(old_id).cloned().unwrap_or_default();
        cloned_fixtures.push(ElectricalFixture {
            id: new_id,
            name: src.name.clone(),
            category: src.category,
            load_classification_id: src.load_classification_id.clone(),
            load_calc: src.load_calc.clone(),
            load_classification_ids: src.load_classification_ids.clone(),
            calculation_classification_id: String::new(),
        });
    }

    // Step 5: Clone circuits that connect nodes within the subtree, plus
    // the root circuit that will connect new_parent_id → new root panel.
    let mut cloned_circuits: Vec<Circuit> = Vec::new();

    let new_root_id = id_map
        .get(&req.source_node_id)
        .cloned()
        .ok_or_else(|| TreeError::NodeNotFound(req.source_node_id.clone()))?;
    cloned_circuits.push(default_circuit(
        &req.new_parent_id,
        &new_root_id,
        CircuitDestinationType::Pdb,
    ));

    for circuit in &project.circuits {
        if !id_map.contains_key(&circuit.source_panel_id) {
            continue;
        }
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
