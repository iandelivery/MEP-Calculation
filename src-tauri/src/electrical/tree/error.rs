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
    #[error("reference data not found: {0}")]
    RefNotFound(String),
    #[error("cannot modify system-defined reference data: {0}")]
    SystemDefinedProtected(String),
    #[error("cannot delete: reference data is in use by {ref_count} entities")]
    RefInUse { ref_count: usize },
    #[error("circuit not found: {0}")]
    CircuitNotFound(String),
    #[error("slot {slot_index} is already assigned to circuit {existing_circuit_id}")]
    SlotAlreadyAssigned { slot_index: u32, existing_circuit_id: String },
    #[error("slot index {index} out of range (max {max})")]
    SlotIndexOutOfRange { index: u32, max: u32 },
    #[error("cannot clone a transformer (root node)")]
    CannotCloneTransformer,
}
