use serde::{Deserialize, Serialize};

/// 回路目标类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CircuitDestinationType {
    /// 配电箱
    Pdb,
    /// 用电设备
    Fixture,
}
