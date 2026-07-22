use serde::{Deserialize, Serialize};

/// 用电设备负荷值对象
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FixtureLoad {
    /// 需要系数
    pub kx: f64,
    /// 设备功率 kW
    pub pe: f64,
    /// 功率因数
    pub cosphi: f64,
}

impl FixtureLoad {
    /// 有功功率 kW: pj = pe × kx
    pub fn pj(&self) -> f64 {
        self.pe * self.kx
    }

    /// 无功功率 kvar: qj = pj × tan(arccos(cosphi))
    pub fn qj(&self) -> f64 {
        self.pj() * self.cosphi.acos().tan()
    }

    /// 视在功率 kVA: sj = pj / cosphi
    pub fn sj(&self) -> f64 {
        self.pj() / self.cosphi
    }
}

impl Default for FixtureLoad {
    fn default() -> Self {
        Self {
            kx: 0.8,
            pe: 0.0,
            cosphi: 0.9,
        }
    }
}
