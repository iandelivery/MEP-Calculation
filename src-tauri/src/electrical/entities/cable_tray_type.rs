use serde::{Deserialize, Serialize};

/// 桥架类型（参照主数据实体，用户可 CRUD）
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CableTrayType {
    /// UUID
    pub id: String,
    pub name: String,
    /// 系统预设不可删除（可编辑）
    pub is_system_defined: bool,
}
