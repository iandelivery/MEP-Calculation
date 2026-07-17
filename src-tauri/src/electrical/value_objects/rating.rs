use serde::{Deserialize, Serialize};

use crate::electrical::enums::RatingCoefficientType;

/// 额定电流与壳架等级值对象
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Rating {
    /// 额定电流 A
    pub rating_current: f64,
    /// 壳架电流 A
    pub frame_current: f64,
    pub coefficient_type: RatingCoefficientType,
}
