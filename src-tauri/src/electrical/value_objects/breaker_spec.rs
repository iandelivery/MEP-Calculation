use serde::{Deserialize, Serialize};

use crate::electrical::enums::CircuitBreakerType;

/// 回路开关与保护器件值对象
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

impl Default for BreakerSpec {
    fn default() -> Self {
        Self {
            circuit_switch_type: CircuitBreakerType::Breaker,
            has_meter: false,
            has_transformer: false,
            has_contactor: false,
            has_thermal_relay: false,
            has_fuse: false,
        }
    }
}
