use serde::{Deserialize, Serialize};

use crate::electrical::enums::{RacewayType, WiringInstallationType};

/// 回路导体与敷设方式值对象
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WiringSpec {
    /// 线缆型号 ID（引用 WireType 参照主数据）
    pub wire_type_id: String,
    /// 敷设方式类型
    pub raceway_type: RacewayType,
    /// 穿管类型 ID（引用 ConduitType 参照主数据）
    pub conduit_type_id: Option<String>,
    /// 桥架类型 ID（引用 CableTrayType 参照主数据）
    pub cable_tray_type_id: Option<String>,
    /// 敷设方式 1
    pub installation_type_1: WiringInstallationType,
    /// 敷设方式 2
    pub installation_type_2: Option<WiringInstallationType>,
}

impl Default for WiringSpec {
    fn default() -> Self {
        Self {
            wire_type_id: String::new(),
            raceway_type: RacewayType::Conduit,
            conduit_type_id: None,
            cable_tray_type_id: None,
            installation_type_1: WiringInstallationType::Ab,
            installation_type_2: None,
        }
    }
}
