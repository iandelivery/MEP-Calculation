use serde::{Deserialize, Serialize};

use crate::electrical::entities::{
    Circuit, ElectricalFixture, LoadClassification, Panel, Transformer,
};

/// Schema version currently supported by this build.
pub const SUPPORTED_SCHEMA_VERSION: &str = "0.1.0";

/// Root project document. Owns every entity in the calculation.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Project {
    pub schema_version: String,
    pub load_classifications: Vec<LoadClassification>,
    pub transformers: Vec<Transformer>,
    pub panels: Vec<Panel>,
    pub fixtures: Vec<ElectricalFixture>,
    pub circuits: Vec<Circuit>,
}

impl Project {
    /// Create an empty project using the current supported schema version.
    pub fn new() -> Self {
        Self {
            schema_version: SUPPORTED_SCHEMA_VERSION.to_string(),
            load_classifications: Vec::new(),
            transformers: Vec::new(),
            panels: Vec::new(),
            fixtures: Vec::new(),
            circuits: Vec::new(),
        }
    }
}

impl Default for Project {
    fn default() -> Self {
        Self::new()
    }
}
