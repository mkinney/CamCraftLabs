//! The check after a hole or radius fix (CamCraftLabs#312), and the fixes offered on each
//! finding with what each would do or why it cannot. Split from holefix.rs to keep it short.
//! Provenance: our own code.

use super::{Action, Edit, actions_for, plan, round};
use crate::analysis::Analysis;
use crate::brep::Brep;
use crate::fix::{self, Outcome, f3};
use crate::geom::{Mesh, V, cross, len, sub};
use crate::settings::Settings;
use crate::text::{f2, tr};
use serde::Serialize;

/// Distance of `p` from the line through `at` along unit `axis`.
fn off_line(p: V, at: V, axis: V) -> f64 {
    len(cross(sub(p, at), axis))
}

/// Checks the part after the fix: the finding it fixed is gone, and the volume changed as the
/// fix should (within `slack` mm^3, the read-back mesh's error). `grown` is the volume after
/// less the volume before. An error means the change must be taken back.
pub fn accept(
    e: &Edit,
    before: &Analysis,
    after: &Analysis,
    grown: f64,
    slack: f64,
) -> Result<Outcome, String> {
    let still = after
        .report
        .findings
        .iter()
        .zip(&after.marks)
        .any(|(f, m)| {
            f.rule_id == e.gone_rule
                && match e.axis {
                    Some(axis) => off_line(m.at, e.at, axis) < e.near,
                    None => len(sub(m.at, e.at)) < e.near,
                }
        });
    if still {
        return Err(tr!("fix.still_found", rule = e.gone_rule, n = e.number));
    }
    // A radius may grow, or a chamfer take away, more than the finding's own edges: the other
    // edges of the same feature. The change is then between the two.
    let ok = match e.volume_most {
        Some(most) => {
            let (lo, hi) = (e.volume_change.min(most), e.volume_change.max(most));
            grown >= lo - slack && grown <= hi + slack
        }
        None => (grown - e.volume_change).abs() <= slack,
    };
    if !ok {
        return Err(tr!(
            "fix.volume_changed",
            grown = f3(grown),
            want = f3(e.volume_change)
        ));
    }
    let mut o = fix::compare(before, after, &[], e.near);
    o.rule = e.rule.clone();
    o.corners = 1;
    o.volume_expected = e.volume_change;
    Ok(o)
}

/// A fix offered on a finding: what it would do, or why it cannot be done.
#[derive(Debug, Clone, Serialize)]
pub struct Offer {
    /// The finding's number, from 1.
    pub finding: usize,
    pub rule: String,
    pub action: Action,
    pub title: String,
    pub ok: bool,
    /// The advice of the finding puts this fix before the round (CamCraftLabs#1285).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub first: bool,
    pub text: String,
}

/// The corner reliefs of every sharp corner (CamCraftLabs#1285), each as if it were fixed
/// alone: the action, the finding's number, and what it does or why it cannot.
fn relief_offers(
    brep: &Brep,
    a: &Analysis,
    s: &Settings,
) -> Vec<(Action, usize, Result<String, String>)> {
    let mut out = Vec::new();
    let Ok(targets) = fix::targets(brep, a, fix::SHARP_CORNER, &fix::Pick::All) else {
        return out;
    };
    for action in Action::ALL {
        let Some(shape) = action.relief() else {
            continue;
        };
        let o = crate::relief::Options::new(shape);
        let Ok(got) = crate::relief::plan_alone(brep, &targets, &o, s) else {
            continue;
        };
        out.extend(
            got.reliefs
                .iter()
                .map(|r| (action, r.number, Ok(crate::relief::words(r)))),
        );
        out.extend(got.left.into_iter().map(|l| (action, l.number, Err(l.why))));
    }
    out
}

/// The hole and radius fixes of every finding that has one (the page shows them as text, the
/// plugin's panel on a row click).
pub fn offers(brep: &Brep, a: &Analysis, s: &Settings) -> Vec<Offer> {
    let mut out = Vec::new();
    // A part with an unread face is not changed (CamCraftLabs#1630). The mesh is made only for a part
    // that has a finding with a fix.
    if !a.unread.is_empty()
        || a.report
            .findings
            .iter()
            .all(|f| actions_for(&f.rule_id).is_empty())
    {
        return out;
    }
    let mesh = Mesh::from_brep(brep);
    let reliefs = relief_offers(brep, a, s);
    let advice = crate::squarefit::relief_advice();
    for (i, f) in a.report.findings.iter().enumerate() {
        for action in actions_for(&f.rule_id) {
            let n = i + 1;
            let got = match action {
                Action::RelieveDiagonal | Action::RelieveSide => {
                    match reliefs.iter().find(|(x, m, _)| (*x, *m) == (action, n)) {
                        Some((_, _, got)) => got.clone(),
                        None => continue,
                    }
                }
                Action::GrowRadius => round(brep, a, n, s)
                    .map(|r| tr!("fix.radius.offer", r = f2(r.radius), tool = r.new_radius)),
                Action::Chamfer => crate::chamferfix::bevel(brep, a, n, s)
                    .map(|b| tr!("fix.chamfer.offer", what = crate::chamferfix::words(&b))),
                _ => plan(brep, a, &mesh, n, action, s).map(|e| e.text),
            };
            let (ok, text) = match got {
                Ok(t) => (true, t),
                Err(t) => (false, t),
            };
            out.push(Offer {
                finding: n,
                rule: f.rule_id.clone(),
                action,
                title: action.title().into(),
                ok,
                first: action.relief().is_some()
                    && crate::squarefit::goes_first(f, advice.as_deref()),
                text,
            });
        }
    }
    out
}
