# ElectricalFixture (DAG Leaf Node)

- id: String (UUID)
- name: String
- category: FixtureType
- load_classification_id: String
- load_calc: FixtureLoad
- calculation_classification_id: String (Id of LoadClassification)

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
