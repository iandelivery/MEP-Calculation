use serde::{Deserialize, Serialize};

use crate::electrical::enums::CircuitBreakerType;

/// Circuit breaker and protection device value object
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BreakerSpec {
    pub circuit_switch_type: CircuitBreakerType,
    pub has_meter: bool,
    pub has_transformer: bool,
    pub has_contactor: bool,
    pub has_thermal_relay: bool,
    pub has_fuse: bool,
}
