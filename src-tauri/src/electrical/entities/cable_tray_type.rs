use serde::{Deserialize, Serialize};

/// Cable tray type (user can CRUD)
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CableTrayType {
    /// UUID
    pub id: String,
    pub name: String,
    /// System-defined, cannot be deleted, not editable
    pub is_system_defined: bool,
}
