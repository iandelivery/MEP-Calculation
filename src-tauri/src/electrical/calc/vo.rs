use serde::{Deserialize, Serialize};

use crate::electrical::enums::LoadCalculationType;

/// 计算用负荷分类值对象。
///
/// 在负荷计算开始时，按 scratch 规则从下游 fixtures 汇总得出，用于选取计算方法。
/// 与 [`LoadClassification`](crate::electrical::entities::LoadClassification)
/// 实体及 [`LoadGrade`](crate::electrical::enums::LoadGrade) 区分：后者是用户可
/// 编辑的分类与供电等级，本值对象是计算过程的中间产物。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CalcLoadClassificationVo {
    pub calc_type: LoadCalculationType,
}

impl CalcLoadClassificationVo {
    pub fn new(calc_type: LoadCalculationType) -> Self {
        Self { calc_type }
    }
}
