//! The fixes of the panel (CamCraftLabs#565): which SolidCraft commands add the missing draft or
//! round the sharp inside corners of a check's findings, and whether the check after them accepts
//! the change. The draft commands are the ones the mold check offers (`solid.draft` about the
//! parting plane); the corners take one `solid.fillet` with the rule's smallest inside radius,
//! and one more for the outside corners behind them, with the inside radius plus the wall
//! (CamCraftLabs#614).
//! Provenance: our own code on the mold crate's checks (docs/decisions/565-moldability-fix.md).

use crate::fix_out::{Behind, Outsides, up};
use crate::text::{t, tf, tn};
use machinability::brep::{Brep, Edge};
use machinability::geom::V;
use mold::Check;
use mold::topo::{is_concave_edge, is_sharp_edge, pair};
use serde_json::{Value, json};
use std::collections::BTreeMap;

/// What a fix button changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Draft,
    Corners,
}

impl Kind {
    /// The rules whose findings this fix takes.
    pub fn rules(self) -> &'static [&'static str] {
        match self {
            Kind::Draft => &[
                "MOLD-DRAFT",
                "MOLD-DRAFT-TEXTURE",
                "CAST-DRAFT",
                "CAST-DRAFT-SAND",
            ],
            Kind::Corners => &["MOLD-CORNER", "CAST-FILLET"],
        }
    }

    /// The text of a part without a finding of this kind.
    fn none_found(self) -> &'static str {
        t(match self {
            Kind::Draft => "fix.no_draft",
            Kind::Corners => "fix.no_corner",
        })
    }
}

/// The commands of one fix and the findings they are for.
#[derive(Debug, Clone, PartialEq)]
pub struct Plan {
    pub kind: Kind,
    /// SolidCraft commands, in order: `(command, params)`.
    pub commands: Vec<(String, Value)>,
    /// The numbers (1, 2, ...) of the findings the commands fix.
    pub targets: Vec<usize>,
    /// The chosen findings that have no automatic fix.
    pub skipped: Vec<usize>,
    /// The fillet radius in mm of the inside corners.
    pub radius: Option<f64>,
    /// The fillet radii in mm of the outside corners (inside radius plus the wall,
    /// CamCraftLabs#614), one fillet step each, smallest first.
    pub outside: Vec<f64>,
    /// Why a chosen finding has no automatic fix, when the fix cannot change the cause.
    pub notes: Vec<String>,
}

/// The `finding` parameter of a tool call: one finding number; 0 or none is every finding.
pub fn finding_param(params: &Value) -> Result<Option<usize>, String> {
    match params.get("finding") {
        None | Some(Value::Null) => Ok(None),
        Some(v) => match v.as_u64() {
            Some(0) => Ok(None),
            Some(n) => usize::try_from(n)
                .map(Some)
                .map_err(|_| t("error.finding.too_large").into()),
            None => Err(t("error.finding.number").into()),
        },
    }
}

/// The findings of `check` that the fix takes: `finding`, or every finding of the kind.
fn chosen(check: &Check, kind: Kind, finding: Option<usize>) -> Result<Vec<usize>, String> {
    let list = &check.report.findings;
    let of_kind = |n: usize| kind.rules().contains(&list[n - 1].rule_id.as_str());
    match finding {
        Some(n) if n == 0 || n > list.len() => Err(tf(
            "error.finding.range",
            &[("n", &n), ("count", &list.len())],
        )),
        Some(n) if !of_kind(n) => Err(tf(
            "error.finding.other_rule",
            &[("n", &n), ("rule", &list[n - 1].rule_id)],
        )),
        Some(n) => Ok(vec![n]),
        None => {
            let all: Vec<usize> = (1..=list.len()).filter(|n| of_kind(*n)).collect();
            if all.is_empty() {
                return Err(kind.none_found().into());
            }
            Ok(all)
        }
    }
}

/// The offered `solid.draft` step for the faces of finding `n`: the step that names the same
/// face points.
fn draft_command(check: &Check, brep: &Brep, n: usize) -> Option<(String, Value)> {
    let faces = &check.marks.get(n - 1)?.faces;
    let points = mold::draft::draft_step(brep, faces, 1.0, check.pull, check.parting);
    let step = check.draft_script.as_ref()?["commands"]
        .as_array()?
        .iter()
        .find(|s| s["params"]["faces"] == points["params"]["faces"])?;
    Some((
        step["command"].as_str()?.to_string(),
        step["params"].clone(),
    ))
}

/// The sharp inside edges between `faces`.
fn sharp_edges<'a>(brep: &'a Brep, faces: &[usize]) -> Vec<&'a Edge> {
    brep.edges
        .iter()
        .filter(|e| e.faces.iter().all(|f| faces.contains(f)))
        .filter(|e| {
            pair(brep, e).is_some_and(|(a, b)| is_sharp_edge(e, a, b) && is_concave_edge(e, a, b))
        })
        .collect()
}

/// The radius the corner rule of this check asks for, rounded up to 0.01 mm.
fn radius(check: &Check) -> Result<f64, String> {
    let rules = mold::rules::rules()?;
    let limit = if check.cast.is_some() {
        rules.limit("CAST-FILLET", "radius_min_in")? * mold::fit::MM_PER_IN
    } else {
        mold::corners::radius_limit(&rules, check.nominal_wall)?
    };
    Ok(up(limit))
}

/// The fix of `check`, the check of `brep`. An error says why nothing can be changed.
pub fn plan(
    check: &Check,
    brep: &Brep,
    kind: Kind,
    finding: Option<usize>,
) -> Result<Plan, String> {
    let mut plan = Plan {
        kind,
        commands: Vec::new(),
        targets: Vec::new(),
        skipped: Vec::new(),
        radius: None,
        outside: Vec::new(),
        notes: Vec::new(),
    };
    let numbers = chosen(check, kind, finding)?;
    match kind {
        Kind::Draft => {
            for n in numbers {
                match draft_command(check, brep, n) {
                    Some(c) => {
                        plan.commands.push(c);
                        plan.targets.push(n);
                    }
                    None => plan.skipped.push(n),
                }
            }
        }
        Kind::Corners => {
            let r = radius(check)?;
            let outsides = Outsides::of(check, brep)?;
            let mut edges: Vec<V> = Vec::new();
            // Outside edges by radius in 0.01 mm: one fillet step for each radius.
            let mut outer: BTreeMap<i64, Vec<V>> = BTreeMap::new();
            let mut add_outer = |(p, radius): (V, f64)| {
                let at = outer.entry((radius * 100.0).round() as i64).or_default();
                if !at.contains(&p) {
                    at.push(p);
                }
            };
            for n in numbers {
                let faces = check.marks.get(n - 1).map(|m| m.faces.as_slice());
                let found = faces.map(|f| sharp_edges(brep, f)).unwrap_or_default();
                // A rounded inside corner whose outside corner is too thick (CamCraftLabs#614).
                let thick = match (&outsides, faces) {
                    (Some(o), Some(f)) => o.of_finding(f),
                    _ => Vec::new(),
                };
                if found.is_empty() && thick.is_empty() {
                    plan.skipped.push(n);
                    continue;
                }
                // Rounding the inside alone leaves the outside corner too thick: round it with
                // the inside radius plus the wall in the same call. A round outside corner that
                // is too small cannot be changed here: the finding is left whole, with the reason.
                let behind: Vec<Option<Behind>> = found
                    .iter()
                    .map(|e| outsides.as_ref().and_then(|o| o.behind(brep, e, r)))
                    .collect();
                let small = behind.iter().find_map(|b| match b {
                    Some(Behind::Small(have, need)) => Some((*have, *need)),
                    _ => None,
                });
                if let Some((have, need)) = small {
                    plan.skipped.push(n);
                    let (have, need) = (plugin_panel::mm(have), plugin_panel::mm(need));
                    plan.notes.push(tf(
                        "fix.outside_small",
                        &[("n", &n), ("have", &have), ("need", &need)],
                    ));
                    continue;
                }
                plan.targets.push(n);
                for (e, b) in found.iter().zip(behind) {
                    if !edges.contains(&e.mid) {
                        edges.push(e.mid);
                    }
                    if let Some(Behind::Sharp(p, radius)) = b {
                        add_outer((p, radius));
                    }
                }
                thick.into_iter().for_each(&mut add_outer);
            }
            if !edges.is_empty() {
                plan.radius = Some(r);
                plan.commands
                    .push(("solid.fillet".into(), json!({"edges": edges, "radius": r})));
            }
            for (cents, at) in outer {
                let radius = cents as f64 / 100.0;
                plan.outside.push(radius);
                plan.commands.push((
                    "solid.fillet".into(),
                    json!({"edges": at, "radius": radius}),
                ));
            }
        }
    }
    if plan.commands.is_empty() {
        if !plan.notes.is_empty() {
            return Err(plan.notes.join(" "));
        }
        let why = match kind {
            Kind::Draft => "fix.no_draft_step",
            Kind::Corners => "fix.no_corner_step",
        };
        return Err(t(why).into());
    }
    Ok(plan)
}

fn count(check: &Check, rule: &str) -> usize {
    check
        .report
        .findings
        .iter()
        .filter(|f| f.rule_id == rule)
        .count()
}

/// Accepts the check after the fix: every targeted finding is gone and no rule has more
/// findings than before.
pub fn judge(before: &Check, after: &Check, plan: &Plan) -> Result<(), String> {
    for f in &after.report.findings {
        let rule = f.rule_id.as_str();
        if count(after, rule) > count(before, rule) {
            return Err(tf("fix.adds", &[("rule", &rule)]));
        }
    }
    for rule in plan.kind.rules() {
        let targeted = plan
            .targets
            .iter()
            .filter(|n| before.report.findings[**n - 1].rule_id == *rule)
            .count();
        if count(after, rule) > count(before, rule) - targeted {
            let what = after.report.findings.iter().find(|f| f.rule_id == *rule);
            let what = what.map_or("", |f| f.what.as_str());
            return Err(tf("fix.stays", &[("rule", rule), ("what", &what)]));
        }
    }
    Ok(())
}

/// The findings of the fix's rules in `check`.
pub fn left(check: &Check, kind: Kind) -> usize {
    kind.rules().iter().map(|r| count(check, r)).sum()
}

/// The panel's status after a fix.
pub fn status(plan: &Plan) -> String {
    let n = plan.targets.len();
    let radii = plan
        .outside
        .iter()
        .map(|r| format!("R{}", plugin_panel::mm(*r)));
    let radii = radii.collect::<Vec<_>>().join(", ");
    let radius = plugin_panel::mm(plan.radius.unwrap_or_default());
    let forms = match (plan.kind, plan.radius, plan.outside.as_slice()) {
        (Kind::Draft, _, _) => ("fix.draft.one", "fix.draft.other"),
        (Kind::Corners, Some(_), []) => ("fix.inside.one", "fix.inside.other"),
        (Kind::Corners, Some(_), _) => ("fix.both.one", "fix.both.other"),
        (Kind::Corners, None, _) => ("fix.outside.one", "fix.outside.other"),
    };
    let mut out = vec![tn(forms, n, &[("radius", &radius), ("radii", &radii)])];
    if !plan.skipped.is_empty() {
        out.push(tf("fix.left", &[("n", &plan.skipped.len())]));
    }
    out.extend(plan.notes.iter().cloned());
    out.push(t("fix.undo").into());
    out.join(" ")
}
