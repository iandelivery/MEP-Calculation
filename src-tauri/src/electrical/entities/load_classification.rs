use serde::{Deserialize, Serialize};

use crate::electrical::enums::LoadGrade;

/// Load classification (user can CRUD)
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LoadClassification {
    /// UUID
    pub id: String,
    pub name: String,
    pub load_grade: LoadGrade,
    /// System-defined, cannot be deleted, not editable
    pub is_system_defined: bool,
    /// Whether user can assign this classification to a DAG node
    pub user_assignable: bool,
}
