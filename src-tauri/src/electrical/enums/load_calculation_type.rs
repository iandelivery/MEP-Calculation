use serde::{Deserialize, Serialize};

/// 负荷计算类型（决定计算方法）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LoadCalculationType {
    /// 常规（需要系数法）
    Common,
    /// 消防（不乘同时系数）
    Fire,
    /// 电动机（换算公式）
    Motor,
}
