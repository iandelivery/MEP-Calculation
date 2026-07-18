/// Errors raised by the project persistence layer.
#[derive(Debug, thiserror::Error)]
pub enum ProjectError {
    /// Filesystem I/O failure; carries the path or a descriptive message.
    #[error("project I/O error: {0}")]
    Io(String),
    /// JSON (de)serialization failure; carries the underlying message.
    #[error("project parse error: {0}")]
    Parse(String),
    /// Project schema version does not match what this build supports.
    #[error("unsupported schema version: found {found}, supported {supported}")]
    UnsupportedSchemaVersion {
        found: String,
        supported: String,
    },
    /// The panel-to-panel circuit graph contains a cycle.
    /// Lists the panel ids that could not be topologically ordered.
    #[error("cycle detected in panel graph: {0}")]
    CycleDetected(String),
}
