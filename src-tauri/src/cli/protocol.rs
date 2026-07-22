//! NDJSON wire protocol types and envelope helpers.
//!
//! See the crate-level `main.rs` doc for the full protocol description.

use serde::Deserialize;
use serde_json::{json, Value};

use mep_calculation_lib::electrical::enums::WireSizeCalculation;

/// Parsed request envelope. `id` is echoed back verbatim and may be any JSON
/// value. `params` defaults to `Value::Null` when absent.
#[derive(Deserialize)]
pub struct Request {
    pub id: Value,
    pub method: String,
    #[serde(default)]
    pub params: Value,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PathParams {
    pub path: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CircuitIdParams {
    pub circuit_id: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PanelIdParams {
    pub panel_id: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WireSizeParams {
    pub mode: WireSizeCalculation,
    pub mcb_rating: f64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RatingParams {
    pub current: f64,
}

/// Errors raised by the dispatcher, each mapped to a stable error code.
pub enum DispatchError {
    MethodNotFound,
    NoProjectOpen,
    NotFound,
    OperationFailed(String),
}

/// Fold any `Display`-able error into an `OperationFailed` carrying its
/// message. Used to convert serde / project I/O errors into envelope errors.
pub fn to_failed(err: impl std::fmt::Display) -> DispatchError {
    DispatchError::OperationFailed(err.to_string())
}

/// Serialize a success envelope to a single compact JSON line.
pub fn success_envelope(id: Value, result: Value) -> String {
    let envelope = json!({ "id": id, "result": result });
    serde_json::to_string(&envelope).expect("serializing a serde_json::Value is infallible")
}

/// Serialize an error envelope to a single compact JSON line.
pub fn error_envelope(id: Value, code: &str, message: &str) -> String {
    let envelope = json!({ "id": id, "error": { "code": code, "message": message } });
    serde_json::to_string(&envelope).expect("serializing a serde_json::Value is infallible")
}
