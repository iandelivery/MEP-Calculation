use serde::{Deserialize, Serialize};

/// 导线截面选型计算模式
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum WireSizeCalculation {
    /// 电机直接启动
    MotorDirect,
    /// 电机星三角启动
    MotorWyeDelta,
    /// 三相回路
    ThreePhase,
    /// 三相零线折减
    ThreePhaseReducedNeutral,
    /// 单相回路
    SinglePhase,
}

impl Default for WireSizeCalculation {
    fn default() -> Self {
        Self::ThreePhase
    }
}
