use serde::{Deserialize, Serialize};

use crate::electrical::enums::{
    CableConnectionType, CircuitDestinationType, LoadCalculationType, SldCircuitType,
};
use crate::electrical::value_objects::{BreakerSpec, WiringSpec};

/// DAG Edge
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Circuit {
    /// UUID
    pub id: String,
    pub name: String,
    /// Circuit code (e.g. 1W1, 2W2)
    pub code: String,
    /// Source panel's ID
    pub source_panel_id: String,
    /// Destination node IDs (one circuit can serve multiple devices of the same type)
    pub destination_ids: Vec<String>,
    pub destination_type: CircuitDestinationType,
    pub cable_connection_type: CableConnectionType,
    pub sld_circuit_type: SldCircuitType,
    pub load_calc_type: LoadCalculationType,
    /// Start slot index in source_panel, None = not assigned   
    pub start_slot_index: Option<u32>,
    pub wiring_spec: WiringSpec,
    pub breaker_spec: BreakerSpec,
}
