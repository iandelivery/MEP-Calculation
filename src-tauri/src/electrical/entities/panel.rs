use serde::{Deserialize, Serialize};

use crate::electrical::enums::{PanelSupplyMode, PanelType};
use crate::electrical::value_objects::{
    LoadCalculation, PanelSlot, PhaseInfo, Rating, SurgeProtector,
};

use super::ElectricalNode;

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
    /// Derived: all downstream fixtures' load_classification_ids (deduplicated).
    #[serde(skip)]
    pub load_classification_ids: Vec<String>,
    /// Derived: calculation classification id, fire-grade takes priority.
    #[serde(skip)]
    pub calculation_classification_id: String,
}

impl ElectricalNode for Panel {
    fn id(&self) -> &str {
        &self.id
    }
    fn load_classification_ids(&self) -> &[String] {
        &self.load_classification_ids
    }
    fn calculation_classification_id(&self) -> &str {
        &self.calculation_classification_id
    }
}
