//! Line-oriented NDJSON CLI for the MEP calculation library.
//!
//! Protocol: one JSON request per line on stdin, one JSON response per line on
//! stdout. Each request has the shape `{"id": <any>, "method": <string>,
//! "params": <object>}` and each response is either `{"id": <same>, "result":
//! <any>}` on success or `{"id": <same>, "error": {"code": <string>,
//! "message": <string>}}` on failure. Empty input lines are ignored. Intended
//! for automated testing and future AI-agent consumption. Builds without the
//! `tauri` feature — it only depends on the core lib (project, calc, tables,
//! electrical).

mod dispatch;
mod protocol;

use std::io::{self, BufRead, Write};

use mep_calculation_lib::electrical::project::Project;

fn main() {
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut current: Option<Project> = None;

    let mut out = stdout.lock();
    for line in stdin.lock().lines() {
        let line = match line {
            Ok(line) => line,
            Err(_) => break,
        };
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let response = dispatch::handle_line(trimmed, &mut current);
        let _ = writeln!(out, "{}", response);
        let _ = out.flush();
    }
}
