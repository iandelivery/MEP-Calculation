use serde::{Deserialize, Serialize};

/// 电压等级
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Voltage {
    /// 单相 220V
    V220,
    /// 三相 380V
    V380,
}
