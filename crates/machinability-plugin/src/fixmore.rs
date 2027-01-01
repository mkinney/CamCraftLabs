//! The hole and radius fixes in the plugin (CamCraftLabs#312): through hole, shorter hole, nearest common drill and a small radius grown to the tool; and (CamCraftLabs#573) a round outside edge made a chamfer and a deep narrow slot widened to a common cutter. Each is one ordinary
//! SolidCraft command in one plugin call, so one Undo takes it back (SolidCraft 0.60.2
//! `docs/plugins.md`, first section: one successful plugin call is one undo step, a failed one
//! is rolled back). The design is checked again after the command, and the call fails (and so
//! changes nothing) when the finding is still there or the volume is not the fix's.
//! Provenance: our own code on the machinability crate's holefix module.

use crate::placed::Part;
use crate::text::{field_error, t, tf};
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
        "action": {"type": "string", "title": t("field.action"), "enum": ids},
        "finding": {"type": "integer", "title": t("field.finding_near"),
                    "default": 0, "minimum": 0},
        "near": {"type": "array", "title": t("field.near"), "unit": "mm",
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
        .ok_or_else(|| field_error("action", &tf("error.one_of", &[("ids", &ids.join(", "))])))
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
        (Some(_), Some(_)) => Err(tf("error.not_both", &[("a", &"finding"), ("b", &"near")])),
        (Some(v), None) => v
            .as_u64()
            .and_then(|n| usize::try_from(n).ok())
            .map(Which::Number)
            .ok_or_else(|| field_error("finding", t("error.finding_number"))),
        (None, Some(v)) => {
            let xs: Vec<f64> = v
                .as_array()
                .map(|a| a.iter().filter_map(Value::as_f64).collect())
                .unwrap_or_default();
            match xs[..] {
                [x, y, z] if xs.iter().all(|c| c.is_finite()) => Ok(Which::Near([x, y, z])),
                _ => Err(field_error("near", t("error.point"))),
            }
        }
        (None, None) => Err(t("error.which").into()),
    }
}

/// The finding number `which` names among the findings of `rules`. A hole's finding is near a
/// point on its axis.
pub fn number(a: &Analysis, brep: &Brep, which: &Which, rules: &[&str]) -> Result<usize, String> {
    nearest(a, brep, which, rules, |_, p| p)
}

/// [`number`] for a part that is rated in its own axes: `near` is a point of the design.
pub fn number_in(
    a: &Analysis,
    part: &Part,
    which: &Which,
    rules: &[&str],
) -> Result<usize, String> {
    nearest(a, &part.brep, which, rules, |face, p| {
        part.point_in(face, p)
    })
}

fn nearest(
    a: &Analysis,
    brep: &Brep,
    which: &Which,
    rules: &[&str],
    inside: impl Fn(Option<usize>, V) -> V,
) -> Result<usize, String> {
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
        let p = inside(m.faces.first().copied(), p);
        let d = match axis {
            Some(x) => len(cross(sub(p, m.at), machinability::geom::unit(x))),
            None => len(sub(p, m.at)),
        };
        if d <= NEAR_PICK && best.is_none_or(|(b, _)| d < b) {
            best = Some((d, i + 1));
        }
    }
    best.map(|(_, n)| n).ok_or_else(|| {
        let rules = rules.join(&format!(" {} ", t("error.none_near.or")));
        tf(
            "error.none_near",
            &[
                ("rules", &rules),
                ("distance", &NEAR_PICK),
                ("point", &crate::fix::at_text(p)),
            ],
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
    let id = made_by
        .get("id")
        .filter(|v| !v.is_null())
        .ok_or(t("fillet.unknown"))?;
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
        return Err(tf(
            "fillet.other_feature",
            &[("kind", &type_name), ("name", &name)],
        ));
    }
    if inspected.get("suppressed") == Some(&Value::Bool(true))
        || inspected.get("rolled_back") == Some(&Value::Bool(true))
    {
        return Err(tf("fillet.suppressed", &[("name", &name)]));
    }
    let def = inspected.get("definition").unwrap_or(&Value::Null);
    if def
        .get("edge_radii")
        .and_then(Value::as_array)
        .is_some_and(|a| !a.is_empty())
    {
        return Err(tf("fillet.own_radii", &[("name", &name)]));
    }
    if def
        .get("style")
        .is_some_and(|s| !s.is_null() && s != "constant")
    {
        return Err(tf("fillet.not_constant", &[("name", &name)]));
    }
    Ok((id.clone(), name))
}

/// The `timeline.edit` that grows radius `r` in its Fillet feature, from the same two replies, or
/// why there is none: a size that a parameter may drive gets no number (driven.rs).
pub fn grow_edit(r: &Round, made_by: &Value, inspected: &Value) -> Result<Edit, String> {
    let (id, name) = fillet_feature(made_by, inspected)?;
    crate::driven::plain_radius(inspected, &name)?;
    Ok(holefix::round_edit(r, &id, &name))
}

/// Whether the Fillet feature `name` (its `timeline.inspect` reply) can become a Chamfer feature,
/// or why not: a constant radius on picked edges. What else SolidCraft's `solid.convert_blend`
/// does not take it refuses itself, with its reason, and the design stays as it was.
pub fn chamferable(inspected: &Value, name: &str) -> Result<(), String> {
    let def = inspected.get("definition").unwrap_or(&Value::Null);
    if def
        .get("type")
        .and_then(Value::as_str)
        .is_some_and(|t| t != "constant")
    {
        return Err(tf("fillet.chamfer_not_constant", &[("name", &name)]));
    }
    def.get("edges")
        .filter(|e| e.as_array().is_some_and(|a| !a.is_empty()))
        .map(|_| ())
        .ok_or_else(|| tf("fillet.chamfer_faces", &[("name", &name)]))
}

/// A `timeline.edit` or `solid.convert_blend` reply that lists features which now fail, or says
/// that the feature is after the timeline marker (so the change is not built): the edit must be
/// taken back.
pub fn failing(reply: &Value) -> Option<String> {
    if reply.get("rolled_back") == Some(&Value::Bool(true)) {
        return Some(t("fix.after_marker").into());
    }
    let list = reply.get("failing").and_then(Value::as_array)?;
    (!list.is_empty()).then(|| {
        tf(
            "fix.others_fail",
            &[("features", &Value::Array(list.clone()))],
        )
    })
}

/// What SolidCraft warns of in the reply of a `solid.convert_blend`: a setting of the fillet that
/// the chamfer does not have (`warnings`, SolidCraft 0.78.0 `crates/engine/src/cmd/edit.rs`).
pub fn warned(command: &str, reply: &Value) -> Option<String> {
    let list = reply.get("warnings").and_then(Value::as_array)?;
    let said: Vec<&str> = list.iter().filter_map(Value::as_str).collect();
    (command == "solid.convert_blend" && !said.is_empty()).then(|| {
        tf(
            "fix.command_said",
            &[("command", &command), ("reason", &said.join("; "))],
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
        .map_err(|x| tf("fix.unreadable", &[("reason", &x)]))?;
    check_part(e, before_brep, before, &after_brep, s)
}

/// [`check`] for a part that is read.
pub fn check_part(
    e: &Edit,
    before_brep: &Brep,
    before: &Analysis,
    after_brep: &Brep,
    s: &Settings,
) -> Result<Outcome, String> {
    let after = machinability::analyze("design", after_brep, s)?;
    let grown = after.volume - before.volume;
    holefix::accept(
        e,
        before,
        &after,
        grown,
        crate::fix::slack(before_brep, after_brep),
    )
}

/// The panel's status line after a fix, with what SolidCraft [`warned`] of.
pub fn status(e: &Edit, o: &Outcome, warned: Option<&str>) -> String {
    let done = tf(
        "fix.done",
        &[
            ("n", &e.number),
            ("what", &e.text),
            ("gone", &o.gone.len()),
            ("left", &o.kept.len()),
            ("new", &o.new.len()),
        ],
    );
    match warned {
        Some(why) => format!("{done} ({why})"),
        None => done,
    }
}

/// A fix that applies nothing: the reply and the panel's status line.
pub fn refusal(act: Action, number: Option<usize>, why: &str) -> (Value, String) {
    let status = tf(
        "fix.not_applied",
        &[("fix", &act.title()), ("why", &crate::fix::clip(why, 400))],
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
pub fn reply(e: &Edit, o: &Outcome, warned: Option<&str>) -> Value {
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
        "status": status(e, o, warned),
    })
}

#[path = "fixmore_hints.rs"]
mod hints;
pub use hints::{LINE_BYTES, fix_lines};
