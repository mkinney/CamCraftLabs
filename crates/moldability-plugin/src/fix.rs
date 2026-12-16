//! The fixes of the panel (CamCraftLabs#565): which SolidCraft commands add the missing draft or
//! round the sharp inside corners of a check's findings, and whether the check after them accepts
//! the change. The draft commands are the ones the mold check offers (`solid.draft` about the
//! parting plane); the corners take one `solid.fillet` with the rule's smallest inside radius.
//! Provenance: our own code on the mold crate's checks (docs/decisions/565-moldability-fix.md).

use machinability::brep::Brep;
use machinability::geom::V;
use mold::Check;
use mold::topo::{is_concave, is_sharp, pair};
use serde_json::{Value, json};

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

    fn missing(self) -> &'static str {
        match self {
            Kind::Draft => "draft",
            Kind::Corners => "inside corner",
        }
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
    /// The fillet radius in mm, for the corners.
    pub radius: Option<f64>,
}

/// The `finding` parameter of a tool call: one finding number; 0 or none is every finding.
pub fn finding_param(params: &Value) -> Result<Option<usize>, String> {
    match params.get("finding") {
        None | Some(Value::Null) => Ok(None),
        Some(v) => match v.as_u64() {
            Some(0) => Ok(None),
            Some(n) => usize::try_from(n)
                .map(Some)
                .map_err(|_| "finding: too large".into()),
            None => Err("finding: give a finding number (1, 2, ...)".into()),
        },
    }
}

/// The findings of `check` that the fix takes: `finding`, or every finding of the kind.
fn chosen(check: &Check, kind: Kind, finding: Option<usize>) -> Result<Vec<usize>, String> {
    let list = &check.report.findings;
    let of_kind = |n: usize| kind.rules().contains(&list[n - 1].rule_id.as_str());
    match finding {
        Some(n) if n == 0 || n > list.len() => Err(format!(
            "finding {n}: the part has findings 1 to {}",
            list.len()
        )),
        Some(n) if !of_kind(n) => Err(format!(
            "finding {n} is {}, which this button does not fix",
            list[n - 1].rule_id
        )),
        Some(n) => Ok(vec![n]),
        None => {
            let all: Vec<usize> = (1..=list.len()).filter(|n| of_kind(*n)).collect();
            if all.is_empty() {
                return Err(format!("The part has no {} finding.", kind.missing()));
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

/// The middle points of the sharp inside edges between `faces`.
fn sharp_edges(brep: &Brep, faces: &[usize]) -> Vec<V> {
    brep.edges
        .iter()
        .filter(|e| e.faces.iter().all(|f| faces.contains(f)))
        .filter(|e| {
            pair(brep, e).is_some_and(|(a, b)| is_sharp(a, b, e.mid) && is_concave(a, b, e.mid))
        })
        .map(|e| e.mid)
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
    Ok((limit * 100.0 - 1e-6).ceil() / 100.0)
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
            let mut edges: Vec<V> = Vec::new();
            for n in numbers {
                let found = check
                    .marks
                    .get(n - 1)
                    .map(|m| sharp_edges(brep, &m.faces))
                    .unwrap_or_default();
                if found.is_empty() {
                    plan.skipped.push(n);
                    continue;
                }
                plan.targets.push(n);
                for e in found {
                    if !edges.contains(&e) {
                        edges.push(e);
                    }
                }
            }
            if !edges.is_empty() {
                let r = radius(check)?;
                plan.radius = Some(r);
                plan.commands
                    .push(("solid.fillet".into(), json!({"edges": edges, "radius": r})));
            }
        }
    }
    if plan.commands.is_empty() {
        return Err(match kind {
            Kind::Draft => "No draft step is offered for this finding.".into(),
            Kind::Corners => {
                "No sharp edge to round: change the small radius in its feature.".into()
            }
        });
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
            return Err(format!("the change would add a {rule} finding"));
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
            return Err(format!("the {rule} finding would still be there ({what})"));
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
    let findings = if n == 1 { "finding" } else { "findings" };
    let what = match plan.radius {
        Some(r) => format!(
            "Rounded the inside corners of {n} {findings} with R{}.",
            machinability_plugin::panel::mm(r)
        ),
        None => format!("Added draft for {n} {findings}."),
    };
    let skipped = match plan.skipped.len() {
        0 => String::new(),
        k => format!(" {k} left: no automatic fix."),
    };
    format!("{what}{skipped} Undo to go back.")
}
