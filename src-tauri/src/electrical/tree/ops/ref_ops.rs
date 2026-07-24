//! Reference data CRUD operations.

use crate::electrical::entities::{
    CableTrayType, ConduitType, LoadClassification, WireType,
};
use crate::electrical::enums::LoadGrade;
use crate::electrical::project::Project;

use super::helpers::new_id;
use crate::electrical::tree::model::{CreateRefRequest, PatchRef, RefType};
use crate::electrical::tree::error::TreeError;

/// Determine which reference data collection contains `ref_id`.
pub fn get_ref_type(project: &Project, ref_id: &str) -> Option<RefType> {
    if project.load_classifications.iter().any(|r| r.id == ref_id) {
        Some(RefType::LoadClassification)
    } else if project.wire_types.iter().any(|r| r.id == ref_id) {
        Some(RefType::WireType)
    } else if project.conduit_types.iter().any(|r| r.id == ref_id) {
        Some(RefType::ConduitType)
    } else if project.cable_tray_types.iter().any(|r| r.id == ref_id) {
        Some(RefType::CableTrayType)
    } else {
        None
    }
}

/// Create a new reference data entry. Returns the new ID.
pub fn create_ref(project: &mut Project, req: CreateRefRequest) -> Result<String, TreeError> {
    let id = new_id();
    match req.ref_type {
        RefType::LoadClassification => {
            project.load_classifications.push(LoadClassification {
                id: id.clone(),
                name: req.name,
                load_grade: req.load_grade.unwrap_or(LoadGrade::Common),
                is_system_defined: false,
                user_assignable: true,
            });
        }
        RefType::WireType => {
            project.wire_types.push(WireType {
                id: id.clone(),
                name: req.name,
                insulation: req.insulation.unwrap_or_default(),
                is_system_defined: false,
                wire_size_calculation: req.wire_size_calculation.unwrap_or_default(),
            });
        }
        RefType::ConduitType => {
            project.conduit_types.push(ConduitType {
                id: id.clone(),
                name: req.name,
                is_system_defined: false,
            });
        }
        RefType::CableTrayType => {
            project.cable_tray_types.push(CableTrayType {
                id: id.clone(),
                name: req.name,
                is_system_defined: false,
            });
        }
    }
    Ok(id)
}

/// Update a reference data entry. System-defined entries' core fields
/// cannot be modified.
pub fn update_ref(
    project: &mut Project,
    ref_id: &str,
    patch: PatchRef,
) -> Result<(), TreeError> {
    match patch {
        PatchRef::LoadClassification { name, load_grade, user_assignable } => {
            let lc = project.load_classifications
                .iter_mut()
                .find(|r| r.id == ref_id)
                .ok_or_else(|| TreeError::RefNotFound(ref_id.to_string()))?;
            if lc.is_system_defined {
                if name.is_some() || load_grade.is_some() {
                    return Err(TreeError::SystemDefinedProtected(ref_id.to_string()));
                }
            }
            if let Some(v) = name { lc.name = v; }
            if let Some(v) = load_grade { lc.load_grade = v; }
            if let Some(v) = user_assignable { lc.user_assignable = v; }
        }
        PatchRef::WireType { name, insulation, wire_size_calculation } => {
            let wt = project.wire_types
                .iter_mut()
                .find(|r| r.id == ref_id)
                .ok_or_else(|| TreeError::RefNotFound(ref_id.to_string()))?;
            if wt.is_system_defined {
                if name.is_some() || insulation.is_some() || wire_size_calculation.is_some() {
                    return Err(TreeError::SystemDefinedProtected(ref_id.to_string()));
                }
            }
            if let Some(v) = name { wt.name = v; }
            if let Some(v) = insulation { wt.insulation = v; }
            if let Some(v) = wire_size_calculation { wt.wire_size_calculation = v; }
        }
        PatchRef::ConduitType { name } => {
            let ct = project.conduit_types
                .iter_mut()
                .find(|r| r.id == ref_id)
                .ok_or_else(|| TreeError::RefNotFound(ref_id.to_string()))?;
            if ct.is_system_defined && name.is_some() {
                return Err(TreeError::SystemDefinedProtected(ref_id.to_string()));
            }
            if let Some(v) = name { ct.name = v; }
        }
        PatchRef::CableTrayType { name } => {
            let ct = project.cable_tray_types
                .iter_mut()
                .find(|r| r.id == ref_id)
                .ok_or_else(|| TreeError::RefNotFound(ref_id.to_string()))?;
            if ct.is_system_defined && name.is_some() {
                return Err(TreeError::SystemDefinedProtected(ref_id.to_string()));
            }
            if let Some(v) = name { ct.name = v; }
        }
    }
    Ok(())
}

/// Delete a reference data entry. System-defined entries cannot be deleted.
/// Entries referenced by fixtures/circuits cannot be deleted.
pub fn delete_ref(project: &mut Project, ref_id: &str) -> Result<(), TreeError> {
    let ref_type = get_ref_type(project, ref_id)
        .ok_or_else(|| TreeError::RefNotFound(ref_id.to_string()))?;

    let is_system = match ref_type {
        RefType::LoadClassification => {
            project.load_classifications.iter().find(|r| r.id == ref_id).map(|r| r.is_system_defined).unwrap_or(false)
        }
        RefType::WireType => {
            project.wire_types.iter().find(|r| r.id == ref_id).map(|r| r.is_system_defined).unwrap_or(false)
        }
        RefType::ConduitType => {
            project.conduit_types.iter().find(|r| r.id == ref_id).map(|r| r.is_system_defined).unwrap_or(false)
        }
        RefType::CableTrayType => {
            project.cable_tray_types.iter().find(|r| r.id == ref_id).map(|r| r.is_system_defined).unwrap_or(false)
        }
    };
    if is_system {
        return Err(TreeError::SystemDefinedProtected(ref_id.to_string()));
    }

    let ref_count = count_ref_usage(project, ref_id, ref_type);
    if ref_count > 0 {
        return Err(TreeError::RefInUse { ref_count });
    }

    match ref_type {
        RefType::LoadClassification => {
            project.load_classifications.retain(|r| r.id != ref_id);
        }
        RefType::WireType => {
            project.wire_types.retain(|r| r.id != ref_id);
        }
        RefType::ConduitType => {
            project.conduit_types.retain(|r| r.id != ref_id);
        }
        RefType::CableTrayType => {
            project.cable_tray_types.retain(|r| r.id != ref_id);
        }
    }
    Ok(())
}

/// Count how many entities reference `ref_id`.
pub(crate) fn count_ref_usage(project: &Project, ref_id: &str, ref_type: RefType) -> usize {
    match ref_type {
        RefType::LoadClassification => {
            project.fixtures.iter()
                .filter(|f| f.load_classification_id == ref_id || f.load_classification_ids.contains(&ref_id.to_string()))
                .count()
        }
        RefType::WireType => {
            project.circuits.iter()
                .filter(|c| c.wiring_spec.wire_type_id == ref_id)
                .count()
        }
        RefType::ConduitType => {
            project.circuits.iter()
                .filter(|c| c.wiring_spec.conduit_type_id.as_deref() == Some(ref_id))
                .count()
        }
        RefType::CableTrayType => {
            project.circuits.iter()
                .filter(|c| c.wiring_spec.cable_tray_type_id.as_deref() == Some(ref_id))
                .count()
        }
    }
}
