# Circuit (DAG Edge)

- id: String (UUID)
- name: String
- code: String
- source_panel_id: String
- destination_ids: Vec<String>
- destination_type: CircuitDestinationType
- cable-connection_type: CableConnectionType
- sld_circuit_type: SldCircuitType
- load_calc_type: LoadCalculationType
- start_slot_index: Option<u32>（在 source_panel 中的起始 slot 序号，None = 未分配）
- wiring_spec: WiringSpec
- breaker_spec: BreakerSpec

## Derived (from downstream fixtures)

- is_three_phase ← any downstream fixture has `phase = Three`
- needs_neutral ← derived from fixture types (lighting/socket → true, pure motor → false)
- pole_count ← if is_three_phase then (needs_neutral ? P4 : P3) else (needs_neutral ? P2 : P1)
- end_slot_index ← start_slot_index + pole_count - 1
- assigned_phase ← PanelSlot.phase at start_slot_index（单相回路的相别，三相回路跨 A-B-C）

## Constraints

- 同一回路不可混接单相与三相 fixtures
- start_slot_index 有值时，slot 段 [start_slot_index, end_slot_index] 不可与同 Panel 其他 Circuit 重叠
- 三相 Circuit (P3/P4) 的 start_slot_index 必须是 3n+1（即对齐到 A 相开头）

## Notes

Circuit is the DAG edge connecting two nodes (Panel → Panel or Panel → Fixture).
Connection fields (`parent_panel_id`, `upstream_circuit_id` etc.) on Panel/Fixture are derived from this edge, not stored.

## Revit API Mapping

| 本模型 | Revit API | 备注 |
|---|---|---|
| pole_count | 间接推导，从下游 fixtures + needs_neutral | Revit 无直接属性 |
| start_slot_index | ElectricalSystem.StartSlot | |
| end_slot_index | ElectricalSystem.EndSlot | |
| assigned_phase | ElectricalSystem.ApparentLoadPhaseA/B/c | 取非零相 |
