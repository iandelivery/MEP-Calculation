use serde::{Deserialize, Serialize};

use crate::electrical::enums::RatingCoefficient;

/// 面板负荷计算值对象，包含手动输入与计算结果的对
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LoadCalculation {
    /// 手动需要系数
    pub kx_manual: Option<f64>,
    /// 手动功率因数
    pub cosphi_manual: Option<f64>,
    /// 手动设备功率 kW
    pub pe_manual: Option<f64>,
    /// 计算需要系数
    pub kx_calculated: f64,
    /// 计算功率因数
    pub cosphi_calculated: f64,
    /// 计算设备功率 kW
    pub pe_calculated: f64,
    /// 额定系数
    pub rating_coefficient: RatingCoefficient,
}

impl LoadCalculation {
    /// 计算有功功率 kW: pj = pe_calculated × kx_calculated
    pub fn pj_calculated(&self) -> f64 {
        self.pe_calculated * self.kx_calculated
    }

    /// 计算无功功率 kvar: qj = pj × tan(arccos(cosphi_calculated))
    pub fn qj_calculated(&self) -> f64 {
        self.pj_calculated() * self.cosphi_calculated.acos().tan()
    }

    /// 计算视在功率 kVA: sj = pj / cosphi_calculated
    pub fn sj_calculated(&self) -> f64 {
        self.pj_calculated() / self.cosphi_calculated
    }

    /// 计算电流 A（三相）: ij = sj / (√3 × voltage) × 1000
    /// 依据 JGJ 16 §3.1.7
    pub fn ij_calculated(&self, voltage: f64) -> f64 {
        (self.sj_calculated() / (3.0_f64.sqrt() * voltage)) * 1000.0
    }
}

impl Default for LoadCalculation {
    fn default() -> Self {
        Self {
            kx_manual: None,
            cosphi_manual: None,
            pe_manual: None,
            kx_calculated: 0.0,
            cosphi_calculated: 0.0,
            pe_calculated: 0.0,
            rating_coefficient: RatingCoefficient::Common,
        }
    }
}
