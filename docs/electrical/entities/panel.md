# Panel (DAG Node)

- id: String (UUID)
- name: String
- mark: String
- type: PanelType
- supply_mode: PanelSupplyMode
- is_manual_override: bool
- load_calc: LoadCalculation
- phase_info: PhaseInfo
- rating: Rating
- surge_protector: SurgeProtector
- slots: Vec<PanelSlot> (list of circuit slots)
- max_slot_count: u32 (maximum number of circuit slots, e.g., 12, 24, 36)
- repeat_count: u32 (repeat count, used for standard floors)

## Derived Fields (not stored, computed from Circuit edges)

- parent_panel_id ← Circuit where `destination_id = self.id AND destination_type = PDB` → `source_panel_id`
- backup_parent_panel_id ← second Circuit (for Dual supply mode)
- upstream_circuit_id ← Circuit where `destination_id = self.id` (primary)
- upstream_backup_circuit_id ← Circuit where `destination_id = self.id` (backup, Dual only)
- downstream_circuit_ids ← all Circuits where `source_panel_id = self.id`
- load_classification_ids ← aggregated from all downstream fixtures' `load_classification_id` (deduplicated)
- calculation_classification_id ← derived from `load_classification_ids`; fire-grade takes priority (see `resolve_calc_load_class`)
- load_grade ← derived from downstream fixtures' `load_nature` + `supply_mode`
  - Common
  - Fire
  - Secure

> `load_classification_ids` and `calculation_classification_id` are `#[serde(skip)]` — retained in memory but never serialized.

## ElectricalNode Trait

Panel implements the `ElectricalNode` trait, providing:
- `id() -> &str`
- `load_classification_ids() -> &[String]`
- `calculation_classification_id() -> &str`

This trait unifies Transformer (root), Panel (internal), and ElectricalFixture (leaf) for topology algorithms.

## Three-Phase Load Balance (derived from slots)

- load_a ← Σ Circuit.sj WHERE slot.phase = A
- load_b ← Σ Circuit.sj WHERE slot.phase = B
- load_c ← Σ Circuit.sj WHERE slot.phase = C
- imbalance_ratio ← (max - min) / avg  （依据 JGJ 16 §3.1.7，不宜 > 15%）

## Revit API Mapping

| 本模型 | Revit API | 备注 |
|---|---|---|
| max_slot_count | ElectricalEquipment.MaxNumberOfCircuits | 仅 switchboard |
| slots[].circuit_id | ElectricalSystem.StartSlot / EndSlot | 每个 Circuit 占据一段连续 slot |
| slots[].phase | PanelConfiguration + slot index 推导 | 三相 A-B-C 循环 |
