use std::fs;
use std::path::Path;

use super::dag::validate_dag;
use super::error::ProjectError;
use super::model::{Project, SUPPORTED_SCHEMA_VERSION};

/// Open and validate a project file.
///
/// Reads the file at `path`, deserializes it into a [`Project`] with
/// `serde_json::from_str`, verifies the schema version, then runs
/// [`validate_dag`] to ensure the panel graph is acyclic.
///
/// # Errors
/// - [`ProjectError::Io`] if the file cannot be read.
/// - [`ProjectError::Parse`] if the content is not valid JSON for a [`Project`].
/// - [`ProjectError::UnsupportedSchemaVersion`] if the schema version differs.
/// - [`ProjectError::CycleDetected`] if the panel graph contains a cycle.
pub fn open(path: impl AsRef<Path>) -> Result<Project, ProjectError> {
    let path_ref = path.as_ref();
    let contents = fs::read_to_string(path_ref).map_err(|e| {
        ProjectError::Io(format!("failed to read {}: {}", path_ref.display(), e))
    })?;
    let proj: Project =
        serde_json::from_str(&contents).map_err(|e| ProjectError::Parse(format!("{}", e)))?;
    if proj.schema_version != SUPPORTED_SCHEMA_VERSION {
        return Err(ProjectError::UnsupportedSchemaVersion {
            found: proj.schema_version,
            supported: SUPPORTED_SCHEMA_VERSION.to_string(),
        });
    }
    validate_dag(&proj)?;
    Ok(proj)
}

/// Serialize and write a project to `path` as pretty-printed JSON.
///
/// # Errors
/// Returns [`ProjectError::Parse`] if serialization fails and
/// [`ProjectError::Io`] if the file cannot be written.
pub fn save(proj: &Project, path: impl AsRef<Path>) -> Result<(), ProjectError> {
    let path_ref = path.as_ref();
    let json = serde_json::to_string_pretty(proj)
        .map_err(|e| ProjectError::Parse(format!("failed to serialize project: {}", e)))?;
    fs::write(path_ref, json).map_err(|e| {
        ProjectError::Io(format!("failed to write {}: {}", path_ref.display(), e))
    })
}

/// Alias for [`save`]; writes the project to a (potentially new) path.
pub fn save_as(proj: &Project, path: impl AsRef<Path>) -> Result<(), ProjectError> {
    save(proj, path)
}

/// No-op marker. In-memory project state is owned by the caller, so there
/// is nothing to release here. Provided for API symmetry with future
/// resource-backed stores.
pub fn close() {}
