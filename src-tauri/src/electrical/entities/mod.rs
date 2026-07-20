pub mod cable_tray_type;
pub mod circuit;
pub mod conduit_type;
pub mod electrical_fixture;
pub mod load_classification;
pub mod panel;
pub mod transformer;
pub mod wire_type;

pub use cable_tray_type::CableTrayType;
pub use circuit::Circuit;
pub use conduit_type::ConduitType;
pub use electrical_fixture::ElectricalFixture;
pub use load_classification::LoadClassification;
pub use panel::Panel;
pub use transformer::Transformer;
pub use wire_type::WireType;

/// Common interface for all nodes in the electrical DAG.
///
/// [`Transformer`] (root), [`Panel`] (internal), and [`ElectricalFixture`]
/// (leaf) all implement this trait, allowing topology algorithms to treat
/// them uniformly.
///
/// # Persistence rules for derived fields
/// - `ElectricalFixture.load_classification_ids`: **persisted** (user-edited
///   source of truth).
/// - `Panel` / `Transformer` `load_classification_ids` and
///   `calculation_classification_id`: `#[serde(skip)]` — aggregated at
///   runtime from downstream fixtures.
/// - `ElectricalFixture.calculation_classification_id`: `#[serde(skip)]` —
///   derived from its own `load_classification_ids`.
pub trait ElectricalNode {
    /// The node's unique identifier (UUID).
    fn id(&self) -> &str;

    /// All load classification IDs associated with this node.
    /// - Fixture: user-edited, persisted
    /// - Panel / Transformer: aggregated from all downstream fixtures (deduplicated)
    fn load_classification_ids(&self) -> &[String];

    /// The derived calculation classification ID.
    /// - Fixture: equals its first `load_classification_id`
    /// - Panel / Transformer: derived from `load_classification_ids`, fire-grade takes priority
    fn calculation_classification_id(&self) -> &str;
}
