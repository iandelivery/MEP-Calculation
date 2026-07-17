use serde::{Deserialize, Serialize};

/// 配电箱类型（扁平 enum，命名编码层级关系）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PanelType {
    // 开关柜
    Switchgear,

    // 直流配电箱
    PowerDistributionBoxDc,
    EmergencyDcPowerSupply,

    // 交流配电箱
    PowerDistributionBoxAc,
    AlLightingPanel,
    ApPowerSupply,
    ApeEmergencyPowerSupply,
    AlpLightingAndPowerPanel,
    MultiPurposePowerSupply,
    PowerMeterPanel,

    // 双电源配电箱
    DualPowerDistributionBox,

    // 控制箱
    ControlBox,
    DtElevator,
    XdtFireElevator,
    XfbFirePump,
    FjFireAlarm,
    ShbWaterSupplyPump,
    RsaFireShutterA,
    RsbFireShutterB,
    DyPowerSupply,
}
