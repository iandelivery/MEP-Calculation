use serde::{Deserialize, Serialize};

/// 配电箱内一个回路位（slot）
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PanelSlot {
    /// slot 序号，从 1 开始
    pub index: u32,
    /// 是否为备用位
    pub is_spare: bool,
}
