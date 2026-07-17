use serde::{Deserialize, Serialize};

use crate::electrical::enums::{Phase, PhaseDistributionMode, Voltage};

/// 相别与电压信息值对象
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PhaseInfo {
    pub voltage: Voltage,
    pub phase: Phase,
    pub phase_distribution_mode: PhaseDistributionMode,
}
