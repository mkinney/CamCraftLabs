//! A run that fails, in plain words with what to do (CamCraftLabs#315), for the panel: a failed
//! **Rate again** used to leave the panel empty ("No rows yet."), because SolidCraft drops the
//! panel updates of a call that fails. A run started in the panel therefore ends without error
//! when nothing in the design changed, and the panel says what went wrong instead.
//! Also the memory a rating needs, estimated before it runs, so that a design too large for the
//! plugin's memory is refused with a message instead of stopping the plugin.
//! Provenance: our own wording; the error kinds are SolidCraft's `plugin-error` (wit/plugin.wit).

use crate::report::Cell;
use machinability::Settings;
use machinability::brep::Brep;
use machinability::geom::{Mesh, sample_count};

/// SolidCraft's `plugin-error`, without the WebAssembly bindings, so it is tested natively.
#[derive(Debug, Clone, PartialEq)]
pub enum Failure {
    PermissionDenied(String),
    CommandFailed { command: String, reason: String },
    LimitExceeded(String),
    InvalidInput { field: String, reason: String },
    Trap(String),
    Cancelled,
    Unsupported(String),
}

/// What went wrong and what the user can do about it.
#[derive(Debug, Clone, PartialEq)]
pub struct Plain {
    pub problem: String,
    pub todo: String,
}

/// What to do when the design is too large for the plugin: the tools that read STEP outside
/// SolidCraft have no plugin limits.
pub const USE_THE_CLI: &str = "Export the design to STEP (File > Export) and rate it with the machinability command-line tool or web page, which have no plugin limits.";

fn sentence(s: &str) -> String {
    let s = s.trim().trim_end_matches('.');
    let mut c = s.chars();
    match c.next() {
        Some(first) => format!("{}{}.", first.to_uppercase(), c.as_str()),
        None => String::new(),
    }
}

/// The failure of a run in plain words, with what to do.
pub fn plain(f: &Failure) -> Plain {
    let (problem, todo) = match f {
        Failure::PermissionDenied(r) => (
            format!("SolidCraft did not allow the plugin to do this: {r}"),
            "Install the plugin again (Preferences > Plugins) and approve the file commands and a work folder.".to_string(),
        ),
        Failure::CommandFailed { command, reason } if command == "file.export_step" => (
            format!("SolidCraft could not export the design to STEP: {reason}"),
            "Check that the work folder chosen at install still exists and can be written, then press Rate again.".into(),
        ),
        Failure::CommandFailed { command, reason } => (
            format!("SolidCraft's command {command} failed: {reason}"),
            "Press Rate again. If it fails again, report it with the plugin's lines of the SolidCraft log.".into(),
        ),
        Failure::LimitExceeded(r) => (
            format!("the plugin reached a SolidCraft limit: {r}"),
            USE_THE_CLI.into(),
        ),
        Failure::InvalidInput { field, reason } if field == "row" => {
            (reason.clone(), "Press Rate again, then click the finding.".into())
        }
        Failure::InvalidInput { reason, .. } => (
            reason.clone(),
            "Open Settings, correct the value and press Rate again.".into(),
        ),
        Failure::Trap(r) => (
            format!("the plugin stopped on an internal error: {r}"),
            "Press Rate again. If it stops again, report it with the plugin's lines of the SolidCraft log.".into(),
        ),
        Failure::Cancelled => ("the run was cancelled".into(), "Press Rate again.".into()),
        Failure::Unsupported(r) if r.contains("no body") => (
            r.clone(),
            "Open a design with a solid body, then press Rate again.".into(),
        ),
        Failure::Unsupported(r) if r.contains("command-line tool") => {
            (r.clone(), USE_THE_CLI.into())
        }
        Failure::Unsupported(r) => (
            r.clone(),
            "Change the design or the settings, then press Rate again.".into(),
        ),
    };
    Plain {
        problem: sentence(&problem),
        todo,
    }
}

/// The panel after a failed rating: no rows of an old rating, and the summary says it is not
/// rated, what went wrong and what to do.
pub fn rate_cells(p: &Plain) -> Vec<(String, Cell)> {
    let mut out = Vec::new();
    for (row, (id, item, value)) in [
        ("score", "Score", "Not rated: the rating did not finish."),
        ("problem", "Problem", p.problem.as_str()),
        ("todo", "What to do", p.todo.as_str()),
    ]
    .into_iter()
    .enumerate()
    {
        out.push((format!("/summary/{row}/id"), Cell::Text(id.into())));
        out.push((format!("/summary/{row}/item"), Cell::Text(item.into())));
        out.push((format!("/summary/{row}/value"), Cell::Text(value.into())));
    }
    out
}

/// The status line after a fix that did not run: the rating above it still stands.
pub fn fix_status(p: &Plain) -> String {
    format!(
        "Not fixed, the design is as it was. {} {}",
        p.problem, p.todo
    )
}

/// Bytes an analysis holds for each surface point: the point (`Sample`, 64 bytes), its reach
/// bits, the setup and per-face lists built from them, and the allocator's slack.
pub const BYTES_PER_SAMPLE: usize = 96;
/// Bytes of a rating besides the surface points: the code's own data, the STEP text (at most
/// 1 MiB), the model, the mesh and one ray grid.
pub const FIXED_BYTES: usize = 16 << 20;

/// The memory a rating of `brep` with `s` needs, about, in bytes: on the test parts about two
/// times the peak measured natively (tests/memory.rs), so a design is refused only when it
/// clearly does not fit.
pub fn memory_need(brep: &Brep, s: &Settings) -> usize {
    let mesh = Mesh::from_brep(brep);
    sample_count(&mesh, s.spacing) * BYTES_PER_SAMPLE + mesh.tris.len() * 256 + FIXED_BYTES
}

/// Refuses a rating that needs more than the `free` bytes the plugin has left of its `limit`.
pub fn check_memory(need: usize, free: usize, limit: usize) -> Result<(), String> {
    if need <= free {
        return Ok(());
    }
    let mib = |b: usize| b.div_ceil(1 << 20);
    Err(format!(
        "this design is too large for the plugin's memory: rating it needs about {} MiB, and the plugin has {} MiB left of the {} MiB it may use. Use the command-line tool or the web page for it",
        mib(need),
        free >> 20,
        mib(limit)
    ))
}
