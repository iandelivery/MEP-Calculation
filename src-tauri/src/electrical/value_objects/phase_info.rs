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

/// 验证错误
#[derive(Debug, Clone, PartialEq)]
pub struct ValidationError {
    pub field: String,
    pub message: String,
}

impl PhaseInfo {
    /// 校验 voltage 与 phase 的一致性：
    /// - V220 必须对应 Single
    /// - V380 必须对应 Three
    ///
    /// 依据 GB 50054
    pub fn validate(&self) -> Result<(), Vec<ValidationError>> {
        let mut errors = vec![];

        let valid = matches!(
            (&self.voltage, &self.phase),
            (Voltage::V220, Phase::Single) | (Voltage::V380, Phase::Three)
        );

        if !valid {
            errors.push(ValidationError {
                field: "voltage/phase".to_string(),
                message: "V220 must pair with Single phase, V380 with Three".to_string(),
            });
        }

        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors)
        }
    }
}

impl Default for PhaseInfo {
    fn default() -> Self {
        Self {
            voltage: Voltage::V380,
            phase: Phase::Three,
            phase_distribution_mode: PhaseDistributionMode::Auto,
        }
    }
}
