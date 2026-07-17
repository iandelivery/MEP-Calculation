use serde::{Deserialize, Serialize};

use crate::electrical::enums::FixtureType;
use crate::electrical::value_objects::FixtureLoad;

/// 用电设备（DAG 叶子节点）
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ElectricalFixture {
    /// UUID
    pub id: String,
    pub name: String,
    /// 设备类型
    pub category: FixtureType,
    /// 负荷分类 ID（引用 LoadClassification 参照主数据）
    pub load_classification_id: String,
    pub load_calc: FixtureLoad,
    /// 计算分类 ID（引用 LoadClassification）
    pub calculation_classification_id: String,
}
