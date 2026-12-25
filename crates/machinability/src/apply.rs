//! "Apply fix" on a file (CamCraftLabs#264): the fix is run by SolidCraft headless on the design
//! or STEP file (exact fillets of SolidCraft's own kernel), and the changed part is read and
//! checked again before anything is written. Used by the CLI (`machinability fix`) and the MCP
//! tool `apply_fix`. Provenance: our own code; SolidCraft and the STEP reader are external
//! programs (reader.rs).

use crate::analysis::{Analysis, analyze};
use crate::fix::{self, Outcome, Pick, Target};
use crate::relief::Left;
use crate::settings::Settings;
use crate::text::tr;
use crate::{analyze_with_brep, reader};
use serde_json::Value;
use std::path::Path;

/// The changed part and what the check says about it.
#[derive(Debug)]
pub struct Applied {
    pub step: Vec<u8>,
    /// The changed design, when one was asked for.
    pub design: Option<Vec<u8>>,
    pub outcome: Outcome,
    /// The SolidCraft steps that made the change.
    pub script: Value,
    pub targets: Vec<Target>,
    /// The chosen corners that a corner relief left as they are (relief_apply.rs).
    pub left: Vec<Left>,
    /// What the CLI prints.
    pub text: String,
    pub after: Analysis,
}

/// True for a SolidCraft design (`.sc`, `.solidcraft`).
pub fn is_design(path: &str) -> bool {
    let lower = path.to_ascii_lowercase();
    lower.ends_with(".sc") || lower.ends_with(".solidcraft")
}

/// True for a file that a fix can change: a design or a STEP file.
pub fn is_fixable(path: &str) -> bool {
    let lower = path.to_ascii_lowercase();
    lower.ends_with(".step") || lower.ends_with(".stp") || is_design(path)
}

/// Applies the fix of `rule` to the findings that `pick` takes, with `radius` (default: the
/// rule's factor of the smallest tool radius). With `design`, SolidCraft also saves the changed
/// design. Nothing is returned unless the changed part passes `fix::accept`.
pub fn apply_file(
    path: &str,
    s: &Settings,
    rule: &str,
    pick: &Pick,
    radius: Option<f64>,
    design: bool,
) -> Result<Applied, String> {
    if !is_fixable(path) {
        return Err(tr!("fix.bad_file", path = path));
    }
    let r = radius.unwrap_or_else(|| fix::default_radius(s));
    if !(r.is_finite() && r > 0.0 && r <= 100.0) {
        return Err(tr!("fix.bad_radius"));
    }
    let (b, before) = analyze_with_brep(path, s)?;
    let targets = fix::targets(&b, &before, rule, pick)?;
    let script = fix::solidcraft_script(&targets, r);
    let text = serde_json::to_vec_pretty(&script).map_err(|e| tr!("fix.script", error = e))?;
    let (step, sc) = reader::solidcraft_apply(Path::new(path), &text, design)?;
    let changed = reader::read_step(&step).map_err(|e| tr!("fix.unreadable", error = e))?;
    let after = analyze(path, &changed, s)?;
    let outcome = fix::compare(&before, &after, &targets, r);
    // The reader gives the exact volume of the B-rep; the slack covers its rounding.
    let slack = 0.02 * outcome.volume_expected + 1e-6 * before.volume + 1e-3;
    fix::accept(&outcome, &targets, slack)?;
    Ok(Applied {
        step,
        design: sc,
        text: fix::text(&outcome),
        outcome,
        script,
        targets,
        left: Vec::new(),
        after,
    })
}
