use serde::{Deserialize, Serialize};

use crate::electrical::enums::WireSizeCalculation;

/// Wire type (user can CRUD)
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WireType {
    /// UUID
    pub id: String,
    pub name: String,
    pub insulation: String,
    /// System-defined, cannot be deleted, not editable
    pub is_system_defined: bool,
    pub wire_size_calculation: WireSizeCalculation,
}
