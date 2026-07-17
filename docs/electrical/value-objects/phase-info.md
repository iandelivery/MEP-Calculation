# PhaseInfoVo

相别与电压信息值对象。

- voltage: Voltage
  - 220V（单相 220V）
  - 380V（三相 380V）
- phase: Phase
  - Single（单相）
  - Three（三相）
- phase_distribution_mode: PhaseDistributionMode
  - Manual（手动分配）
  - Auto（自动平衡）

## Constraints

- voltage 与 phase 必须一致：V220 ↔ One，V380 ↔ Three
