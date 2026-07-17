use serde::{Deserialize, Serialize};

use crate::electrical::enums::LoadGrade;

/// 负荷分类（参照主数据实体，用户可 CRUD）
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LoadClassification {
    /// UUID
    pub id: String,
    pub name: String,
    pub load_grade: LoadGrade,
    /// 系统预设不可删除（可编辑）
    pub is_system_defined: bool,
    /// 是否可被用户分配给节点
    pub user_assignable: bool,
}
