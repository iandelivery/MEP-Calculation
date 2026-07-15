# FixtureLoadVo

用电设备负荷值对象。

- kx: f32（需要系数）
- pe: f32（设备功率 kW）
- cosphi: f32（功率因数）

## Derived

- pj = pe × kx（有功功率 kW）
- qj = pj × tan(acos(cosphi))（无功功率 kvar）
- sj = pj / cosphi（视在功率 kVA）
