pub mod breaker_spec;
pub mod cable_tray_type;
pub mod circuit;
pub mod conduit_type;
pub mod electrical_fixture;
pub mod load_classification;
pub mod panel;
pub mod wire_type;

pub use breaker_spec::BreakerSpec;
pub use cable_tray_type::CableTrayType;
pub use circuit::Circuit;
pub use conduit_type::ConduitType;
pub use electrical_fixture::ElectricalFixture;
pub use load_classification::LoadClassification;
pub use panel::Panel;
pub use wire_type::WireType;

use serde::{Deserialize, Serialize};

/// DAG node wrapper type, for topology operations.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "nodeType", rename_all = "camelCase")]
pub enum ElectricalNode {
    Panel(Panel),
    Fixture(ElectricalFixture),
}
