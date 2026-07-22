//! Request dispatcher: turns one parsed [`Request`] into a JSON value or a
//! stable [`DispatchError`].

use serde_json::{json, Value};

use mep_calculation_lib::electrical::calc;
use mep_calculation_lib::electrical::project::{self, Project};

use super::protocol::{
    to_failed, CircuitIdParams, DispatchError, PanelIdParams, PathParams, RatingParams, Request,
    WireSizeParams,
};

/// Dispatch a parsed [`Request`] against `current`, returning the response
/// payload on success or a stable [`DispatchError`] on failure.
pub fn dispatch(current: &mut Option<Project>, req: &Request) -> Result<Value, DispatchError> {
    match req.method.as_str() {
        "project.new" => {
            let proj = Project::new();
            let schema_version = proj.schema_version.clone();
            *current = Some(proj);
            Ok(json!({ "schemaVersion": schema_version }))
        }
        "project.open" => {
            let params: PathParams =
                serde_json::from_value(req.params.clone()).map_err(to_failed)?;
            let proj = project::open(&params.path).map_err(to_failed)?;
            let schema_version = proj.schema_version.clone();
            let panel_count = proj.panels.len();
            let fixture_count = proj.fixtures.len();
            let circuit_count = proj.circuits.len();
            *current = Some(proj);
            Ok(json!({
                "schemaVersion": schema_version,
                "panelCount": panel_count,
                "fixtureCount": fixture_count,
                "circuitCount": circuit_count,
            }))
        }
        "project.save" => {
            let proj = current.as_ref().ok_or(DispatchError::NoProjectOpen)?;
            let params: PathParams =
                serde_json::from_value(req.params.clone()).map_err(to_failed)?;
            project::save(proj, &params.path).map_err(to_failed)?;
            Ok(json!({ "ok": true }))
        }
        "project.saveAs" => {
            let proj = current.as_ref().ok_or(DispatchError::NoProjectOpen)?;
            let params: PathParams =
                serde_json::from_value(req.params.clone()).map_err(to_failed)?;
            project::save_as(proj, &params.path).map_err(to_failed)?;
            Ok(json!({ "ok": true }))
        }
        "project.close" => {
            *current = None;
            Ok(json!({ "ok": true }))
        }
        "project.get" => {
            let proj = current.as_ref().ok_or(DispatchError::NoProjectOpen)?;
            serde_json::to_value(proj).map_err(to_failed)
        }
        "calc.loadClassification" => {
            let proj = current.as_ref().ok_or(DispatchError::NoProjectOpen)?;
            let params: CircuitIdParams =
                serde_json::from_value(req.params.clone()).map_err(to_failed)?;
            let circuit = proj.circuits.iter().find(|c| c.id == params.circuit_id);
            match circuit {
                None => Err(DispatchError::NotFound),
                Some(circuit) => {
                    let vo = calc::resolve_calc_load_class(circuit, proj);
                    serde_json::to_value(vo).map_err(to_failed)
                }
            }
        }
        "calc.panel" => {
            let proj = current.as_ref().ok_or(DispatchError::NoProjectOpen)?;
            let params: PanelIdParams =
                serde_json::from_value(req.params.clone()).map_err(to_failed)?;
            let result = calc::calc_panel(&params.panel_id, proj);
            serde_json::to_value(result).map_err(to_failed)
        }
        "select.wireSize" => {
            let params: WireSizeParams =
                serde_json::from_value(req.params.clone()).map_err(to_failed)?;
            let entry = calc::select_wire_size(params.mode, params.mcb_rating);
            serde_json::to_value(entry).map_err(to_failed)
        }
        "select.rating" => {
            let params: RatingParams =
                serde_json::from_value(req.params.clone()).map_err(to_failed)?;
            let entry = calc::select_rating(params.current);
            serde_json::to_value(entry).map_err(to_failed)
        }
        _ => Err(DispatchError::MethodNotFound),
    }
}

/// Parse and dispatch a single (non-empty) input line, returning the response
/// line to print.
pub fn handle_line(line: &str, current: &mut Option<Project>) -> String {
    use super::protocol::{error_envelope, success_envelope, Request};

    // Parse as a generic JSON value first so syntax errors are reported
    // separately from envelope-shape errors and so the request `id` can be
    // recovered for error reporting when possible.
    let parsed: Value = match serde_json::from_str(line) {
        Ok(value) => value,
        Err(_) => return error_envelope(Value::Null, "invalidJson", "malformed JSON"),
    };
    let id = parsed.get("id").cloned().unwrap_or(Value::Null);
    let req: Request = match serde_json::from_value(parsed) {
        Ok(req) => req,
        Err(_) => {
            return error_envelope(id, "invalidJson", "request does not match envelope")
        }
    };
    let id = req.id.clone();
    match dispatch(current, &req) {
        Ok(result) => success_envelope(id, result),
        Err(DispatchError::MethodNotFound) => {
            error_envelope(id, "methodNotFound", &format!("unknown method: {}", req.method))
        }
        Err(DispatchError::NoProjectOpen) => {
            error_envelope(id, "noProjectOpen", "no project is currently open")
        }
        Err(DispatchError::NotFound) => error_envelope(id, "notFound", "requested id was not found"),
        Err(DispatchError::OperationFailed(message)) => {
            error_envelope(id, "operationFailed", &message)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    /// Helper: run one request line against a fresh empty state and return the
    /// parsed response value.
    fn run(line: &str) -> Value {
        let mut current: Option<Project> = None;
        let out = handle_line(line, &mut current);
        serde_json::from_str(&out).expect("response should be valid JSON")
    }

    #[test]
    fn project_new_returns_schema_version() {
        let resp = run(r#"{"id":1,"method":"project.new","params":{}}"#);
        assert_eq!(resp["id"], 1);
        assert_eq!(resp["result"]["schemaVersion"], "0.1.0");
    }

    #[test]
    fn unknown_method_returns_method_not_found() {
        let resp = run(r#"{"id":2,"method":"bogus","params":{}}"#);
        assert_eq!(resp["id"], 2);
        assert_eq!(resp["error"]["code"], "methodNotFound");
    }

    #[test]
    fn malformed_json_returns_invalid_json() {
        let resp = run("{not json}");
        assert_eq!(resp["error"]["code"], "invalidJson");
    }

    #[test]
    fn calc_panel_without_project_returns_no_project_open() {
        let resp = run(r#"{"id":3,"method":"calc.panel","params":{"panelId":"x"}}"#);
        assert_eq!(resp["id"], 3);
        assert_eq!(resp["error"]["code"], "noProjectOpen");
    }

    #[test]
    fn select_rating_returns_entry() {
        let resp = run(r#"{"id":4,"method":"select.rating","params":{"current":50}}"#);
        assert_eq!(resp["id"], 4);
        assert_eq!(resp["result"]["rating"].as_f64(), Some(50.0));
        assert_eq!(resp["result"]["frame"].as_f64(), Some(630.0));
    }

    #[test]
    fn select_wire_size_returns_entry() {
        let resp = run(
            r#"{"id":5,"method":"select.wireSize","params":{"mode":"threePhase","mcbRating":50}}"#,
        );
        assert_eq!(resp["id"], 5);
        assert_eq!(resp["result"]["mcbRating"].as_f64(), Some(50.0));
    }
}
