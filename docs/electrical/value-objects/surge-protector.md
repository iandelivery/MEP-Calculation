# SurgeProtectorVo

电涌保护器值对象。

- is_present: bool（是否设置）
- pole_count: Option<u8>（极数：1P、2P、3P、4P）
- voltage_protection_level: Option<String>（电压保护水平 Up，如 "1.2kV"、"2.0kV"）

## Constraints

- is_present 为 false 时，pole_count 和 voltage_protection_level 应为 None
