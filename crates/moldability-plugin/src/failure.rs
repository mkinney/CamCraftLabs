//! A check that fails, in plain words with what to do, for the panel (as the machinability
//! plugin does since CamCraftLabs#315): SolidCraft drops the panel updates of a call that fails,
//! so a check started in the panel ends without error and the panel says what went wrong.
//! Provenance: our own wording; the error kinds are SolidCraft's `plugin-error` (wit/plugin.wit),
//! the machinability plugin's `failure::Failure`.

pub use machinability_plugin::failure::{Failure, Plain};

/// What to do when the design is too large for the plugin: the command-line tool reads STEP
/// outside SolidCraft and has no plugin limits.
pub const USE_THE_CLI: &str = "Export the design to a STEP file and check it with the mold command-line tool (mold check), which has no plugin limits.";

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
            "Check that the work folder chosen at install still exists and can be written, then press Check again.".into(),
        ),
        Failure::CommandFailed { command, reason } => (
            format!("SolidCraft's command {command} failed: {reason}"),
            "Press Check again. If it fails again, report it with the plugin's lines of the SolidCraft log.".into(),
        ),
        Failure::LimitExceeded(r) => (
            format!("the plugin reached a SolidCraft limit: {r}"),
            USE_THE_CLI.into(),
        ),
        Failure::InvalidInput { field, reason } if field == "row" => {
            (reason.clone(), "Press Check again, then click the finding.".into())
        }
        Failure::InvalidInput { reason, .. } => (
            reason.clone(),
            "Open Settings, correct the value and press Check again.".into(),
        ),
        Failure::Trap(r) => (
            format!("the plugin stopped on an internal error: {r}"),
            "Press Check again. If it stops again, report it with the plugin's lines of the SolidCraft log.".into(),
        ),
        Failure::Cancelled => ("the check was cancelled".into(), "Press Check again.".into()),
        Failure::Unsupported(r) if r.contains("no body") => (
            r.clone(),
            "Open a design with a solid body, then press Check again.".into(),
        ),
        Failure::Unsupported(r) if r.contains("command-line tool") => {
            (r.clone(), USE_THE_CLI.into())
        }
        Failure::Unsupported(r) => (
            r.clone(),
            "Change the design or the settings, then press Check again.".into(),
        ),
    };
    Plain {
        problem: sentence(&problem),
        todo,
    }
}
