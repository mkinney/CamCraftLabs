//! A check that fails, in plain words with what to do, for the panel (as the machinability
//! plugin does since CamCraftLabs#315): SolidCraft drops the panel updates of a call that fails,
//! so a check started in the panel ends without error and the panel says what went wrong.
//! Provenance: our own wording; the error kinds are SolidCraft's `plugin-error` (wit/plugin.wit),
//! the machinability plugin's `failure::Failure`.

pub use machinability_plugin::failure::{Failure, Plain};

use crate::text::{language, t, tf};
use findings::letters::upper_first;
use machinability::text::full_stop;
use plugin_panel::text::is_filled;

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
        Failure::InvalidInput { reason, .. } => (reason.clone(), "failure.input.todo"),
        Failure::Trap(r) => (tf("failure.trap", &[("reason", r)]), "failure.trap.todo"),
        Failure::Cancelled => (t("failure.cancelled").into(), "failure.cancelled.todo"),
        // The plugin's own refusals, known by their text in the user's language.
        Failure::Unsupported(r) if r == t("error.no_body") => (r.clone(), "failure.no_body.todo"),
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
