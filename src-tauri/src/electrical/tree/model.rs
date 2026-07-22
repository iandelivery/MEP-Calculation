use serde::{Deserialize, Serialize};

use crate::electrical::entities::{ElectricalFixture, Panel, Transformer};
use crate::electrical::enums::{
    CableConnectionType, FixtureType, LoadCalculationType, LoadGrade, PanelSupplyMode,
    PanelType, Phase, SldCircuitType, WireSizeCalculation,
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

// ── Reference Data DTOs ───────────────────────────────────────────────

/// Discriminator for the four reference data types.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RefType {
    LoadClassification,
    WireType,
    ConduitType,
    CableTrayType,
}

/// Request payload for creating a new reference data entry.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateRefRequest {
    pub ref_type: RefType,
    pub name: String,
    pub load_grade: Option<LoadGrade>,
    pub insulation: Option<String>,
    pub wire_size_calculation: Option<WireSizeCalculation>,
}

/// Reference data update patch. Uses internal tag (`refType`).
#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "refType", rename_all = "camelCase")]
pub enum PatchRef {
    LoadClassification {
        name: Option<String>,
        load_grade: Option<LoadGrade>,
        user_assignable: Option<bool>,
    },
    WireType {
        name: Option<String>,
        insulation: Option<String>,
        wire_size_calculation: Option<WireSizeCalculation>,
    },
    ConduitType {
        name: Option<String>,
    },
    CableTrayType {
        name: Option<String>,
    },
}

// ── Circuit Edit DTOs ─────────────────────────────────────────────────

/// Patch for updating Circuit business fields.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PatchCircuit {
    pub name: Option<String>,
    pub code: Option<String>,
    pub cable_connection_type: Option<CableConnectionType>,
    pub sld_circuit_type: Option<SldCircuitType>,
    pub load_calc_type: Option<LoadCalculationType>,
    /// `Some(None)` clears the slot assignment; `None` leaves it unchanged.
    pub start_slot_index: Option<Option<u32>>,
    pub wiring_spec: Option<WiringSpec>,
    pub breaker_spec: Option<BreakerSpec>,
}

// ── Validation ────────────────────────────────────────────────────────

/// A single validation issue found by `validate_project`.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ValidationError {
    pub code: String,
    pub message: String,
    pub node_id: Option<String>,
}

// ── Query DTOs ───────────────────────────────────────────────────────

/// Lightweight reference data item for frontend dropdowns.
///
/// Carries only the fields needed for selection UIs; type-specific fields
/// are `Option` and populated based on `ref_type`.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RefListItem {
    pub id: String,
    pub name: String,
    pub ref_type: RefType,
    pub load_grade: Option<LoadGrade>,
    pub insulation: Option<String>,
    pub wire_size_calculation: Option<WireSizeCalculation>,
    pub is_system_defined: bool,
    pub user_assignable: Option<bool>,
}

/// Project-level summary used by the status bar / dashboard.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectSummary {
    pub schema_version: String,
    pub transformer_count: usize,
    pub panel_count: usize,
    pub fixture_count: usize,
    pub circuit_count: usize,
    pub load_classification_count: usize,
    pub wire_type_count: usize,
    pub conduit_type_count: usize,
    pub cable_tray_type_count: usize,
    /// Sum of all fixtures' device power (kW).
    pub total_pe: f64,
}

/// Direct children of a panel — used by the panel detail page to load
/// all immediate sub-panels and fixtures in one call.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PanelDirectChildren {
    pub panels: Vec<Panel>,
    pub fixtures: Vec<ElectricalFixture>,
}

// ── Slot / Phase DTOs ────────────────────────────────────────────────

/// Occupancy info for a single slot in a panel.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SlotInfo {
    pub index: u32,
    pub is_spare: bool,
    /// ID of the circuit occupying this slot, if any.
    pub assigned_circuit_id: Option<String>,
    /// Code of the occupying circuit (for direct display).
    pub assigned_circuit_code: Option<String>,
    /// Phase derived from `PanelSlot::phase(panel.phase_info)`.
    pub phase: Phase,
}

/// Full slot overview for a panel — covers 1..=max_slot_count.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PanelSlotOverview {
    pub panel_id: String,
    pub panel_name: String,
    pub max_slot_count: u32,
    pub slots: Vec<SlotInfo>,
}

/// Three-phase balance for a panel — sums `pj` per phase across the
/// panel's direct fixture circuits.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PhaseBalance {
    pub panel_id: String,
    /// Three-phase panel: populated; single-phase panel: zero.
    pub phase_a_pj: f64,
    pub phase_b_pj: f64,
    pub phase_c_pj: f64,
    /// Single-phase panel: populated; three-phase panel: zero.
    pub single_phase_pj: f64,
    /// `max(a,b,c) - min(a,b,c)` for three-phase; 0 for single-phase.
    pub imbalance: f64,
    /// Number of circuits contributing to the totals.
    pub circuit_count: usize,
}

// ── Clone DTOs ───────────────────────────────────────────────────────

/// Request payload for cloning a subtree (deep copy with new UUIDs).
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CloneSubtreeRequest {
    /// ID of the source subtree root (must be a Panel).
    pub source_node_id: String,
    /// Parent to attach the cloned subtree to.
    pub new_parent_id: String,
    /// Optional override for the new subtree root's name.
    pub new_name: Option<String>,
    /// Optional override for the new subtree root's mark.
    pub new_mark: Option<String>,
}
