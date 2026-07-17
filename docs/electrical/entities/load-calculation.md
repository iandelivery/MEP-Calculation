# LoadCalculation

面板负荷计算值对象，包含手动输入与计算结果的对。

- kx_manual: Option<f32>（手动需要系数）
- cosphi_manual: Option<f32>（手动功率因数）
- pe_manual: Option<f32>（手动设备功率 kW）
- kx_calculated: f32（计算需要系数）
- cosphi_calculated: f32（计算功率因数）
- pe_calculated: f32（计算设备功率 kW）
- rating_coefficient: RatingCoefficient

## Derived

- pj_calculated = pe_calculated × kx_calculated（计算有功功率 kW）
- qj_calculated = pj_calculated × tan(acos(cosphi_calculated))（计算无功功率 kvar）
- sj_calculated = pj_calculated / cosphi_calculated（计算视在功率 kVA）
- ij_calculated = sj_calculated / (√3 × voltage) × 1000（计算电流 A，三相）
