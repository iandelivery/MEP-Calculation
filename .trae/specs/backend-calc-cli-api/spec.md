# Backend Calculation, Project Persistence, CLI & Tauri API Spec

## Why

The electrical entities, value objects, and enums are implemented in Rust, and the
`LoadCalculation`/`FixtureLoad` VOs already expose `pj/qj/sj/ij` primitives. However
there is no calculation engine to orchestrate them, no way to persist a project, and
no interface to exercise the backend. We need (1) a project file format with
save/open/save-as/close, (2) a stdin/stdout CLI for testing and future AI-agent
consumption, and (3) a Tauri command API for the frontend — all sharing one core
calculation library.

## What Changes

- **`tables/` module** — embed `rating.json` + `wire-size-calculation.json` at compile
  time via `include_str!` + `LazyLock`; add `build.rs` validation. Migrate
  `wire-size-calculation.json` to camelCase to align with team-standards §1.
- **`project/` module** — `Project` schema (`schemaVersion` + `loadClassifications` +
  `panels` + `fixtures` + `circuits`, all flat arrays) with `new`/`open`/`save`/
  `save_as`/`close`. On `open`: validate `schemaVersion`, run DAG cycle detection,
  return `Result::Err` on failure (no `panic!`).
- **`calc/` module** — `CalcLoadClassificationVo` + resolver implementing the scratch
  logic; panel load-calc aggregation; wire-size selection; rating selection.
- **`cli/` binary** — stdin/stdout ndjson protocol mirroring the API.
- **`commands/` module** — Tauri commands for the frontend.
- **`Cargo.toml` / `lib.rs`** — feature-gate `tauri` so the CLI bin stays lean; register
  new commands; add `tables`/`project`/`calc`/`commands` modules.

## Impact

- **Affected code**: `src-tauri/src/lib.rs`, `src-tauri/src/main.rs`, `src-tauri/build.rs`,
  `src-tauri/Cargo.toml`; new modules `tables/`, `project/`, `calc/`, `cli/`,
  `commands/`.
- **Affected data**: `docs/electrical/tables/wire-size-calculation.json` (camelCase
  migration — **BREAKING** for any existing consumer, none currently), `rating.json`
  (already camelCase).
- **Affected docs**: `lookup-table-core-architecture.md` (now realized), `team-standards.md`
  §4/§5 (DAG serialization + schemaVersion now implemented).

### Proposed module structure

```mermaid
classDiagram
    class Project {
        +String schemaVersion
        +Vec~LoadClassification~ loadClassifications
        +Vec~Panel~ panels
        +Vec~ElectricalFixture~ fixtures
        +Vec~Circuit~ circuits
    }
    class ProjectStore {
        <<module>>
        +new() Project
        +open(path) Result~Project~
        +save(proj, path) Result
        +save_as(proj, path) Result
        +close(proj) Result
        +validate_dag(proj) Result
    }
    class Tables {
        <<module>>
        +rating_lookup(current) Option~RatingEntry~
        +wire_size_lookup(mode, mcbRating) Option~WireSizeEntry~
    }
    class CalcEngine {
        <<module>>
        +resolve_calc_load_class(circuit, project) CalcLoadClassificationVo
        +calc_panel(panel_id, project) LoadCalculation
        +select_wire_size(circuit) WireSizeEntry
        +select_rating(current) RatingEntry
    }
    class CalcLoadClassificationVo {
        +LoadCalculationType calcType
    }
    class Cli {
        <<bin>>
        +run() ndjson loop
    }
    class Commands {
        <<module>>
        +new_project()
        +open_project(path)
        +save_project()
        +calc_panel(panelId)
    }
    Project --> CalcEngine : operates on
    CalcEngine --> Tables : lookups
    CalcEngine --> Project : reads
    Cli --> CalcEngine : calls
    Cli --> ProjectStore : calls
    Commands --> CalcEngine : calls
    Commands --> ProjectStore : calls
    CalcEngine ..> CalcLoadClassificationVo : produces
```

## ADDED Requirements

### Requirement: Project Schema & Persistence

The system SHALL provide a `Project` schema serialized as JSON with:
`schemaVersion` (semver string, initial `"0.1.0"`), `loadClassifications` (flat array),
`panels` (flat array), `fixtures` (flat array), `circuits` (flat array). No nested
parent-child trees. The system SHALL support `new`, `open`, `save`, `saveAs`, `close`.
On `open` the system SHALL validate `schemaVersion` and run DAG cycle detection
(topological sort over `circuits` edges `source_panel_id -> destination_id` where the
destination is a Panel); cycles or unknown version MUST return `Result::Err`.

#### Scenario: new project
- **WHEN** caller invokes `new`
- **THEN** an empty in-memory `Project` (schemaVersion `0.1.0`, empty arrays) is returned

#### Scenario: save then open round-trips
- **WHEN** a project is `save`d to a path and then `open`ed from that path
- **THEN** the deserialized project is structurally equal to the original

#### Scenario: cyclic DAG rejected
- **WHEN** a project file contains a cycle among Panel-to-Panel circuits
- **THEN** `open` returns `Err` with a cycle-detection message and does not panic

#### Scenario: wrong schemaVersion
- **WHEN** a project file has an unsupported `schemaVersion`
- **THEN** `open` returns a migration error prompting the user to back up the file

### Requirement: Lookup Tables

The system SHALL embed `rating.json` and `wire-size-calculation.json` at compile time
(`include_str!`), parse them once via `LazyLock`, and validate them in `build.rs`.
`wire-size-calculation.json` SHALL be migrated to camelCase keys. Rating lookup takes a
current value and returns the entry where `low < current <= up` (yielding `rating` +
`frame`, `frame` may be `null`). Wire-size lookup takes a `WireSizeCalcMode` + an
`mcbRating` and returns the first entry whose `mcbRating >=` the given value.

#### Scenario: rating lookup
- **WHEN** `rating_lookup(50)` is called
- **THEN** returns `{ low: 40, up: 50, rating: 50, frame: 630 }`

#### Scenario: rating lookup above defined frame
- **WHEN** `rating_lookup(1000)` is called
- **THEN** returns `{ rating: 1000, frame: null }`

#### Scenario: wire-size lookup
- **WHEN** `wire_size_lookup(ThreePhase, 50)` is called
- **THEN** returns the three-phase entry with `mcbRating: 50`

### Requirement: Calculation Engine

The system SHALL provide a `calc` module exposing:
- `CalcLoadClassificationVo { calcType: LoadCalculationType }` — the calculation-time
  load classification, distinct from `LoadClassification` entity and from `load_grade`.
- `resolve_calc_load_class(circuit, project) -> CalcLoadClassificationVo` implementing
  the scratch rule:
  - if `circuit.destination_type == Fixture`: among the destination fixtures, pick the
    `LoadCalculationType` of the fixture whose `load_calc.pe` is largest;
  - else (destination is PDB): if any downstream panel/fixture is fire-grade, return
    `Fire`, else `Common`.
- `calc_panel(panel_id, project) -> LoadCalculation` — aggregate downstream circuit
  results into the panel's `LoadCalculation` (honoring manual override when
  `panel.is_manual_override`).
- `select_wire_size(circuit) -> WireSizeEntry` and `select_rating(current) -> RatingEntry`
  delegating to the `tables` module.

#### Scenario: fixture circuit resolves to largest classification
- **WHEN** a circuit feeds two fixtures with pe 5 kW (Common) and 10 kW (Motor)
- **THEN** `resolve_calc_load_class` returns `CalcLoadClassificationVo { calcType: Motor }`

#### Scenario: PDB circuit with downstream fire
- **WHEN** a circuit feeds a PDB that has any fire-grade downstream fixture
- **THEN** resolver returns `calcType: Fire`

#### Scenario: PDB circuit no fire downstream
- **WHEN** a circuit feeds a PDB with only common-grade downstream
- **THEN** resolver returns `calcType: Common`

### Requirement: CLI

The system SHALL provide a `mep-cli` binary that reads newline-delimited JSON requests
from stdin and writes one newline-delimited JSON response per request to stdout. Request
shape: `{ "id": <any>, "method": <string>, "params": <object> }`. Response shape:
`{ "id": <same>, "result": <any> }` or `{ "id": <same>, "error": { "code": <string>,
"message": <string> } }`. Methods SHALL mirror the Tauri command API. The CLI SHALL be
buildable without the `tauri` feature so it stays lightweight for AI agents.

#### Scenario: open + calc via CLI
- **GIVEN** a project file at `/tmp/p.json`
- **WHEN** an agent sends `{"id":1,"method":"project.open","params":{"path":"/tmp/p.json"}}`
  then `{"id":2,"method":"calc.panel","params":{"panelId":"<uuid>"}}`
- **THEN** response 2 contains the panel's `LoadCalculation` result

#### Scenario: unknown method
- **WHEN** a request has an unrecognized `method`
- **THEN** response is `error` with `code: "methodNotFound"`

### Requirement: Tauri Command API

The system SHALL expose Tauri commands wrapping the project store and calc engine:
`new_project`, `open_project(path)`, `save_project`, `save_project_as(path)`,
`close_project`, `get_project`, `calc_load_classification(circuitId)`,
`calc_panel(panelId)`, `select_wire_size(circuitId)`, `select_rating(current)`. All
structs crossing IPC SHALL use `#[serde(rename_all = "camelCase")]`. Command argument
keys SHALL be camelCase.

## MODIFIED Requirements

### Requirement: lib.rs / Cargo.toml

`lib.rs` SHALL declare `tables`, `project`, `calc` modules unconditionally and
`commands` + `run()` behind `#[cfg(feature = "tauri")]`. `Cargo.toml` SHALL make `tauri`
and `tauri-plugin-opener` optional under a `tauri` feature (default-on), add a `mep-cli`
`[[bin]]` target at `src/cli/main.rs`, and keep `build.rs` invoking `tauri_build` only
under the `tauri` feature. `build.rs` SHALL additionally validate the two table JSON
files at compile time.
