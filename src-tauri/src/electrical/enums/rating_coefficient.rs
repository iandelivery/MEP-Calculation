use serde::{Deserialize, Serialize};

/// 额定系数（unit enum，数值通过 value() 方法获取）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RatingCoefficient {
    /// 电动机统一系数
    MotorUniform,
    /// 电动机大额定系数
    MotorLargeRating,
    /// 双电源切换系数
    Ats,
    /// 常规系数
    Common,
}

impl RatingCoefficient {
    /// 返回额定系数值（依据 GB 50054 / JGJ 16）
    pub fn value(&self) -> f64 {
        match self {
            Self::MotorUniform => 1.25,
            Self::MotorLargeRating => 1.1,
            Self::Ats => 1.25,
            Self::Common => 1.1,
        }
    }
}
