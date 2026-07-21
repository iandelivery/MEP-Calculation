# ElectricalFixture (DAG Leaf Node)

- id: String (UUID)
- name: String
- category: FixtureType
- load_classification_id: String
- load_classification_ids: Vec<String> (persisted: user-edited classification IDs for this fixture)
- load_calc: FixtureLoad

## Derived Fields (not stored)

- calculation_classification_id ← equals `load_classification_id`

> `calculation_classification_id` is `#[serde(skip)]` — retained in memory but never serialized.

## ElectricalNode Trait

ElectricalFixture implements the `ElectricalNode` trait, providing:
- `id() -> &str`
- `load_classification_ids() -> &[String]`
- `calculation_classification_id() -> &str`

This trait unifies Transformer (root), Panel (internal), and ElectricalFixture (leaf) for topology algorithms.

## Load Nature Constraints by Category

| Category | Allowed LoadNature | Notes |
|---|---|---|
| Lighting | Common, Fire | E-照明 / E-照明-消防 |
| Socket | Common, Fire | E-插座 / E-插座-消防 |
| Motor | Common, Fire | E-动力 / E-动力-消防-耐火 |
| Shutter | Fire | 防火卷帘，始终消防 |
| EmergencyLighting | Fire | 应急照明，始终消防 |
| ChargingPoint | Common | 充电桩无消防变体 |
| OutdoorLighting | Common | 室外照明无消防变体 |
| Spare | Common | 备用回路 |
