//! A run that fails, in plain words with what to do (CamCraftLabs#315), for the panel: a failed
//! **Check part** used to leave the panel empty ("No rows yet."), because SolidCraft drops the
//! panel updates of a call that fails. A run started in the panel therefore ends without error
//! when nothing in the design changed, and the panel says what went wrong instead.
//! Also the memory a rating needs, estimated before it runs, so that a design too large for the
//! plugin's memory is refused with a message instead of stopping the plugin.
//! Provenance: our own wording; the error kinds are SolidCraft's `plugin-error` (wit/plugin.wit).

use crate::report::Cell;
use crate::text::{t, tf};
use findings::letters::upper_first;
use machinability::Settings;
use machinability::brep::Brep;
use machinability::geom::{Mesh, sample_count};
use machinability::text::{full_stop, language};
use plugin_panel::text::is_filled;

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

fn sentence(s: &str) -> String {
    let s = s.trim().trim_end_matches(['.', '。', '।']);
    if s.is_empty() {
        return String::new();
    }
    format!("{}{}", upper_first(language(), s), full_stop())
}

/// The failure of a run in plain words, with what to do.
pub fn plain(f: &Failure) -> Plain {
    let (problem, todo) = match f {
        Failure::PermissionDenied(r) => (
            tf("failure.permission", &[("reason", r)]),
            "failure.permission.todo",
        ),
        Failure::CommandFailed { command, reason } if command == "file.export_step" => (
            tf("failure.export", &[("reason", reason)]),
            "failure.export.todo",
        ),
        Failure::CommandFailed { command, reason } => (
            tf(
                "failure.command",
                &[("command", command), ("reason", reason)],
            ),
            "failure.command.todo",
        ),
        Failure::LimitExceeded(r) => (tf("failure.limit", &[("reason", r)]), "failure.limit.todo"),
        Failure::InvalidInput { field, reason } if field == "row" => {
            (reason.clone(), "failure.row.todo")
        }
        // The refusals of **Show jaws** (CamCraftLabs#1273), which has no field to correct: a
        // design with no part, then a part that does not read, rate or fit the jaws.
        Failure::InvalidInput { field, reason } if field == "bodies" => {
            (reason.clone(), "failure.noparts.todo")
        }
        Failure::InvalidInput { field, reason }
            if matches!(field.as_str(), "jaws" | "step" | "analyze") =>
        {
            (reason.clone(), "failure.jaws.todo")
        }
        Failure::InvalidInput { reason, .. } => (reason.clone(), "failure.input.todo"),
        Failure::Trap(r) => (tf("failure.trap", &[("reason", r)]), "failure.trap.todo"),
        Failure::Cancelled => (t("failure.cancelled").into(), "failure.cancelled.todo"),
        // The plugin's own refusals, known by their text in the user's language.
        Failure::Unsupported(r) if r == t("error.no_body") => (r.clone(), "failure.no_body.todo"),
        // Too large for the plugin: the tools that read STEP outside SolidCraft have no limits.
        Failure::Unsupported(r)
            if is_filled(t("error.too_large"), r) || is_filled(t("error.memory"), r) =>
        {
            (r.clone(), "failure.limit.todo")
        }
        Failure::Unsupported(r) => (r.clone(), "failure.unsupported.todo"),
    };
    Plain {
        problem: sentence(&problem),
        todo: t(todo).into(),
    }
}

/// The panel after a failed rating: no rows of an old rating; the status says it is not rated,
/// and the list says what went wrong and what to do, in whole rows (CamCraftLabs#309).
pub fn rate_cells(p: &Plain) -> Vec<(String, Cell)> {
    let mut out = crate::panel::status(t("status.not_rated"));
    out.extend(plugin_panel::steps::answer_rows(t("step.answer.none"), ""));
    // The say lists say what to do: the press that failed is not answered by pressing again
    // (CamCraftLabs#1498).
    for bind in [plugin_panel::SAY_FIX, plugin_panel::SAY_ALL] {
        out.extend(plugin_panel::say_rows(bind, &[p.todo.as_str()], 0));
    }
    for table in ["step", "findings", "make"] {
        let texts = [p.problem.clone(), p.todo.clone()];
        out.extend(plugin_panel::text_rows(table, &texts));
    }
    out
}

/// The status line after a fix that did not run: the rating above it still stands.
pub fn fix_status(p: &Plain) -> String {
    tf(
        "status.not_fixed",
        &[("problem", &p.problem), ("todo", &p.todo)],
    )
}

/// The status line after **Show jaws** refused before it drew any jaw (CamCraftLabs#1273): the
/// design is as it was, with the jaws of an earlier press if it had any, and the rating above
/// it still stands.
pub fn jaws_status(p: &Plain) -> String {
    tf(
        "status.not_drawn",
        &[("problem", &p.problem), ("todo", &p.todo)],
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
    Err(tf(
        "error.memory",
        &[
            ("need", &mib(need)),
            ("free", &(free >> 20)),
            ("limit", &mib(limit)),
        ],
    ))
}
