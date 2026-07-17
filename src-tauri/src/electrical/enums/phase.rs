use serde::{Deserialize, Serialize};

/// 相别
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Phase {
    /// 单相
    Single,
    /// 三相
    Three,
    /// A 相
    A,
    /// B 相
    B,
    /// C 相
    C,
}
