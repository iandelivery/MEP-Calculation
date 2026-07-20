use serde::{Deserialize, Serialize};

use crate::electrical::value_objects::{LoadCalculation, PhaseInfo, Rating};

use super::ElectricalNode;

/// Transformer (root node in DAG graph)
///
/// Represents the high-voltage/low-voltage transformer that serves as the
/// single root of the electrical DAG. It has no upstream parent — every
/// other panel/fixture is reachable from a transformer via
/// [`Circuit`](super::Circuit) edges.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Transformer {
    /// UUID
    pub id: String,
    pub name: String,
    /// Transformer mark (e.g. T1, T2)
    pub mark: String,
    pub load_calc: LoadCalculation,
    pub phase_info: PhaseInfo,
    pub rating: Rating,
    /// Derived: all downstream fixtures' load_classification_ids (deduplicated).
    #[serde(skip)]
    pub load_classification_ids: Vec<String>,
    /// Derived: calculation classification id, fire-grade takes priority.
    #[serde(skip)]
    pub calculation_classification_id: String,
}

impl ElectricalNode for Transformer {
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
