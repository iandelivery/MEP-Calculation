use serde::{Deserialize, Serialize};

/// 负荷等级（用于计算分类汇总）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LoadGrade {
    /// 常规
    Common,
    /// 消防
    Fire,
    /// 确保（双电源配电箱中的确保负荷）
    Secure,
}
