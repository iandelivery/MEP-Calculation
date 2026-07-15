# Circuit (DAG Edge)

- id: String (UUID)
- name: String
- code: String
- source_panel_id: String
- destination_id: String
- destination_type: CircuitDestinationType
- cable-connection_type: CableConnectionType
- sld_circuit_type: SldCircuitType
- load_calc_type: LoadCalculationType
- pole_count: PoleCount
  - P1（单极，占 1 slot）
  - P2（双极，占 2 slots）
  - P3（三极，占 3 slots）
  - P4（四极，占 4 slots）
- start_slot_index: Option<u32>（在 source_panel 中的起始 slot 序号，None = 未分配）
- wiring_spec: WiringSpec
- breaker_spec: BreakerSpec

## Derived

- end_slot_index ← start_slot_index + pole_count - 1
- assigned_phase ← Panel.slots[start_slot_index].phase（接在哪一相上）

## Constraints

- start_slot_index 有值时，对应的 slot 段 [start_slot_index, end_slot_index] 内不可有其他 Circuit 占据
- 单相 Circuit: pole_count = P1 或 P2，接在 A 相（单相箱）或任意相（三相箱手动指定）
- 三相 Circuit: pole_count = P3 或 P4，跨 A-B-C 三相

## Notes

Circuit is the DAG edge connecting two nodes (Panel → Panel or Panel → Fixture).
Connection fields (`parent_panel_id`, `upstream_circuit_id` etc.) on Panel/Fixture are derived from this edge, not stored.

## Revit API Mapping

| 本模型 | Revit API | 备注 |
|---|---|---|
| pole_count | 间接推导，从断路器极数 | Revit 无直接属性 |
| start_slot_index | ElectricalSystem.StartSlot | |
| end_slot_index | ElectricalSystem.EndSlot | |
