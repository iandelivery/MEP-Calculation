//! Batch delete operation.

use std::collections::HashSet;

use crate::electrical::project::{validate_dag, Project};

use super::crud::collect_descendants;
use super::helpers::node_exists;
use crate::electrical::tree::error::TreeError;

/// Batch-delete multiple nodes and all their descendants.
///
/// Non-existent ids are silently skipped. Returns the total number of
/// nodes removed (including cascade-deleted descendants).
///
/// Internally this performs a single BFS over all input ids to collect
/// the doomed set, then a single `retain` pass and a single DAG
/// validation — more efficient than calling `delete_node` per id.
pub fn batch_delete_nodes(project: &mut Project, node_ids: &[String]) -> Result<usize, TreeError> {
    let mut doomed: HashSet<String> = HashSet::new();
    for node_id in node_ids {
        if node_exists(project, node_id).is_none() {
            continue;
        }
        let descendants = collect_descendants(project, node_id);
        doomed.extend(descendants);
    }

    let deleted_count = doomed.len();
    if deleted_count == 0 {
        return Ok(0);
    }

    project.circuits.retain(|c| {
        !doomed.contains(&c.source_panel_id)
            && !c.destination_ids.iter().any(|d| doomed.contains(d))
    });
    project.transformers.retain(|t| !doomed.contains(&t.id));
    project.panels.retain(|p| !doomed.contains(&p.id));
    project.fixtures.retain(|f| !doomed.contains(&f.id));

    validate_dag(project).map_err(|e| TreeError::DagValidation(e.to_string()))?;
    Ok(deleted_count)
}
