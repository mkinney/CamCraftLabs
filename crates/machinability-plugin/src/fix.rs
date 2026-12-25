//! "Apply fix" in the plugin (CamCraftLabs#264): rounds the chosen MACH-SHARP-CORNER corners of
//! the open design with SolidCraft's own `solid.fillet`, then checks the changed design again.
//! SolidCraft makes one plugin call one undo step and rolls the whole call back when it fails
//! (SolidCraft 0.60.2 `docs/plugins.md`, "Plugins", first section), so one Undo takes a fix back.
//! Which corners fit is in room.rs, and which of them SolidCraft can round in partial.rs.
//! Provenance: our own code on the machinability crate's fix module (docs/decisions/264-apply-fix.md).

pub use crate::room::{Blocked, room};
use crate::text::{field_error, t, tf, tn};
use machinability::brep::Brep;
use machinability::fix::{self, Outcome, Pick, Target};
use machinability::geom::{V, len, sub};
use machinability::{Analysis, Settings};
use serde_json::{Value, json};

/// The file the fixed design is exported to, in the approved folder, for the check after.
pub const FIXED_FILE: &str = "machinability-fixed.step";

/// What the fix will do: the corners and the radius.
pub struct Plan {
    pub targets: Vec<Target>,
    pub radius: f64,
    pub before: Analysis,
    pub brep: Brep,
}

/// The parameters of the one `solid.fillet` command that rounds `targets` of the part `body`.
pub fn fillet(targets: &[Target], radius: f64, body: &str) -> Value {
    let script = fix::solidcraft_script(targets, radius);
    crate::onbody::on_body("solid.fillet", &script["commands"][0]["params"], body)
}

fn positive(params: &Value, key: &str) -> Result<Option<usize>, String> {
    match params.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(v) => match v.as_u64() {
            Some(0) => Ok(None),
            Some(n) => usize::try_from(n)
                .map(Some)
                .map_err(|_| field_error(key, t("error.number_large"))),
            None => Err(field_error(key, t("error.finding_number"))),
        },
    }
}

/// The findings the dialog or a tool call asks for: `finding` (one number), `like` (every
/// finding of that one's group, CamCraftLabs#263) or neither (all). 0 counts as not given.
pub fn pick(params: &Value) -> Result<Pick, String> {
    match (positive(params, "finding")?, positive(params, "like")?) {
        (Some(_), Some(_)) => Err(tf("error.not_both", &[("a", &"finding"), ("b", &"like")])),
        (Some(n), None) => Ok(Pick::Numbers(vec![n])),
        (None, Some(n)) => Ok(Pick::Like(n)),
        (None, None) => Ok(Pick::All),
    }
}

/// The radius: `radius` in mm, or the rule's default (1.3 x the smallest tool radius) when it
/// is left out or 0. At most 100 mm, as the CLI and the page.
pub fn radius(params: &Value, s: &Settings) -> Result<f64, String> {
    let r = match params.get("radius") {
        None | Some(Value::Null) => fix::default_radius(s),
        Some(v) => match v.as_f64() {
            Some(0.0) => fix::default_radius(s),
            Some(x) => x,
            None => return Err(field_error("radius", t("error.number_mm"))),
        },
    };
    if !(r.is_finite() && r > 0.0 && r <= 100.0) {
        return Err(field_error(
            "radius",
            &tf("error.above_zero", &[("max", &100)]),
        ));
    }
    Ok(r)
}

/// The finding number of a panel row id (`<n>|<faces>`, report::rows; `g<n>|...` and
/// `r<n>|...` for a problem and a rule of the list, list.rs: their first finding).
pub fn row_number(row: &str) -> Result<usize, String> {
    crate::list::kind(row)
        .map(|(_, n)| n)
        .ok_or_else(|| tf("error.row", &[("row", &row)]))
}

/// What a panel fix button takes for the chosen row (CamCraftLabs#309): a finding alone (or its
/// problem with **Fix all like chosen**), every finding of a problem, or, for the sharp-corner
/// rule's own row in `list` (the panel's list), every sharp corner. A problem is taken by the
/// finding numbers its row counts (the groups of CamCraftLabs#263, which also match severity and
/// reason), not by `Pick::Like`, whose key is wider; `Pick::Like` is left only for a list saved
/// without the numbers.
pub fn row_pick(row: &str, like: bool, list: Option<&crate::list::Model>) -> Result<Pick, String> {
    use crate::list::Kind;
    let n = row_number(row)?;
    let problem = || list.and_then(|m| crate::list::problem_numbers(m, row));
    Ok(match crate::list::kind(row) {
        Some((Kind::Finding, _)) if !like => Pick::Numbers(vec![n]),
        Some((Kind::Rule, _))
            if list.and_then(|m| crate::list::rule_of(m, row)) == Some(fix::SHARP_CORNER) =>
        {
            Pick::All
        }
        Some((Kind::Problem | Kind::Finding, _)) => problem().map_or(Pick::Like(n), Pick::Numbers),
        _ => Pick::Like(n),
    })
}

/// The status when the chosen row is a finding with no automatic fix: the fix area above the
/// list shows the rule's suggested changes instead (CamCraftLabs#309).
pub fn no_fix_status(plan_error: &str) -> Option<String> {
    fix::is_other_rule(plan_error).then(|| tf("status.no_fix", &[("reason", &plan_error)]))
}

/// Reads the exported design, rates it and finds the corners the pick takes.
pub fn plan(step_text: &str, s: &Settings, pick: &Pick, radius: f64) -> Result<Plan, String> {
    let brep = machinability_web::step::read(step_text)?;
    let before = machinability::analyze("design", &brep, s)?;
    let targets = fix::targets(&brep, &before, fix::SHARP_CORNER, pick)?;
    Ok(Plan {
        targets,
        radius,
        before,
        brep,
    })
}

/// How far the read-back volume may be from the fillets' exact volume: the page reader's mesh
/// of every round face lies within its deflection of the true surface (as the page's own fix,
/// machinability-web fillet.rs), plus rounding.
pub fn slack(before: &Brep, after: &Brep) -> f64 {
    let round = |b: &Brep| -> f64 {
        b.faces
            .iter()
            .filter(|f| f.kind != "plane")
            .map(|f| f.area * machinability_web::step::DEFLECTION)
            .sum()
    };
    round(before) + round(after) + 1e-6 * before.volume + 1e-3
}

/// Checks the design SolidCraft changed: every chosen corner is gone and the volume grew by
/// the fillets. On an error the plugin takes the fillet back.
pub fn check(p: &Plan, after_text: &str, s: &Settings) -> Result<Outcome, String> {
    let after_brep = machinability_web::step::read(after_text)
        .map_err(|e| tf("fix.unreadable", &[("reason", &e)]))?;
    let after = machinability::analyze("design", &after_brep, s)?;
    let o = fix::compare(&p.before, &after, &p.targets, p.radius);
    fix::accept(&o, &p.targets, slack(&p.brep, &after_brep))
        .map_err(|e| e.replace(fix::nothing_written(), t("fix.nothing_changed")))?;
    Ok(o)
}

/// The panel's status line after a fix, as the issue's example (CamCraftLabs#309): "Rounded 72
/// corners with R4. Score 39 → 91. Undo to go back."
pub fn status(o: &Outcome) -> String {
    tn(
        ("fix.rounded.one", "fix.rounded.other"),
        o.corners,
        &[
            ("radius", &crate::panel::mm(o.radius)),
            ("score", &score(o)),
        ],
    )
}

/// The end of a fix's status line: the score before and after, the new findings, and Undo.
pub(crate) fn score(o: &Outcome) -> String {
    let id = if o.new.is_empty() {
        "fix.score"
    } else {
        "fix.score_new"
    };
    tf(
        id,
        &[
            ("before", &format!("{:.0}", o.score_before)),
            ("after", &format!("{:.0}", o.score_after)),
            ("n", &o.new.len()),
        ],
    )
}

pub(crate) fn at_text(at: V) -> String {
    format!("({:.1}, {:.1}, {:.1})", at[0], at[1], at[2])
}

/// The chosen corners that SolidCraft's refusal names by a point on the edge, within 1e-3 mm:
/// 0.60.2 writes "at the edge at (30.000, -17.000, 25.000)"; `[x, y, z]`, the form the fix passes
/// to `solid.fillet`, is read too.
pub fn named(text: &str, targets: &[Target]) -> Vec<usize> {
    let mut points: Vec<V> = Vec::new();
    for part in text.split(['[', '(']).skip(1) {
        let inner = part.split([']', ')']).next().unwrap_or_default();
        let xs: Vec<f64> = inner
            .split(',')
            .filter_map(|x| x.trim().parse::<f64>().ok())
            .collect();
        if let [x, y, z] = xs[..] {
            points.push([x, y, z]);
        }
    }
    targets
        .iter()
        .filter(|t| points.iter().any(|p| len(sub(*p, t.at)) < 1e-3))
        .map(|t| t.number)
        .collect()
}

/// Corners the status line names in full; the rest by finding number.
const SHOWN: usize = 3;
/// Finding numbers the status line lists; the rest are counted.
const LISTED: usize = 20;
/// Bytes of a corner's reason the status line quotes; the reply has all of it.
const REASON_BYTES: usize = 200;
/// The longest plugin log message SolidCraft 0.60.2 takes, in bytes (its refusal in CI:
/// "plugin limit exceeded: log message length (1024 bytes)").
pub const LOG_BYTES: usize = 1024;

/// `text` cut to at most `max` bytes at a character boundary, with "..." when cut.
pub fn clip(text: &str, max: usize) -> String {
    if text.len() <= max {
        return text.to_string();
    }
    let mut end = max.saturating_sub(3);
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    format!("{}...", &text[..end])
}

/// Finding numbers as a short list: the first [`LISTED`], then how many more.
pub(crate) fn numbers(list: &[usize]) -> String {
    let shown: Vec<String> = list.iter().take(LISTED).map(|n| n.to_string()).collect();
    match list.len().checked_sub(LISTED) {
        Some(more) if more > 0 => tf("corner.more", &[("list", &shown.join(", ")), ("n", &more)]),
        _ => shown.join(", "),
    }
}

/// A fix that applies nothing (CamCraftLabs#310): the reply and the panel's status line, naming
/// the corners and why each cannot be rounded. `blocked` is every chosen corner: the ones found
/// by [`room`] and the ones SolidCraft refused (partial.rs).
pub fn refusal(radius: f64, blocked: &[Blocked]) -> (Value, String) {
    let n = blocked.len();
    // The status line names the first corners in full and the rest by number; the reply's
    // `refused` lists every one.
    let mut parts: Vec<String> = blocked
        .iter()
        .take(SHOWN)
        .map(|b| {
            let why = clip(&b.why, REASON_BYTES);
            tf(
                "corner.refused",
                &[("n", &b.number), ("place", &at_text(b.at)), ("why", &why)],
            )
        })
        .collect();
    if blocked.len() > SHOWN {
        let rest: Vec<usize> = blocked[SHOWN..].iter().map(|b| b.number).collect();
        parts.push(tf(
            "corner.more_refused",
            &[("n", &rest.len()), ("list", &numbers(&rest))],
        ));
    }
    let (head, details) = (
        tf(
            "fix.none",
            &[("n", &n), ("radius", &crate::room::short(radius))],
        ),
        parts.join("; "),
    );
    // The panel shows only the first rows: what to do about narrow walls comes first.
    let status = if blocked.iter().any(|b| b.wall.is_some()) {
        let what = crate::partial::left_text(blocked);
        tf(
            "fix.none_walls",
            &[("head", &head), ("what", &what), ("details", &details)],
        )
    } else {
        tf(
            "fix.none_details",
            &[("head", &head), ("details", &details)],
        )
    };
    let reply = json!({
        "applied": false,
        "rule": machinability::fix::SHARP_CORNER,
        "radius": radius,
        "corners": 0,
        "chosen": n,
        "refused": crate::partial::left_json(blocked),
        "status": status,
    });
    (reply, status)
}

/// The reply of a fix: what changed and the findings that are gone, still there and new.
pub fn reply(o: &Outcome) -> Value {
    let list = |l: &[fix::Line]| -> Vec<Value> {
        l.iter()
            .map(|x| json!({"rule_id": x.rule_id, "what": x.what}))
            .collect()
    };
    json!({
        "applied": true,
        "rule": o.rule,
        "radius": o.radius,
        "corners": o.corners,
        "score_before": o.score_before,
        "score_after": o.score_after,
        "verdict_after": o.verdict_after,
        "volume_added": o.volume_after - o.volume_before,
        "volume_expected": o.volume_expected,
        "gone_count": o.gone.len(),
        "kept_count": o.kept.len(),
        "new_count": o.new.len(),
        "gone": list(&o.gone),
        "kept": list(&o.kept),
        "new": list(&o.new),
        "status": status(o),
    })
}

/// The sharp inside corners the rating `rate` replied with still finds.
pub fn sharp_left(rating: &Value) -> u64 {
    rating
        .get("rules")
        .and_then(|r| r.get(machinability::fix::SHARP_CORNER))
        .and_then(Value::as_u64)
        .unwrap_or(0)
}
