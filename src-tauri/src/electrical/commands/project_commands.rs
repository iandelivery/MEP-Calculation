use tauri::State;

use crate::electrical::project::{self, Project};

use super::state::AppState;

/// Create a new empty project, replacing any currently open one.
#[tauri::command]
pub fn new_project(state: State<'_, AppState>) -> Result<(), String> {
    *state.project.lock().unwrap() = Some(Project::new());
    Ok(())
}

/// Open a project from disk, replacing the currently open one.
#[tauri::command]
pub fn open_project(state: State<'_, AppState>, path: String) -> Result<(), String> {
    let proj = project::open(&path).map_err(|e| e.to_string())?;
    *state.project.lock().unwrap() = Some(proj);
    Ok(())
}

/// Save the currently open project to `path` (in place).
#[tauri::command]
pub fn save_project(state: State<'_, AppState>, path: String) -> Result<(), String> {
    let guard = state.project.lock().unwrap();
    let proj = guard
        .as_ref()
        .ok_or_else(|| "no project open".to_string())?;
    project::save(proj, &path).map_err(|e| e.to_string())
}

/// Save the currently open project to a (potentially new) path.
#[tauri::command]
pub fn save_project_as(state: State<'_, AppState>, path: String) -> Result<(), String> {
    let guard = state.project.lock().unwrap();
    let proj = guard
        .as_ref()
        .ok_or_else(|| "no project open".to_string())?;
    project::save_as(proj, &path).map_err(|e| e.to_string())
}

/// Close the current project, dropping the in-memory copy.
#[tauri::command]
pub fn close_project(state: State<'_, AppState>) -> Result<(), String> {
    *state.project.lock().unwrap() = None;
    Ok(())
}

/// Return a clone of the currently open project, or `null` if none is open.
#[tauri::command]
pub fn get_project(state: State<'_, AppState>) -> Result<Option<Project>, String> {
    Ok(state.project.lock().unwrap().clone())
}
