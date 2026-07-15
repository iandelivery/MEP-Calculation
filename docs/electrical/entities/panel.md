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

## Derived Fields (not stored, computed from Circuit edges)

- parent_panel_id ← Circuit where `destination_id = self.id AND destination_type = PDB` → `source_panel_id`
- backup_parent_panel_id ← second Circuit (for Dual supply mode)
- upstream_circuit_id ← Circuit where `destination_id = self.id` (primary)
- upstream_backup_circuit_id ← Circuit where `destination_id = self.id` (backup, Dual only)
- downstream_circuit_ids ← all Circuits where `source_panel_id = self.id`
- load_grade ← derived from downstream fixtures' `load_nature` + `supply_mode`
  - Common（常规）
  - Fire（消防）
  - Secure（确保）
