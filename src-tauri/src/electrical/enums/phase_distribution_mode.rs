use serde::{Deserialize, Serialize};

/// 相别分配模式
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PhaseDistributionMode {
    /// 手动分配
    Manual,
    /// 自动平衡
    Auto,
}
