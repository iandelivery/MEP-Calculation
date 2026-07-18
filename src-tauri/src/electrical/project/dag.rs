use std::collections::{HashMap, HashSet, VecDeque};

use super::error::ProjectError;
use super::model::Project;
use crate::electrical::enums::CircuitDestinationType;

/// Validate that the panel-to-panel circuit graph is a DAG.
///
/// Adjacency is built only among [`Panel`](crate::electrical::entities::Panel)
/// nodes: each [`Circuit`](crate::electrical::entities::Circuit) whose
/// `destination_type` is [`CircuitDestinationType::Pdb`] contributes a
/// directed edge `source_panel_id -> dest_id` for every destination id that
/// resolves to a known panel. Fixture-destination circuits are leaf edges
/// and are ignored. A topological sort (Kahn's algorithm by in-degree) is
/// then run; if any panel node remains unprocessed, a cycle exists.
///
/// # Errors
/// Returns [`ProjectError::CycleDetected`] listing the panels that could not
/// be topologically ordered. Never panics.
pub fn validate_dag(proj: &Project) -> Result<(), ProjectError> {
    // Panel ids are the only nodes in the graph. A HashSet deduplicates in
    // case the document contains repeated ids.
    let panel_ids: HashSet<&str> = proj.panels.iter().map(|p| p.id.as_str()).collect();

    // adjacency: source -> set of destinations. in_degree: node -> incoming
    // edge count. Both are seeded with every panel so isolated panels are
    // still counted as nodes.
    let mut adjacency: HashMap<&str, HashSet<&str>> = HashMap::new();
    let mut in_degree: HashMap<&str, usize> = HashMap::new();
    for &pid in panel_ids.iter() {
        adjacency.entry(pid).or_default();
        in_degree.entry(pid).or_insert(0);
    }

    for circuit in &proj.circuits {
        if circuit.destination_type != CircuitDestinationType::Pdb {
            continue;
        }
        let src = circuit.source_panel_id.as_str();
        if !panel_ids.contains(src) {
            // Dangling source reference — not a panel-to-panel edge.
            continue;
        }
        for dest_id in &circuit.destination_ids {
            let dest = dest_id.as_str();
            if !panel_ids.contains(dest) {
                continue;
            }
            // Skip duplicate edges so in-degrees stay accurate when several
            // circuits link the same pair of panels.
            if adjacency.get(src).is_some_and(|set| set.contains(dest)) {
                continue;
            }
            adjacency
                .entry(src)
                .or_default()
                .insert(dest);
            *in_degree.entry(dest).or_insert(0) += 1;
        }
    }

    // Kahn's algorithm: repeatedly emit zero-in-degree nodes and decrement
    // their neighbors. Any node never emitted is part of (or downstream of)
    // a cycle.
    let mut queue: VecDeque<&str> = in_degree
        .iter()
        .filter(|(_, &deg)| deg == 0)
        .map(|(&k, _)| k)
        .collect();
    let mut visited: usize = 0;
    while let Some(node) = queue.pop_front() {
        visited += 1;
        if let Some(neighbors) = adjacency.get(node) {
            for &neighbor in neighbors {
                if let Some(deg) = in_degree.get_mut(neighbor) {
                    *deg -= 1;
                    if *deg == 0 {
                        queue.push_back(neighbor);
                    }
                }
            }
        }
    }

    if visited != panel_ids.len() {
        let mut cyclic: Vec<&str> = in_degree
            .iter()
            .filter(|(_, &deg)| deg > 0)
            .map(|(&k, _)| k)
            .collect();
        cyclic.sort_unstable();
        let message = if cyclic.is_empty() {
            "unable to topologically order all panels".to_string()
        } else {
            format!("panels involved: [{}]", cyclic.join(", "))
        };
        return Err(ProjectError::CycleDetected(message));
    }

    Ok(())
}
