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
