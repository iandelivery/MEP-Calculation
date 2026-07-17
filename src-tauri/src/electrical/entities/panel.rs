use serde::{Deserialize, Serialize};

use crate::electrical::enums::{PanelSupplyMode, PanelType};
use crate::electrical::value_objects::{
    LoadCalculation, PanelSlot, PhaseInfo, Rating, SurgeProtector,
};

/// 配电箱（DAG 内部节点）
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Panel {
    /// UUID
    pub id: String,
    pub name: String,
    /// 配电箱编号（如 1AL、2AP）
    pub mark: String,
    /// 配电箱类型（Rust 保留字，序列化为 "type"）
    #[serde(rename = "type")]
    pub panel_type: PanelType,
    pub supply_mode: PanelSupplyMode,
    pub is_manual_override: bool,
    pub load_calc: LoadCalculation,
    pub phase_info: PhaseInfo,
    pub rating: Rating,
    pub surge_protector: SurgeProtector,
    /// 回路位列表
    pub slots: Vec<PanelSlot>,
    /// 最大回路位数（如 12, 24, 36）
    pub max_slot_count: u32,
    /// 重复次数（标准层使用，默认 1）
    pub repeat_count: u32,
    /// 计算分类 ID（引用 LoadClassification）
    pub calculation_classification_id: String,
}
