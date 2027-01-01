//! What keeps a part from "Ready to make" though the check found nothing (CamCraftLabs#1386): each
//! part of the check that could not run, as a whole sentence.
//! Provenance: our own code; the checks are the mold crate's.

use crate::text::{t, tf};
use findings::Severity;
use mold::air_text::volume_text;
use mold::silicone_check::is_silicone_check as is_silicone;
use mold::{Check, Settings, cast, material, rotational, rubber, snap};

/// The sentences for the check `c` with the settings `s`.
pub fn open(c: &Check, s: &Settings) -> Result<Vec<String>, String> {
    let mut out: Vec<String> = Vec::new();
    let injection = !cast::is_casting(&c.process)
        && !rotational::is_rotational(&c.process)
        && !rubber::is_rubber(&c.process)
        && !is_silicone(&c.process);
    // A silicone mold has no wall rule: its checks are trapped air and stretch.
    if is_silicone(&c.process) {
        silicone(c, s, &mut out);
    } else if c.nominal_wall.is_none() && !rubber::is_rubber(&c.process) {
        // The mold crate leaves out each rule that needs the nominal wall.
        out.push(t("step.open.wall").into());
    } else if no_wall_limit(c, injection)? {
        out.push(t("step.open.limit").into());
    }
    if injection && !s.snap_arms.is_empty() {
        let rules = mold::rules::rules()?;
        if snap::limits(&rules, &c.material)?.is_none() {
            out.push(t("step.open.snap").into());
        }
    }
    // The mold crate refuses the other marks that a process does not check (hinges, threads,
    // shut-off faces); these it only leaves out.
    if !injection && !s.snap_arms.is_empty() {
        out.push(t("step.open.snap_process").into());
    }
    if !injection && !s.cosmetic_faces.is_empty() {
        out.push(t("step.open.show").into());
    }
    if (cast::is_casting(&c.process) || is_silicone(&c.process)) && s.texture_depth.is_some() {
        out.push(t("step.open.texture").into());
    }
    Ok(out)
}

/// What the check for a silicone mold could not judge (CamCraftLabs#961): a built mold that could
/// not be looked at, a stretch that was not measured (round the outside, or where a hole, a pocket
/// or a hollow holds the silicone), a stretch with no elongation at break that holds, a shape that
/// the mold does not form (the board closes it, or one of the two liquids does not get there), and
/// a pocket that is too small to measure.
fn silicone(c: &Check, s: &Settings, out: &mut Vec<String>) {
    if let Some(reason) = &s.silicone.built_refused {
        out.push(tf("step.open.built", &[("reason", reason)]));
    }
    let Some(facts) = &c.silicone else {
        return;
    };
    if !facts.stretch_measured {
        out.push(t("step.open.stretch_unmeasured").into());
    }
    if facts.stretch_held > 0 {
        out.push(held(facts.stretch_held));
    }
    match facts.stretch_open {
        Some("fresh") => out.push(t("step.open.stretch_filled").into()),
        Some(_) => out.push(t("step.open.stretch").into()),
        None => {}
    }
    if facts.board_cm3 > 0.0 {
        let volume = format!("{:.2}", facts.board_cm3);
        out.push(tf("step.open.board", &[("volume", &volume)]));
    }
    for (cm3, id) in facts
        .closed_cm3
        .into_iter()
        .zip(["step.open.closed", "step.open.unfilled"])
    {
        if cm3 > 0.0 {
            out.push(tf(id, &[("volume", &volume_text(cm3))]));
        }
    }
    if facts.small_pockets > 0 {
        out.push(tf("step.open.small", &[("n", &facts.small_pockets)]));
    }
}

/// The sentence of `n` faces that hold the silicone where its stretch is not measured.
pub fn held(n: usize) -> String {
    tf("step.open.stretch_held", &[("n", &n)])
}

/// No source gives the wall range of the material, so the wall was measured and not judged.
fn no_wall_limit(c: &Check, injection: bool) -> Result<bool, String> {
    if injection {
        return Ok(material::lookup(&c.material)?.1.wall_mm.is_none());
    }
    let unknown = |f: &findings::Finding| f.rule_id == "CAST-WALL" && f.severity == Severity::Note;
    Ok(c.report.findings.iter().any(unknown))
}
