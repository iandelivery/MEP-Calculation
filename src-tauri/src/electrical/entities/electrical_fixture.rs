use serde::{Deserialize, Serialize};

use crate::electrical::enums::FixtureType;
use crate::electrical::value_objects::FixtureLoad;

use super::ElectricalNode;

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
    /// Persisted: user-edited classification ids for this fixture.
    /// While a fixture typically has a single classification (its
    /// `load_classification_id`), this vec allows multi-class fixtures
    /// and serves as the source of truth for downstream aggregation.
    pub load_classification_ids: Vec<String>,
    /// Derived: equals load_classification_id.
    #[serde(skip)]
    pub calculation_classification_id: String,
}

impl ElectricalNode for ElectricalFixture {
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
