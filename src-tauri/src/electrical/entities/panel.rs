use serde::{Deserialize, Serialize};

use crate::electrical::enums::{PanelSupplyMode, PanelType};
use crate::electrical::value_objects::{
    LoadCalculation, PanelSlot, PhaseInfo, Rating, SurgeProtector,
};

/// Panel (internal node in DAG graph)
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Panel {
    /// UUID
    pub id: String,
    pub name: String,
    /// Panel mark (e.g. 1AL, 2AP)
    pub mark: String,
    /// Panel type
    #[serde(rename = "type")]
    pub panel_type: PanelType,
    pub supply_mode: PanelSupplyMode,
    pub is_manual_override: bool,
    pub load_calc: LoadCalculation,
    pub phase_info: PhaseInfo,
    pub rating: Rating,
    pub surge_protector: SurgeProtector,
    /// Panel slots
    pub slots: Vec<PanelSlot>,
    /// Maximum slot count (e.g. 12, 24, 36)
    pub max_slot_count: u32,
    /// Repeat count for typical floors(default: 1)
    pub repeat_count: u32,
    /// references to LoadClassification entity
    pub calculation_classification_id: String,
}
