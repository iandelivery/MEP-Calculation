# WiringSpec

导体与敷设方式值对象。

- wiring_type: WiringType（线缆型号，如 WDZ-BYJ、WDZN-YJY 等）
- is_tray: bool（桥架敷设）
- is_conduit: bool（穿管敷设）
- conduit_type: Option<ConduitType>
- tray_type: Option<TrayType>
- installation_type_1: WiringInstallationType
- installation_type_2: Option<WiringInstallationType>

## Constraints

- is_tray 与 is_conduit 互斥，不可同时为 true
- is_conduit 为 true 时，conduit_type 必须有值
