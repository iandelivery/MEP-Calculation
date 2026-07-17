use serde::{Deserialize, Serialize};

use crate::electrical::enums::{
    CableConnectionType, CircuitDestinationType, LoadCalculationType, SldCircuitType,
};
use crate::electrical::value_objects::{BreakerSpec, WiringSpec};

/// 回路（DAG 边）
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Circuit {
    /// UUID
    pub id: String,
    pub name: String,
    /// 回路编号（如 1W1、2W2）
    pub code: String,
    /// 源配电箱 ID
    pub source_panel_id: String,
    /// 目标节点 ID 列表（一个回路可供多个同类设备）
    pub destination_ids: Vec<String>,
    pub destination_type: CircuitDestinationType,
    pub cable_connection_type: CableConnectionType,
    pub sld_circuit_type: SldCircuitType,
    pub load_calc_type: LoadCalculationType,
    /// 在 source_panel 中的起始 slot 序号，None = 未分配
    pub start_slot_index: Option<u32>,
    pub wiring_spec: WiringSpec,
    pub breaker_spec: BreakerSpec,
}
