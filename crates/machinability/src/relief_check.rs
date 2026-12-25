//! The check of a part after its corners were relieved (CamCraftLabs#1285): the findings are
//! gone, the volume shrank by the reliefs, and no rule finds more than before. Else the change is
//! taken back.
//! Provenance: our own code.

use super::{Plan, Relief, radii, removed};
use crate::analysis::{Analysis, analyze};
use crate::bodies;
use crate::brep::Brep;
use crate::fix::{self, Outcome, SHARP_CORNER, f3};
use crate::geom::{len, sub};
use crate::settings::Settings;
use crate::text::{f0, tr};
use std::collections::BTreeMap;

/// How many findings each rule has, but for the sharp corners.
fn counts(a: &Analysis) -> BTreeMap<&str, usize> {
    let mut out = BTreeMap::new();
    for f in &a.report.findings {
        if f.rule_id != SHARP_CORNER {
            *out.entry(f.rule_id.as_str()).or_insert(0) += 1;
        }
    }
    out
}

/// The rules that find more in `after` than in `before`. The number of findings counts and not
/// their places: a cut face has a new number and a new middle, and its old finding is no new one.
fn more(before: &Analysis, after: &Analysis) -> Vec<String> {
    let old = counts(before);
    counts(after)
        .into_iter()
        .filter(|(rule, n)| *n > old.get(rule).copied().unwrap_or(0))
        .map(|(rule, _)| rule.to_string())
        .collect()
}

/// The new problems of each body that was cut, judged alone: a key that stands in the pocket
/// hides the new walls from the tool, but it is not there when the pocket is milled.
fn new_problems(
    before: (&Brep, &Analysis),
    after: (&Brep, &Analysis),
    reliefs: &[Relief],
    s: &Settings,
) -> Result<Vec<String>, String> {
    let all = bodies::bodies(before.0);
    if all.count == 1 {
        return Ok(more(before.1, after.1));
    }
    // The face numbers of these settings are those of the whole design.
    let alone = Settings {
        bored_holes: Vec::new(),
        hole_threads: Vec::new(),
        seal_faces: Vec::new(),
        ..s.clone()
    };
    let mut cut: Vec<usize> = reliefs.iter().map(|r| r.body).collect();
    cut.sort_unstable();
    cut.dedup();
    let mut out = Vec::new();
    for k in cut {
        let (old, _) = bodies::part(before.0, &all, k);
        let gone: f64 = reliefs
            .iter()
            .filter(|r| r.body == k)
            .map(|r| r.removed)
            .sum();
        let new =
            bodies::same(&old, after.0, old.volume - gone).ok_or_else(|| tr!("fix.no_faces"))?;
        out.extend(more(
            &analyze(&before.1.file, &old, &alone)?,
            &analyze(&after.1.file, &new, &alone)?,
        ));
    }
    Ok(out)
}

/// Checks the part after its reliefs, `slack` mm^3 being the error of the read-back volume. An
/// error means that the change must be taken back; `nothing` ends its sentence.
pub fn accept(
    before: (&Brep, &Analysis),
    after: (&Brep, &Analysis),
    reliefs: &[Relief],
    s: &Settings,
    slack: f64,
    nothing: &str,
) -> Result<Outcome, String> {
    let sharp = after
        .1
        .report
        .findings
        .iter()
        .zip(&after.1.marks)
        .filter(|(f, _)| f.rule_id == SHARP_CORNER);
    let still: Vec<String> = sharp
        .filter_map(|(_, m)| reliefs.iter().find(|r| len(sub(r.at, m.at)) < 1e-2))
        .map(|r| r.number.to_string())
        .collect();
    if !still.is_empty() {
        return Err(tr!(
            "fix.corners_left",
            list = still.join(", "),
            nothing = nothing
        ));
    }
    let (grown, want) = (after.1.volume - before.1.volume, -removed(reliefs));
    if (grown - want).abs() > slack {
        return Err(tr!(
            "fix.relief.volume",
            grown = f3(grown),
            want = f3(want),
            nothing = nothing
        ));
    }
    let new = new_problems(before, after, reliefs, s)?;
    if !new.is_empty() {
        return Err(tr!(
            "fix.relief.new",
            list = new.join(", "),
            nothing = nothing
        ));
    }
    let r = reliefs.iter().map(|r| r.radius).fold(0.0, f64::max);
    let mut o = fix::compare(before.1, after.1, &[], r);
    o.corners = reliefs.len();
    o.volume_expected = want;
    Ok(o)
}

/// The fix as text for the CLI: what changed, the corners left and the findings before and after.
pub fn text(o: &Outcome, plan: &Plan) -> String {
    let left = &plan.left;
    let mut out = tr!(
        "fix.relief.done",
        n = o.corners,
        r = radii(&plan.reliefs),
        before = f0(o.score_before),
        after = f0(o.score_after),
        verdict = o.verdict_after,
        grown = f3(o.volume_after - o.volume_before),
        want = f3(o.volume_expected)
    );
    out.push('\n');
    if !left.is_empty() {
        out.push_str(&tr!("fix.relief.left", n = left.len()));
        out.push('\n');
        for l in left.iter() {
            out.push_str(&format!("  {}\n", l.why));
        }
    }
    out.push_str(&fix::lists(o));
    out
}
