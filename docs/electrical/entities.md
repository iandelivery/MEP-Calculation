## PDB

- Power Distribution Box DC (直流配电箱)
  - Emergency DC Power Supply (直流应急电源)
- Power Distribution Box AC (交流配电箱)
  - AL(Lighting Panel) (AL-照明配电箱)
  - AP(Power Supply) (AP-动力配电箱)
  - APE(Emergency Power Supply) (APE-应急动力配电箱)
  - ALP(Lighting and Power Panel) (ALP-照明动力配电箱)
  - Multi-Purpose Power Supply (多用途电源)
  - Power Meter Panel (电表箱)
- Dual Power Distribution Box (双电源配电箱)
- Control Box (控制箱)
  - DT(Elevator) (DT-电梯)
  - XDT(Fire Elevator) (XDT-消防电梯)
  - XFB(Fire Pump) (XFB-消防泵)
  - FJ(Fire Alarm) (FJ-火灾报警)
  - SHB(Water Supply Pump) (SHB-生活给水泵)
  - RSa(Fire Shutter A) (RSa-防火卷帘A)
  - RSb(Fire Shutter B) (RSb-防火卷帘B)
  - DY(Power Supply) (DY-电源)

### PDB Properties

- parent_panel_id
- backup_parent_panel_id
- upstream_circuit_id
- upstream_backup_circuit_id
- downstream_circuit_ids
- supply_mode
  - single
  - dual
- is_manual_override
- pe_manual
- kx_manual
- cosphi_manual
- pe_calculated
- cosphi_calculated
- voltage
- phase
  - one
  - three
- phase_distribution_mode
  - manual
  - auto
- rating
- surge_protector
- type

## Electrical Fixture

- Lighting
- Socket
- ChargingPoint
- Motor
- Shutter
- EmergencyLighting
- OutdoorLighting
- Spare
- AreaBased

### Electrical Fixture Properties

- type
- kx
- pe
- load_classification
- is_fire
- upstream_circuit_id
