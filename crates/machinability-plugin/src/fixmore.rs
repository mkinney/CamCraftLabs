//! The hole and radius fixes in the plugin (CamCraftLabs#312): through hole, shorter hole, nearest common drill and a small radius grown to the tool; and (CamCraftLabs#573) a round outside edge made a chamfer and a deep narrow slot widened to a common cutter. Each is one ordinary
//! SolidCraft command in one plugin call, so one Undo takes it back (SolidCraft 0.60.2
//! `docs/plugins.md`, first section: one successful plugin call is one undo step, a failed one
//! is rolled back). The design is checked again after the command, and the call fails (and so
//! changes nothing) when the finding is still there or the volume is not the fix's.
//! Provenance: our own code on the machinability crate's holefix module.

use machinability::Analysis;
use machinability::Settings;
use machinability::brep::Brep;
use machinability::chamferfix::{self, Bevel};
use machinability::fix::Outcome;
use machinability::geom::{Mesh, V, cross, len, sub};
use machinability::holefix::{self, Action, Edit, Round};
use serde_json::{Value, json};

/// The tool and dialog entry: `action` and `finding` (or `near`).
pub const TOOL_ENTRY: &str = "fix-finding";
/// How far `near` may be from a finding's point (or its hole's axis), mm.
pub const NEAR_PICK: f64 = 10.0;

/// The input schema of [`TOOL_ENTRY`]: the action, and the finding's number or a point near
/// it. Rating fields (as in `rate`) may be given too; the rest come from the saved settings.
pub fn schema() -> Value {
    let ids: Vec<&str> = Action::ALL.iter().map(|a| a.id()).collect();
    json!({"type": "object", "additionalProperties": true, "required": ["action"],
    "properties": {
        "action": {"type": "string", "title": "Fix", "enum": ids},
        "finding": {"type": "integer", "title": "Finding number (0 = the one nearest the point)",
                    "default": 0, "minimum": 0},
        "near": {"type": "array", "title": "A point near the finding, mm", "unit": "mm",
                 "items": {"type": "number"}, "minItems": 3, "maxItems": 3}
    }})
}

/// The panel entry of an action's button: `fix-<id>`.
pub fn entry(a: Action) -> String {
    format!("fix-{}", a.id())
}

/// The action of a panel entry `fix-<id>`.
pub fn action_of_entry(name: &str) -> Option<Action> {
    name.strip_prefix("fix-").and_then(Action::parse)
}

/// The `action` parameter of the tool entry.
pub fn action(params: &Value) -> Result<Action, String> {
    let ids: Vec<&str> = Action::ALL.iter().map(|a| a.id()).collect();
    params
        .get("action")
        .and_then(Value::as_str)
        .and_then(Action::parse)
        .ok_or_else(|| format!("action: give one of {}", ids.join(", ")))
}

/// Which finding a call names.
#[derive(Debug, Clone, PartialEq)]
pub enum Which {
    Number(usize),
    Near(V),
}

/// `finding` (a number from 1) or `near` ([x, y, z] in mm: the finding of the action's rules
/// nearest that point), not both.
pub fn which(params: &Value) -> Result<Which, String> {
    let n = params
        .get("finding")
        .filter(|v| !v.is_null() && v.as_u64() != Some(0));
    let p = params.get("near").filter(|v| !v.is_null());
    match (n, p) {
        (Some(_), Some(_)) => Err("give finding or near, not both".into()),
        (Some(v), None) => v
            .as_u64()
            .and_then(|n| usize::try_from(n).ok())
            .map(Which::Number)
            .ok_or_else(|| "finding: give a finding number (1, 2, ...)".into()),
        (None, Some(v)) => {
            let xs: Vec<f64> = v
                .as_array()
                .map(|a| a.iter().filter_map(Value::as_f64).collect())
                .unwrap_or_default();
            match xs[..] {
                [x, y, z] if xs.iter().all(|c| c.is_finite()) => Ok(Which::Near([x, y, z])),
                _ => Err("near: give a point [x, y, z] in mm".into()),
            }
        }
        (None, None) => Err("give finding (a number) or near ([x, y, z] in mm)".into()),
    }
}

/// The finding number `which` names among the findings of `rules`. A hole's finding is near a
/// point on its axis.
pub fn number(a: &Analysis, brep: &Brep, which: &Which, rules: &[&str]) -> Result<usize, String> {
    let p = match which {
        Which::Number(n) => return Ok(*n),
        Which::Near(p) => *p,
    };
    let mut best: Option<(f64, usize)> = None;
    for (i, (f, m)) in a.report.findings.iter().zip(&a.marks).enumerate() {
        if !rules.contains(&f.rule_id.as_str()) {
            continue;
        }
        let axis = m
            .faces
            .first()
            .and_then(|k| brep.faces.get(*k))
            .and_then(|face| face.axis.filter(|_| f.rule_id.starts_with("MACH-HOLE")));
        let d = match axis {
            Some(x) => len(cross(sub(p, m.at), machinability::geom::unit(x))),
            None => len(sub(p, m.at)),
        };
        if d <= NEAR_PICK && best.is_none_or(|(b, _)| d < b) {
            best = Some((d, i + 1));
        }
    }
    best.map(|(_, n)| n).ok_or_else(|| {
        format!(
            "no {} finding within {NEAR_PICK} mm of ({:.1}, {:.1}, {:.1})",
            rules.join(" or "),
            p[0],
            p[1],
            p[2]
        )
    })
}

/// What a fix will do: an edit ready to run, or a radius or a round edge whose Fillet feature
/// the plugin must find first.
#[derive(Debug, Clone)]
pub enum Planned {
    Edit(Box<Edit>),
    Round(Box<Round>),
    Bevel(Box<Bevel>),
}

pub fn plan(
    brep: &Brep,
    a: &Analysis,
    n: usize,
    act: Action,
    s: &Settings,
) -> Result<Planned, String> {
    if act == Action::GrowRadius {
        return holefix::round(brep, a, n, s).map(|r| Planned::Round(Box::new(r)));
    }
    if act == Action::Chamfer {
        return chamferfix::bevel(brep, a, n, s).map(|b| Planned::Bevel(Box::new(b)));
    }
    holefix::plan(brep, a, &Mesh::from_brep(brep), n, act, s).map(|e| Planned::Edit(Box::new(e)))
}

/// The Fillet feature to edit, from the replies of `inspect.face_kernel_info` (its `made_by`)
/// and `timeline.inspect` of that feature: its id and name, or why the radius cannot be grown.
pub fn fillet_feature(made_by: &Value, inspected: &Value) -> Result<(Value, String), String> {
    let id = made_by.get("id").filter(|v| !v.is_null()).ok_or(
        "SolidCraft does not say which feature made this radius (a body imported from STEP has no features); change the radius where it was made",
    )?;
    let name = inspected
        .get("name")
        .or_else(|| made_by.get("name"))
        .and_then(Value::as_str)
        .unwrap_or("?")
        .to_string();
    let kind = inspected.get("type").and_then(Value::as_str).unwrap_or("");
    let type_name = inspected
        .get("type_name")
        .and_then(Value::as_str)
        .unwrap_or(kind);
    if kind != "fillet" {
        return Err(format!(
            "the radius was made by the {type_name} feature \"{name}\", not by a Fillet feature; change the radius in that feature"
        ));
    }
    if inspected.get("suppressed") == Some(&Value::Bool(true))
        || inspected.get("rolled_back") == Some(&Value::Bool(true))
    {
        return Err(format!(
            "the Fillet feature \"{name}\" is suppressed or rolled back"
        ));
    }
    let def = inspected.get("definition").unwrap_or(&Value::Null);
    if def
        .get("edge_radii")
        .and_then(Value::as_array)
        .is_some_and(|a| !a.is_empty())
    {
        return Err(format!(
            "the Fillet feature \"{name}\" gives its edges their own radii; change this edge's radius there"
        ));
    }
    if def
        .get("style")
        .is_some_and(|s| !s.is_null() && s != "constant")
    {
        return Err(format!(
            "the Fillet feature \"{name}\" is not a constant-radius fillet; change it there"
        ));
    }
    Ok((id.clone(), name))
}

/// The parameters of a Chamfer feature on the edges of the Fillet feature `name` (its
/// `timeline.inspect` reply): its `edges`, and its `body` and `tangent_chain` when it has them.
/// The chamfer's distance is set by the fix (chamferfix::bevel_edit).
pub fn chamfer_params(inspected: &Value, name: &str) -> Result<Value, String> {
    let def = inspected.get("definition").unwrap_or(&Value::Null);
    if def
        .get("type")
        .and_then(Value::as_str)
        .is_some_and(|t| t != "constant")
    {
        return Err(format!(
            "the Fillet feature \"{name}\" is not a constant-radius fillet; make the chamfer there by hand"
        ));
    }
    let edges = def
        .get("edges")
        .filter(|e| e.as_array().is_some_and(|a| !a.is_empty()))
        .ok_or_else(|| {
            format!(
                "the Fillet feature \"{name}\" picks faces, not edges, so a Chamfer cannot take them; make the chamfer by hand"
            )
        })?;
    let mut out = json!({ "edges": edges });
    for k in ["body", "tangent_chain"] {
        if let Some(v) = def.get(k).filter(|v| !v.is_null()) {
            out[k] = v.clone();
        }
    }
    Ok(out)
}

/// A `timeline.edit` or `timeline.redefine` reply that lists features which now fail, or says
/// that the feature is after the timeline marker (so the change is not built): the edit must be
/// taken back.
pub fn failing(reply: &Value) -> Option<String> {
    if reply.get("rolled_back") == Some(&Value::Bool(true)) {
        return Some(
            "the feature is after the timeline marker, so the change is not built; move the marker to the end and try again"
                .into(),
        );
    }
    let list = reply.get("failing").and_then(Value::as_array)?;
    (!list.is_empty()).then(|| {
        format!(
            "the edit makes other features fail: {}",
            Value::Array(list.clone())
        )
    })
}

/// Checks the design SolidCraft changed (see [`holefix::accept`]); an error fails the call, so
/// SolidCraft rolls the change back.
pub fn check(
    e: &Edit,
    before_brep: &Brep,
    before: &Analysis,
    after_text: &str,
    s: &Settings,
) -> Result<Outcome, String> {
    let after_brep = machinability_web::step::read(after_text)
        .map_err(|x| format!("the changed design does not read back: {x}; nothing was changed"))?;
    let after = machinability::analyze("design", &after_brep, s)?;
    let grown = after.volume - before.volume;
    holefix::accept(
        e,
        before,
        &after,
        grown,
        crate::fix::slack(before_brep, &after_brep),
    )
}

/// The panel's status line after a fix.
pub fn status(e: &Edit, o: &Outcome) -> String {
    format!(
        "Finding {}: {}: {} finding(s) gone, {} left, {} new. Undo takes it back.",
        e.number,
        e.text,
        o.gone.len(),
        o.kept.len(),
        o.new.len()
    )
}

/// A fix that applies nothing: the reply and the panel's status line.
pub fn refusal(act: Action, number: Option<usize>, why: &str) -> (Value, String) {
    let status = format!(
        "{} not applied: {}. The design is as it was.",
        act.title(),
        crate::fix::clip(why, 400)
    );
    let reply = json!({
        "applied": false,
        "action": act.id(),
        "finding": number,
        "why": why,
        "status": status,
    });
    (reply, status)
}

/// The reply of a fix that was applied.
pub fn reply(e: &Edit, o: &Outcome) -> Value {
    let list = |l: &[machinability::fix::Line]| -> Vec<Value> {
        l.iter()
            .map(|x| json!({"rule_id": x.rule_id, "what": x.what}))
            .collect()
    };
    json!({
        "applied": true,
        "action": e.action.id(),
        "rule": e.rule,
        "finding": e.number,
        "text": e.text,
        "score_before": o.score_before,
        "score_after": o.score_after,
        "verdict_after": o.verdict_after,
        "volume_change": o.volume_after - o.volume_before,
        "volume_expected": e.volume_change,
        "gone_count": o.gone.len(),
        "kept_count": o.kept.len(),
        "new_count": o.new.len(),
        "gone": list(&o.gone),
        "kept": list(&o.kept),
        "new": list(&o.new),
        "status": status(e, o),
    })
}

#[path = "fixmore_hints.rs"]
mod hints;
pub use hints::{LINE_BYTES, fix_lines};
