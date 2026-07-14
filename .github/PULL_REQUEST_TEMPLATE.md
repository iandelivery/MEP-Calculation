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
- [ ] **IPC Command Alignment**: Tauri `invoke` names and argument key names are **strictly identical** (case-sensitive) to the Rust command definitions.
- [ ] **Serialization Naming**: All structs passing through the IPC boundary use `#[serde(rename_all = "camelCase")]`. Unit enums and structured enums select tagging strategies according to the §2 specification.
- [ ] **Type Code Generation**: If any cross-IPC types were modified, `pnpm generate-types` has been run and the generated `.ts` files have been committed.
- [ ] **DAG Integrity**: If topology-related types were modified, they must pass cycle detection after deserialization; DAG serialization complies with the §4 specification.
- [ ] **Backward Compatibility**: New enum variants are appended to the end—do not rename or delete existing variants. Any changes to the persistence file's `schemaVersion` must be accompanied by a migration function.
- [ ] **Lockfile Protection**: Run `git status` to confirm that `package-lock.json` and `Cargo.lock` have not been accidentally modified by the AI agent.
- [ ] **Error Handling**: Boundary cases (such as negative loads, self-intersecting polygons, or cyclic references) must return `Result::Err`. The use of `panic!` is strictly prohibited.
- [ ] **Standards Citation**: Any newly added or modified calculation formulas and coefficient tables must cite the corresponding national standard (GB) clauses in the code comments.