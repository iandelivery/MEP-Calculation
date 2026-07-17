use serde::{Deserialize, Serialize};

/// 额定系数类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RatingCoefficientType {
    /// 统一系数
    Uniform,
    /// 电动机系数
    Motor,
}
