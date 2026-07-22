use serde::{Deserialize, Serialize};

/// 电涌保护器值对象
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SurgeProtector {
    /// 是否设置
    pub is_present: bool,
    /// 极数: 1P, 2P, 3P, 4P
    pub pole_count: Option<u8>,
    /// 电压保护水平 Up（如 "1.2kV"、"2.0kV"）
    pub voltage_protection_level: Option<String>,
}

impl SurgeProtector {
    /// 校验：is_present 为 false 时，pole_count 和 voltage_protection_level 应为 None
    pub fn validate(&self) -> Result<(), String> {
        if !self.is_present {
            if self.pole_count.is_some() {
                return Err("pole_count must be None when is_present is false".to_string());
            }
            if self.voltage_protection_level.is_some() {
                return Err(
                    "voltage_protection_level must be None when is_present is false".to_string(),
                );
            }
        }
        Ok(())
    }
}

impl Default for SurgeProtector {
    fn default() -> Self {
        Self {
            is_present: false,
            pole_count: None,
            voltage_protection_level: None,
        }
    }
}
