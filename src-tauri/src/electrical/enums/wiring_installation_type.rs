use serde::{Deserialize, Serialize};

/// 敷设方式（依据 GB 50054 图集编号）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum WiringInstallationType {
    /// 沿或跨梁敷设
    Ab,
    /// 沿或跨柱敷设
    Ac,
    /// 沿天棚或顶板面敷设
    Ce,
    /// 暗敷在天棚或顶板内
    Sce,
    /// 沿墙面敷设
    Ws,
    /// 沿屋面敷设
    Rs,
    /// 暗敷在顶板或天棚内
    Cc,
    /// 暗敷在梁内
    Bc,
    /// 暗敷在柱内
    Clc,
    /// 暗敷在墙内
    Wc,
    /// 敷设在地板或地面内
    Fc,
}
