/// Common interface for nodes in the electrical DAG that carry load
/// classification metadata.
///
/// [`Panel`] (internal) and [`ElectricalFixture`](super::ElectricalFixture)
/// (leaf) implement this trait, allowing topology algorithms to treat
/// them uniformly when resolving calculation-time classifications.
///
/// [`Transformer`](super::Transformer) (root) does **not** implement this
/// trait — it does not carry classification metadata.
///
/// # Persistence rules for derived fields
/// - `ElectricalFixture.load_classification_ids`: **persisted** (user-edited
///   source of truth).
/// - `Panel.load_classification_ids` and `Panel.calculation_classification_id`:
///   `#[serde(skip)]` — aggregated at runtime from downstream fixtures.
/// - `ElectricalFixture.calculation_classification_id`: `#[serde(skip)]` —
///   derived from its own `load_classification_ids`.
pub trait ElectricalNode {
    /// The node's unique identifier (UUID).
    fn id(&self) -> &str;

    /// All load classification IDs associated with this node.
    /// - Fixture: user-edited, persisted
    /// - Panel: aggregated from all downstream fixtures (deduplicated)
    fn load_classification_ids(&self) -> &[String];

    /// The derived calculation classification ID.
    /// - Fixture: equals its first `load_classification_id`
    /// - Panel: derived from `load_classification_ids`, fire-grade takes priority
    fn calculation_classification_id(&self) -> &str;
}
