use serde::{Deserialize, Serialize};

/// 电缆连接方式
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CableConnectionType {
    /// T接
    Tee,
    /// 放射
    Radiation,
    /// 插接
    Plug,
    /// 链接
    Linked,
}
