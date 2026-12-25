//! The corner relief on a file (CamCraftLabs#1285), for the CLI (`machinability fix --shape`) and
//! the MCP tool `apply_fix`: SolidCraft headless makes the cuts on the design or STEP file, and the
//! changed part is read and checked again before anything is written, as the round of apply.rs.
//! Provenance: our own code; SolidCraft and the STEP reader are external programs (reader.rs).

use crate::analysis::analyze;
use crate::apply::{Applied, is_fixable};
use crate::fix::{Pick, nothing_written};
use crate::relief::{self, Options};
use crate::settings::Settings;
use crate::text::tr;
use crate::{analyze_with_brep, bodies, reader};
use serde_json::json;
use std::path::Path;

/// Relieves the sharp corners that `pick` takes. The corners that cannot have a relief are left
/// and named; when none can, that is the error. With `design`, SolidCraft also saves the changed
/// design. Nothing is returned unless the changed part passes `relief::accept`.
pub fn relieve_file(
    path: &str,
    s: &Settings,
    pick: &Pick,
    o: &Options,
    design: bool,
) -> Result<Applied, String> {
    if !is_fixable(path) {
        return Err(tr!("fix.bad_file", path = path));
    }
    let (b, before) = analyze_with_brep(path, s)?;
    let plan = relief::plan(&b, &before, pick, o, s)?;
    if plan.reliefs.is_empty() {
        let why: Vec<String> = plan.left.into_iter().map(|l| l.why).collect();
        return Err(tr!("fix.relief.none", why = why.join("; ")));
    }
    let measured = if bodies::bodies(&b).count > 1 {
        Some(reader::solidcraft_measure(Path::new(path))?)
    } else {
        None
    };
    let commands = relief::commands(&b, &plan.reliefs, measured.as_ref())?;
    let script = json!({
        "note": tr!("fix.relief.note", n = plan.reliefs.len()),
        "commands": commands
    });
    let text = serde_json::to_vec_pretty(&script).map_err(|e| tr!("fix.script", error = e))?;
    let (step, sc) = reader::solidcraft_apply(Path::new(path), &text, design)?;
    let changed = reader::read_step(&step).map_err(|e| tr!("fix.unreadable", error = e))?;
    let after = analyze(path, &changed, s)?;
    // As the round (apply.rs): the reader gives the exact volume; the slack covers its rounding.
    let slack = 0.02 * relief::removed(&plan.reliefs) + 1e-6 * before.volume + 1e-3;
    let outcome = relief::accept(
        (&b, &before),
        (&changed, &after),
        &plan.reliefs,
        s,
        slack,
        nothing_written(),
    )?;
    Ok(Applied {
        step,
        design: sc,
        text: relief::text(&outcome, &plan),
        outcome,
        script,
        targets: Vec::new(),
        left: plan.left,
        after,
    })
}
