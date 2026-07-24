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

impl Default for Rating {
    fn default() -> Self {
        Self {
            rating_current: 16.0,
            frame_current: 63.0,
            coefficient_type: RatingCoefficientType::Uniform,
        }
    }
}
