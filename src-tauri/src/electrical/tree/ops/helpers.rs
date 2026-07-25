//! Shared helpers for tree operations.

use uuid::Uuid;

use crate::electrical::entities::Circuit;
use crate::electrical::enums::{CableConnectionType, CircuitDestinationType, LoadCalculationType, SldCircuitType};
use crate::electrical::project::Project;
use crate::electrical::value_objects::{BreakerSpec, WiringSpec};

use crate::electrical::tree::model::NodeType;

/// Generate a new UUID v4 string.
pub(crate) fn new_id() -> String {
    Uuid::new_v4().to_string()
}

/// Check whether `node_id` exists as a Transformer, Panel, or Fixture.
pub(crate) fn node_exists(project: &Project, node_id: &str) -> Option<NodeType> {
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
pub(crate) fn is_valid_panel_parent(project: &Project, parent_id: &str) -> bool {
    project.transformers.iter().any(|t| t.id == parent_id)
        || project.panels.iter().any(|p| p.id == parent_id)
}

/// Check whether `parent_id` is a Panel (valid parent for a Fixture).
pub(crate) fn is_valid_fixture_parent(project: &Project, parent_id: &str) -> bool {
    project.panels.iter().any(|p| p.id == parent_id)
}

/// Return the lowercase serde name of a [`NodeType`] for error messages.
pub(crate) fn node_type_str(t: NodeType) -> &'static str {
    match t {
        NodeType::Transformer => "transformer",
        NodeType::Panel => "panel",
        NodeType::Fixture => "fixture",
    }
}

/// Create a default Circuit edge connecting `parent_id` to `child_id`.
pub(crate) fn default_circuit(parent_id: &str, child_id: &str, dest_type: CircuitDestinationType) -> Circuit {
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
