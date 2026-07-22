use serde::{Deserialize, Serialize};

use crate::electrical::entities::{ElectricalFixture, Panel, Transformer};
use crate::electrical::enums::{
    FixtureType, LoadCalculationType, PanelSupplyMode, PanelType,
};
use crate::electrical::value_objects::{
    BreakerSpec, FixtureLoad, LoadCalculation, PanelSlot, PhaseInfo, Rating, SurgeProtector,
    WiringSpec,
};

/// Discriminator for the three node types in the electrical DAG.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum NodeType {
    Transformer,
    Panel,
    Fixture,
}

/// Lightweight tree node DTO for frontend tree rendering.
///
/// Contains only tree-relevant fields (id, name, mark, children).
/// Full entity data is available via [`get_node`](super::ops::get_node).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TreeNode {
    pub node_type: NodeType,
    pub id: String,
    pub name: String,
    pub mark: Option<String>,
    pub children: Vec<TreeNode>,
}

/// Request payload for creating a new node.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateNodeRequest {
    pub node_type: NodeType,
    /// Parent node ID. `None` only when creating a Transformer (root).
    pub parent_id: Option<String>,
    pub name: String,
    pub mark: Option<String>,
}

/// Full-field update patch. Uses internal tag (`nodeType`) per team-standards §2(b).
///
/// Only `Some` fields are applied; `None` fields retain their original value.
#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "nodeType", rename_all = "camelCase")]
pub enum PatchNode {
    Transformer {
        name: Option<String>,
        mark: Option<String>,
        load_calc: Option<LoadCalculation>,
        phase_info: Option<PhaseInfo>,
        rating: Option<Rating>,
    },
    Panel {
        name: Option<String>,
        mark: Option<String>,
        #[serde(rename = "type")]
        panel_type: Option<PanelType>,
        supply_mode: Option<PanelSupplyMode>,
        is_manual_override: Option<bool>,
        load_calc: Option<LoadCalculation>,
        phase_info: Option<PhaseInfo>,
        rating: Option<Rating>,
        surge_protector: Option<SurgeProtector>,
        slots: Option<Vec<PanelSlot>>,
        max_slot_count: Option<u32>,
        repeat_count: Option<u32>,
    },
    Fixture {
        name: Option<String>,
        category: Option<FixtureType>,
        load_classification_id: Option<String>,
        load_calc: Option<FixtureLoad>,
        load_classification_ids: Option<Vec<String>>,
    },
}

/// Full entity data returned by `get_node`.
///
/// Uses internal tag + flatten so the TS side receives a flat object:
/// `{ nodeType: "panel", id, name, ... }`.
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "nodeType", rename_all = "camelCase")]
pub enum NodeData {
    Transformer {
        #[serde(flatten)]
        data: Transformer,
    },
    Panel {
        #[serde(flatten)]
        data: Panel,
    },
    Fixture {
        #[serde(flatten)]
        data: ElectricalFixture,
    },
}

/// Default [`Circuit`](crate::electrical::entities::Circuit) fields used when
/// `create_node` auto-creates an edge.
#[allow(dead_code)]
pub(crate) struct DefaultCircuitFields;

#[allow(dead_code)]
impl DefaultCircuitFields {
    pub(crate) fn load_calc_type() -> LoadCalculationType {
        LoadCalculationType::Common
    }
    pub(crate) fn breaker_spec() -> BreakerSpec {
        BreakerSpec::default()
    }
    pub(crate) fn wiring_spec() -> WiringSpec {
        WiringSpec::default()
    }
}
