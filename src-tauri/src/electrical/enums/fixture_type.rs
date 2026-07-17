use serde::{Deserialize, Serialize};

/// 用电设备类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum FixtureType {
    /// 照明
    Lighting,
    /// 插座
    Socket,
    /// 充电桩
    ChargingPoint,
    /// 电动机
    Motor,
    /// 卷帘
    Shutter,
    /// 应急照明
    EmergencyLighting,
    /// 室外照明
    OutdoorLighting,
    /// 备用
    Spare,
    /// 按面积计算
    AreaBased,
}
