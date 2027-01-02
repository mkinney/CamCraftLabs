//! "Apply fix" (CamCraftLabs#264): which findings a fix takes, the SolidCraft steps that make it,
//! the material it adds, and what the check says after it. The first fix is MACH-SHARP-CORNER:
//! the flagged inside corners are rounded with one radius (docs/decisions/264-apply-fix.md).
//! Provenance: our own code; the radius rule is the rule's own suggestion in rules.json, and the
//! area of a fillet between two lines is plane geometry.

use crate::analysis::Analysis;
use crate::brep::{Brep, edge_len};
use crate::cornergeo::{self, Wall};
use crate::geom::{V, len, sub};
use crate::settings::Settings;
use crate::text::{f0, tr};
use findings::Finding;
use serde::Serialize;
use serde_json::{Value, json};

/// The one rule with an "Apply fix" so far.
pub const SHARP_CORNER: &str = "MACH-SHARP-CORNER";

/// The default fillet radius as a multiple of the smallest tool radius: the rule's own fix
/// text, "about 1.3 times the radius of the tool" (rules.json, decision 33-machinability-web
/// section 3), so that the tool does not wrap the whole corner.
pub const RADIUS_FACTOR: f64 = 1.3;

/// Which findings of the rule to fix. Numbers count from 1 in the order of the findings list.
#[derive(Debug, Clone, PartialEq)]
pub enum Pick {
    All,
    Numbers(Vec<usize>),
    /// This finding, which comes first, and every other one of its group (same rule, measured value
    /// and limit). A corner beside a round wall, or beside a flat that is too short for the tool, has
    /// its own measured value (corners.rs), so it is never in one group with a plain corner.
    Like(usize),
}

/// The radius the fix uses when none is given.
pub fn default_radius(s: &Settings) -> f64 {
    RADIUS_FACTOR * s.tool_min_radius
}

/// Findings of one rule with the same measured value and limit are one problem in many places
/// (the grouping of CamCraftLabs#263).
pub fn group_key(f: &Finding) -> String {
    format!(
        "{}|{}|{}",
        f.rule_id,
        f.why.measured.as_deref().unwrap_or(""),
        f.why.limit.as_deref().unwrap_or("")
    )
}

/// One corner to round: its finding number (from 1), the edge's midpoint, faces and length,
/// and the corner's angle in the void (radians; pi/2 for a square corner).
#[derive(Debug, Clone, Serialize)]
pub struct Target {
    pub number: usize,
    pub at: V,
    pub faces: Vec<usize>,
    pub length: f64,
    pub angle: f64,
    /// Its two walls at the edge, when one of them is round (CamCraftLabs#1635).
    #[serde(skip)]
    pub round: Option<[Wall; 2]>,
}

/// The corners that the pick takes. Refuses a rule without a fix, a number out of range, a
/// number of another rule and a pick that takes nothing.
pub fn targets(brep: &Brep, a: &Analysis, rule: &str, pick: &Pick) -> Result<Vec<Target>, String> {
    if rule != SHARP_CORNER {
        return Err(tr!("fix.no_fix", rule = rule, only = SHARP_CORNER));
    }
    let list = &a.report.findings;
    let of_rule = |n: usize| -> Result<&Finding, String> {
        let f = n
            .checked_sub(1)
            .and_then(|i| list.get(i))
            .ok_or_else(|| tr!("fix.no_finding", n = n, last = list.len()))?;
        if f.rule_id != rule {
            return Err(tr!("fix.other_rule", n = n, found = f.rule_id, rule = rule));
        }
        Ok(f)
    };
    let numbers: Vec<usize> = match pick {
        Pick::All => (1..=list.len())
            .filter(|n| list[n - 1].rule_id == rule)
            .collect(),
        Pick::Numbers(ns) => {
            for n in ns {
                of_rule(*n)?;
            }
            let mut ns = ns.clone();
            ns.sort_unstable();
            ns.dedup();
            ns
        }
        Pick::Like(n) => {
            let key = group_key(of_rule(*n)?);
            let others = (1..=list.len()).filter(|m| m != n && group_key(&list[m - 1]) == key);
            std::iter::once(*n).chain(others).collect()
        }
    };
    if numbers.is_empty() {
        return Err(tr!("fix.none", rule = rule));
    }
    numbers
        .into_iter()
        .map(|n| {
            let mark = a.marks.get(n - 1).ok_or_else(|| tr!("fix.no_mark"))?;
            corner(brep, n, mark.at, &mark.faces)
        })
        .collect()
}

/// True when `error` is the one of [`targets`] for a finding of a rule without a fix, in the
/// user's language.
pub fn is_other_rule(error: &str) -> bool {
    let text = tr!("fix.other_rule", rule = SHARP_CORNER);
    findings::catalog::is_filled(&text, error)
}

/// The corner edge of a finding: the edge of its two faces at its point.
pub(crate) fn corner(brep: &Brep, number: usize, at: V, faces: &[usize]) -> Result<Target, String> {
    let e = brep
        .edges
        .iter()
        .find(|e| {
            e.faces.len() == 2
                && faces.iter().all(|f| e.faces.contains(f))
                && len(sub(e.mid, at)) < 1e-3
        })
        .ok_or_else(|| tr!("fix.no_edge", n = number))?;
    let walls = cornergeo::walls(brep, e).ok_or_else(|| tr!("fix.no_edge", n = number))?;
    // The void between two walls: their outward normals are pi minus the corner's angle apart.
    let angle = std::f64::consts::PI - cornergeo::turn(&walls);
    let flat = |f: &usize| brep.faces.get(*f).is_some_and(|f| f.kind == "plane");
    Ok(Target {
        number,
        at,
        faces: e.faces.clone(),
        length: edge_len(e),
        angle,
        round: (!e.faces.iter().all(flat)).then_some(walls),
    })
}

/// Material a fillet of radius `r` adds in a corner of `angle` (radians), per mm of edge:
/// r^2 (cot(a/2) - (pi - a)/2); 1 - pi/4 of r^2 for a square corner.
pub fn fillet_area(r: f64, angle: f64) -> f64 {
    r * r * (1.0 / (angle / 2.0).tan() - (std::f64::consts::PI - angle) / 2.0)
}

/// Material that the fillets of all targets add, mm^3.
pub fn added_volume(targets: &[Target], r: f64) -> f64 {
    targets
        .iter()
        .map(|t| {
            let round = t.round.and_then(|w| cornergeo::fillet_area(&w, r));
            t.length * round.unwrap_or_else(|| fillet_area(r, t.angle))
        })
        .sum()
}

/// The SolidCraft command script of the fix: one `solid.fillet` with a point on each edge
/// (SolidCraft picks an edge by a point on it; docs/scripts.md of SolidCraft).
pub fn solidcraft_script(targets: &[Target], r: f64) -> Value {
    let edges: Vec<Value> = targets
        .iter()
        .map(|t| json!([t.at[0], t.at[1], t.at[2]]))
        .collect();
    json!({
        "note": tr!("fix.script_note", n = targets.len(), r = r),
        "commands": [{ "command": "solid.fillet", "params": { "edges": edges, "radius": r } }]
    })
}

/// A finding before or after the fix, as the report lists it.
#[derive(Debug, Clone, Serialize)]
pub struct Line {
    pub rule_id: String,
    pub what: String,
    pub at: V,
}

/// What the check says after the fix.
#[derive(Debug, Clone, Serialize)]
pub struct Outcome {
    pub rule: String,
    pub radius: f64,
    pub corners: usize,
    pub score_before: f64,
    pub score_after: f64,
    pub verdict_after: String,
    pub volume_before: f64,
    pub volume_after: f64,
    /// Material the fillets add in exact geometry, mm^3.
    pub volume_expected: f64,
    /// Findings of before that the check no longer gives.
    pub gone: Vec<Line>,
    /// Findings of before that it still gives.
    pub kept: Vec<Line>,
    /// Findings that only the changed part has.
    pub new: Vec<Line>,
}

fn lines(a: &Analysis) -> Vec<Line> {
    a.report
        .findings
        .iter()
        .zip(&a.marks)
        .map(|(f, m)| Line {
            rule_id: f.rule_id.clone(),
            what: f.what.clone(),
            at: m.at,
        })
        .collect()
}

/// Compares the findings before and after. Face numbers change with the new faces, so a finding
/// may be the same when its rule is the same and its point lies within `near` mm (the fillet
/// moves a corner's point by about the radius), or, for a rule the fix does not change, when its
/// text is the same (a face-wide finding whose marker point the fillet moved). Each finding
/// pairs with at most one other, nearest pairs first, so a corner left alone keeps its own
/// finding and cannot also stand for a rounded neighbour. Two sharp corners are the same within
/// `r` only: a fillet takes `r` of each wall, so any other corner is at least that far away
/// (CamCraftLabs#461: R3 in a 6 mm slot took the corner across the slot for the rounded one).
pub fn compare(before: &Analysis, after: &Analysis, targets: &[Target], r: f64) -> Outcome {
    let near = |rule: &str| {
        if rule == SHARP_CORNER {
            r
        } else {
            2.0 * r + 0.5
        }
    };
    let (b, a) = (lines(before), lines(after));
    let mut pairs: Vec<(f64, usize, usize)> = Vec::new();
    for (i, x) in b.iter().enumerate() {
        for (j, y) in a.iter().enumerate() {
            if x.rule_id != y.rule_id {
                continue;
            }
            let d = len(sub(x.at, y.at));
            if d < near(&x.rule_id) || (x.rule_id != SHARP_CORNER && x.what == y.what) {
                pairs.push((d, i, j));
            }
        }
    }
    pairs.sort_by(|p, q| p.0.total_cmp(&q.0));
    let (mut in_b, mut in_a) = (vec![false; b.len()], vec![false; a.len()]);
    for (_, i, j) in pairs {
        if !in_b[i] && !in_a[j] {
            in_b[i] = true;
            in_a[j] = true;
        }
    }
    let (mut kept, mut gone) = (Vec::new(), Vec::new());
    for (x, paired) in b.into_iter().zip(&in_b) {
        if *paired { kept.push(x) } else { gone.push(x) }
    }
    let new = a
        .into_iter()
        .zip(&in_a)
        .filter(|(_, paired)| !**paired)
        .map(|(y, _)| y)
        .collect();
    Outcome {
        rule: SHARP_CORNER.into(),
        radius: r,
        corners: targets.len(),
        score_before: before.score,
        score_after: after.score,
        verdict_after: after.verdict.clone(),
        volume_before: before.volume,
        volume_after: after.volume,
        volume_expected: added_volume(targets, r),
        gone,
        kept,
        new,
    }
}

/// The end of an error of [`accept`]. A caller that changes the open design instead of writing a
/// file puts its own words there.
pub fn nothing_written() -> &'static str {
    crate::text::t("fix.nothing_written")
}

/// The checks a changed part must pass before it is written: every target corner is gone (its
/// own finding of before is not among the kept ones), and the volume grew by the fillets within
/// `slack` mm^3.
pub fn accept(o: &Outcome, targets: &[Target], slack: f64) -> Result<(), String> {
    let still: Vec<String> = targets
        .iter()
        .filter(|t| {
            o.kept
                .iter()
                .any(|k| k.rule_id == SHARP_CORNER && len(sub(k.at, t.at)) < 1e-9)
        })
        .map(|t| t.number.to_string())
        .collect();
    if !still.is_empty() {
        return Err(tr!(
            "fix.corners_left",
            list = still.join(", "),
            nothing = nothing_written()
        ));
    }
    let grown = o.volume_after - o.volume_before;
    if (grown - o.volume_expected).abs() > slack {
        return Err(tr!(
            "fix.volume_grew",
            grown = f3(grown),
            want = f3(o.volume_expected),
            nothing = nothing_written()
        ));
    }
    Ok(())
}

/// A number with three decimals.
pub(crate) fn f3(x: f64) -> String {
    format!("{x:.3}")
}

/// The fix as text for the CLI: what changed and the findings that are gone.
pub fn text(o: &Outcome) -> String {
    let mut out = tr!(
        "fix.done",
        n = o.corners,
        r = o.radius,
        before = f0(o.score_before),
        after = f0(o.score_after),
        verdict = o.verdict_after,
        grown = f3(o.volume_after - o.volume_before),
        want = f3(o.volume_expected)
    );
    out.push('\n');
    out + &lists(o)
}

/// The findings that are gone, still there and new, as lines.
pub(crate) fn lists(o: &Outcome) -> String {
    let mut out = String::new();
    for (head, list) in [
        ("fix.list.gone", &o.gone),
        ("fix.list.kept", &o.kept),
        ("fix.list.new", &o.new),
    ] {
        if !list.is_empty() {
            out.push_str(&tr!(head, n = list.len()));
            out.push('\n');
            for l in list {
                out.push_str(&format!("  {} {}\n", l.rule_id, l.what));
            }
        }
    }
    out
}

#[cfg(test)]
#[path = "fix_tests.rs"]
mod tests;
