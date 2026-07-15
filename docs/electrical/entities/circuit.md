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
- wiring_spec: WiringSpec
- breaker_spec: BreakerSpec

## Notes

Circuit is the DAG edge connecting two nodes (Panel → Panel or Panel → Fixture).
Connection fields (`parent_panel_id`, `upstream_circuit_id` etc.) on Panel/Fixture are derived from this edge, not stored.
