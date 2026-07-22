/// Errors raised by tree CRUD operations.
#[derive(Debug, thiserror::Error)]
pub enum TreeError {
    #[error("node not found: {0}")]
    NodeNotFound(String),
    #[error("parent node not found: {0}")]
    ParentNotFound(String),
    #[error("transformer cannot have a parent")]
    TransformerCannotHaveParent,
    #[error("fixture can only be attached to a panel")]
    FixtureParentMustBePanel,
    #[error("node type mismatch: expected {expected}, found {found}")]
    TypeMismatch { expected: String, found: String },
    #[error("cycle detected when moving node {0}")]
    CycleDetected(String),
    #[error("reorder list does not match existing children")]
    ReorderMismatch,
    #[error("DAG validation failed: {0}")]
    DagValidation(String),
}
