use serde::{Deserialize, Serialize};

use crate::electrical::enums::WireSizeCalculation;

/// 线缆型号（参照主数据实体，用户可 CRUD）
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WireType {
    /// UUID
    pub id: String,
    pub name: String,
    pub insulation: String,
    /// 系统预设不可删除（可编辑）
    pub is_system_defined: bool,
    pub wire_size_calculation: WireSizeCalculation,
}
