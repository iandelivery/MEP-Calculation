## Description

## Type of Change
- [ ] `feat`: A new feature for the application
- [ ] `fix`: A bug fix (UI glitch, calculation error, panic)
- [ ] `refactor`: A code change that neither fixes a bug nor adds a feature
- [ ] `chore`: Updating build tasks, package dependencies, or tool configurations
- [ ] `docs`: Documentation changes only

## Scope of Changes
- **Frontend (`src/`)**: - **Backend (`src-tauri/`)**: - **IPC / Data Bridges**: ---

## Local Testing & Verification Guide
> **Mandatory**: As a standalone desktop app, this PR **MUST** be pulled and tested locally before approval. 

### 1. Verification Steps
1. Run `pnpm install` and launch the app via `pnpm tauri dev`.
2. 
3. 

### 2. Expected Results & Performance Indicators
- **UI Responsiveness**: The frontend UI remains fluid (**60 FPS**, non-blocking) during heavy electrical/geometric computations.
- **Backend Performance**: Rust calculation completes within reasonable execution time (check terminal benchmark logs).
- **Data Persistence**: Saving and loading local project files (`.json`) work perfectly with no data loss.

---

## Self-Review Checklist
*Before requesting a review, please ensure you have checked all the following:*

- [ ] **IPC Command Alignment**: Tauri `invoke` names and argument keys match the Rust commands exactly (Case-sensitive).
- [ ] **Serialization & Macro**: All Rust structs transferred across the bridge are decorated with `#[serde(rename_all = "camelCase")]`.
- [ ] **Backward Compatibility**: Verified that the new code does not break the parsing of older `.json` saved project files.
- [ ] **Lockfile Protection**: Checked `git status` to ensure `package-lock.json` or `Cargo.lock` hasn't been accidentally polluted or altered by AI agents.
- [ ] **Error Handling**: Edge cases (e.g., negative loads, self-intersecting polygons) return graceful `Result::Err` rather than causing a Rust `panic!`.