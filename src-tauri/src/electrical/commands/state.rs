use std::sync::Mutex;

use crate::electrical::project::Project;

/// In-memory application state.
///
/// The frontend manages one open project at a time. The project is held behind
/// a `Mutex<Option<Project>>`; a poisoned mutex indicates a panic elsewhere,
/// so `unwrap` on the lock is acceptable here.
pub struct AppState {
    pub project: Mutex<Option<Project>>,
}

/// Build a fresh [`AppState`] with no project loaded. The orchestrator calls
/// this in `run()` to seed Tauri's managed state via `.manage(default_state())`.
pub fn default_state() -> AppState {
    AppState {
        project: Mutex::new(None),
    }
}
