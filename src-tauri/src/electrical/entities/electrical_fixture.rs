use serde::{Deserialize, Serialize};

use crate::electrical::enums::FixtureType;
use crate::electrical::value_objects::FixtureLoad;

/// Electrical fixture (leaf node in DAG graph)
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ElectricalFixture {
    /// UUID
    pub id: String,
    pub name: String,
    pub category: FixtureType,
    /// references to LoadClassification entity
    pub load_classification_id: String,
    pub load_calc: FixtureLoad,
    /// references to LoadClassification entity
    pub calculation_classification_id: String,
}
