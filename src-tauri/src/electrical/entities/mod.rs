pub mod cable_tray_type;
pub mod circuit;
pub mod conduit_type;
pub mod electrical_fixture;
pub mod load_classification;
pub mod panel;
pub mod wire_type;

pub use cable_tray_type::CableTrayType;
pub use circuit::Circuit;
pub use conduit_type::ConduitType;
pub use electrical_fixture::ElectricalFixture;
pub use load_classification::LoadClassification;
pub use panel::Panel;
pub use wire_type::WireType;

/// Common interface for all nodes in the electrical DAG.
///
/// Both [`Panel`] and [`ElectricalFixture`] implement this trait, allowing
/// topology algorithms to treat them uniformly. The `load_classification_ids`
/// and `calculation_classification_id` values are derived at runtime from the
/// DAG topology and are not persisted (the entity fields use `#[serde(skip)]`).
pub trait ElectricalNode {
    /// The node's unique identifier (UUID).
    fn id(&self) -> &str;

    /// All load classification IDs associated with this node.
    /// - Fixture: its own `load_classification_id`
    /// - Panel: aggregated from all downstream fixtures (deduplicated)
    fn load_classification_ids(&self) -> &[String];

    /// The derived calculation classification ID.
    /// - Fixture: equals its `load_classification_id`
    /// - Panel: derived from `load_classification_ids`, fire-grade takes priority
    fn calculation_classification_id(&self) -> &str;
}
