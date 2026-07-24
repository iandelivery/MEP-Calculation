use crate::electrical::enums::CircuitDestinationType;
use crate::electrical::project::Project;

use super::model::{NodeType, TreeNode};

/// Build a nested `TreeNode` forest from the flat `Project` arrays.
///
/// Each [`Transformer`](crate::electrical::entities::Transformer) becomes a
/// root node. Children are resolved by following
/// [`Circuit`](crate::electrical::entities::Circuit) edges:
/// - `destination_type == Pdb` → child is a `Panel` (recurse)
/// - `destination_type == Fixture` → child is a `Fixture` (leaf)
///
/// Circuit array order determines child display order.
pub fn build_tree(project: &Project) -> Vec<TreeNode> {
    project
        .transformers
        .iter()
        .map(|t| TreeNode {
            node_type: NodeType::Transformer,
            id: t.id.clone(),
            name: t.name.clone(),
            mark: Some(t.mark.clone()),
            children: build_children(&t.id, project),
        })
        .collect()
}

/// Recursively build children for the node identified by `parent_id`.
fn build_children(parent_id: &str, project: &Project) -> Vec<TreeNode> {
    let mut children = Vec::new();
    for circuit in &project.circuits {
        if circuit.source_panel_id != parent_id {
            continue;
        }
        for dest_id in &circuit.destination_ids {
            match circuit.destination_type {
                CircuitDestinationType::Pdb => {
                    if let Some(panel) = project.panels.iter().find(|p| &p.id == dest_id) {
                        children.push(TreeNode {
                            node_type: NodeType::Panel,
                            id: panel.id.clone(),
                            name: panel.name.clone(),
                            mark: Some(panel.mark.clone()),
                            children: build_children(&panel.id, project),
                        });
                    }
                }
                CircuitDestinationType::Fixture => {
                    if let Some(fixture) = project.fixtures.iter().find(|f| &f.id == dest_id) {
                        children.push(TreeNode {
                            node_type: NodeType::Fixture,
                            id: fixture.id.clone(),
                            name: fixture.name.clone(),
                            mark: None,
                            children: Vec::new(),
                        });
                    }
                }
            }
        }
    }
    children
}
