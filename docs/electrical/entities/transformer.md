# Transformer (DAG Root Node)

- id: String (UUID)
- name: String
- mark: String (e.g. T1, T2)
- load_calc: LoadCalculation
- phase_info: PhaseInfo
- rating: Rating

## Derived Fields (not stored)

- load_classification_ids ← aggregated from all downstream fixtures' `load_classification_id` (deduplicated)
- calculation_classification_id ← derived from `load_classification_ids`; fire-grade takes priority

> Both fields are `#[serde(skip)]` — retained in memory but never serialized.

## ElectricalNode Trait

Transformer implements the `ElectricalNode` trait, providing:
- `id() -> &str`
- `load_classification_ids() -> &[String]`
- `calculation_classification_id() -> &str`

This trait unifies Transformer (root), Panel (internal), and ElectricalFixture (leaf) for topology algorithms.
