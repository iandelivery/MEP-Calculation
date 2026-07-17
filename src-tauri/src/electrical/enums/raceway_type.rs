use serde::{Deserialize, Serialize};

/// 敷设方式类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RacewayType {
    /// 穿管
    Conduit,
    /// 桥架
    CableTray,
}
