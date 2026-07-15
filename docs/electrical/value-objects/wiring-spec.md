# WiringSpec

回路导体与敷设方式值对象，对应 Revit 中 Wire + Conduit/CableTray 的物理路由信息。

- wire_type_id: String（引用 WireType）
- wiring_type: WiringType
- raceway_type: RacewayType
- conduit_type_id: Option<String>（引用 ConduitType）
- cable_tray_type_id: Option<String>（引用 CableTrayType）
- installation_type_1: WiringInstallationType
- installation_type_2: Option<WiringInstallationType>
