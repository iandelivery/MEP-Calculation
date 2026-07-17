use serde::{Deserialize, Serialize};

use crate::electrical::enums::Phase;
use crate::electrical::value_objects::PhaseInfo;

/// 配电箱内一个回路位（slot）
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PanelSlot {
    /// slot 序号，从 1 开始
    pub index: u32,
    /// 是否为备用位
    pub is_spare: bool,
}

impl PanelSlot {
    /// 推导该 slot 所在相别。
    /// 三相面板：A-B-C 循环，即 ["A","B","C"][(index - 1) % 3]
    /// 单相面板：全部 A
    /// 依据 JGJ 16 §3.1.7
    pub fn phase(&self, panel_phase_info: &PhaseInfo) -> Phase {
        match panel_phase_info.phase {
            Phase::Three => match (self.index - 1) % 3 {
                0 => Phase::A,
                1 => Phase::B,
                _ => Phase::C,
            },
            _ => Phase::A,
        }
    }
}
