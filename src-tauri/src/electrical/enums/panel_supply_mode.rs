use serde::{Deserialize, Serialize};

/// 配电箱供电模式
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PanelSupplyMode {
    /// 单电源
    Single,
    /// 双电源
    Dual,
}
