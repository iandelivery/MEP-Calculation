use serde::{Deserialize, Serialize};

/// Conduit type (user can CRUD)
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConduitType {
    /// UUID
    pub id: String,
    pub name: String,
    /// System-defined, cannot be deleted, not editable
    pub is_system_defined: bool,
}
