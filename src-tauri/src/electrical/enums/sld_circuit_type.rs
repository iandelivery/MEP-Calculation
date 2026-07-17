use serde::{Deserialize, Serialize};

/// 单线图回路类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SldCircuitType {
    /// 充电桩
    ChargingPoint,
    /// 应急照明
    EmergencyLighting,
    /// 照明
    Lighting,
    /// 室外照明
    LightingOutdoor,
    /// 链接箱
    LinkedPdb,
    /// 电动机
    MotorCommon,
    /// 电动机-双功率
    MotorDoublePower,
    /// 次级箱
    Pdb,
    /// 水泵控制箱
    PumpControlbox,
    /// 插座
    Socket,
    /// 备用
    Spare,
    /// T接箱
    TeePdb,
}
