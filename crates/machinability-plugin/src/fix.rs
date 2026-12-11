//! "Apply fix" in the plugin (CamCraftLabs#264): rounds the chosen MACH-SHARP-CORNER corners of
//! the open design with SolidCraft's own `solid.fillet`, then checks the changed design again.
//! SolidCraft makes one plugin call one undo step and rolls the whole call back when it fails
//! (SolidCraft 0.60.2 `docs/plugins.md`, "Plugins", first section), so `check` failing leaves the
//! design as it was, and one Undo takes a fix back.
//! Provenance: our own code on the machinability crate's fix module (docs/decisions/264-apply-fix.md).

use machinability::brep::Brep;
use machinability::fix::{self, Outcome, Pick, Target};
use machinability::geom::{V, cross, len, sub, unit};
use machinability::{Analysis, Settings};
use serde_json::{Value, json};

/// The file the fixed design is exported to, in the approved folder, for the check after.
pub const FIXED_FILE: &str = "machinability-fixed.step";

/// What the fix will do: the corners, the radius and the `solid.fillet` parameters.
pub struct Plan {
    pub targets: Vec<Target>,
    pub radius: f64,
    /// The parameters of the one `solid.fillet` command.
    pub fillet: Value,
    pub before: Analysis,
    pub brep: Brep,
}

fn positive(params: &Value, key: &str) -> Result<Option<usize>, String> {
    match params.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(v) => match v.as_u64() {
            Some(0) => Ok(None),
            Some(n) => usize::try_from(n)
                .map(Some)
                .map_err(|_| format!("{key}: too large")),
            None => Err(format!("{key}: give a finding number (1, 2, ...)")),
        },
    }
}

/// The findings the dialog or a tool call asks for: `finding` (one number), `like` (every
/// finding of that one's group, CamCraftLabs#263) or neither (all). 0 counts as not given.
pub fn pick(params: &Value) -> Result<Pick, String> {
    match (positive(params, "finding")?, positive(params, "like")?) {
        (Some(_), Some(_)) => Err("give finding or like, not both".into()),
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
            None => return Err("radius: give a number in mm".into()),
        },
    };
    if !(r.is_finite() && r > 0.0 && r <= 100.0) {
        return Err("radius: give a number above 0 and at most 100 mm".into());
    }
    Ok(r)
}

/// The finding number of a panel row id (`<n>|<faces>`, report::rows; `g<n>|...` and
/// `r<n>|...` for a problem and a rule of the list, list.rs: their first finding).
pub fn row_number(row: &str) -> Result<usize, String> {
    crate::list::kind(row)
        .map(|(_, n)| n)
        .ok_or_else(|| format!("row `{row}` is not a finding of this panel; rate the design again"))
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
    plan_error
        .contains(&format!(", not {}", fix::SHARP_CORNER))
        .then(|| {
            format!(
                "No automatic fix for the chosen finding ({plan_error}); its suggested changes are above the findings list."
            )
        })
}

/// Reads the exported design, rates it and finds the corners the pick takes.
pub fn plan(step_text: &str, s: &Settings, pick: &Pick, radius: f64) -> Result<Plan, String> {
    let brep = machinability_web::step::read(step_text)?;
    let before = machinability::analyze("design", &brep, s)?;
    let targets = fix::targets(&brep, &before, fix::SHARP_CORNER, pick)?;
    let script = fix::solidcraft_script(&targets, radius);
    let fillet = script["commands"][0]["params"].clone();
    Ok(Plan {
        targets,
        radius,
        fillet,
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
/// the fillets. An error means the plugin call fails, so SolidCraft rolls the change back.
pub fn check(p: &Plan, after_text: &str, s: &Settings) -> Result<Outcome, String> {
    let after_brep = machinability_web::step::read(after_text)
        .map_err(|e| format!("the changed design does not read back: {e}; nothing was changed"))?;
    let after = machinability::analyze("design", &after_brep, s)?;
    let o = fix::compare(&p.before, &after, &p.targets, p.radius);
    fix::accept(&o, &p.targets, slack(&p.brep, &after_brep))
        .map_err(|e| e.replace("nothing was written", "nothing was changed"))?;
    Ok(o)
}

/// The panel's status line after a fix, as the issue's example (CamCraftLabs#309): "Rounded 72
/// corners with R4. Score 39 → 91. Undo to go back."
pub fn status(o: &Outcome) -> String {
    let new = if o.new.is_empty() {
        String::new()
    } else {
        format!(" {} new finding(s).", o.new.len())
    };
    format!(
        "Rounded {} corner{} with R{}. Score {:.0} → {:.0}.{new} Undo to go back.",
        o.corners,
        if o.corners == 1 { "" } else { "s" },
        crate::panel::mm(o.radius),
        o.score_before,
        o.score_after,
    )
}

/// A corner the fix cannot round, and why.
#[derive(Debug, Clone, PartialEq)]
pub struct Blocked {
    pub number: usize,
    pub at: V,
    pub why: String,
}

fn at_text(at: V) -> String {
    format!("({:.1}, {:.1}, {:.1})", at[0], at[1], at[2])
}

/// The corners whose walls are too narrow for the radius (CamCraftLabs#310). A fillet of radius
/// `r` in a corner takes `r` of each of the corner's two walls, measured across the wall from
/// the corner edge, so a flat wall with `k` of the chosen corners on it (at most 2, one at each
/// end) must be at least `k * r` wide. Plane geometry; a curved wall is left to SolidCraft.
pub fn room(brep: &Brep, targets: &[Target], r: f64) -> Vec<Blocked> {
    let mut out = Vec::new();
    for t in targets {
        let Some(edge) = brep.edges.iter().find(|e| {
            e.faces.len() == 2
                && t.faces.iter().all(|f| e.faces.contains(f))
                && len(sub(e.mid, t.at)) < 1e-3
        }) else {
            continue;
        };
        let along = unit(sub(edge.b, edge.a));
        for &f in &t.faces {
            let Some(face) = brep.faces.get(f).filter(|x| x.kind == "plane") else {
                continue;
            };
            let across = unit(cross(face.normal, along));
            if !across.iter().all(|c| c.is_finite()) {
                continue;
            }
            let width = brep.extent(face, across);
            let k = targets
                .iter()
                .filter(|o| o.faces.contains(&f))
                .count()
                .min(2);
            let need = r * k as f64;
            if width < need - 1e-6 {
                let fillets = if k == 1 {
                    format!("a fillet of R{r} needs {need:.2} mm")
                } else {
                    format!("the {k} fillets of R{r} at its ends need {need:.2} mm")
                };
                out.push(Blocked {
                    number: t.number,
                    at: t.at,
                    why: format!("its wall is {width:.2} mm wide and {fillets}"),
                });
                break;
            }
        }
    }
    out
}

/// The chosen corners that SolidCraft's refusal names by a point on the edge (`[x, y, z]`, the
/// form the fix passes to `solid.fillet`), within 1e-3 mm.
pub fn named(text: &str, targets: &[Target]) -> Vec<usize> {
    let mut points: Vec<V> = Vec::new();
    for part in text.split('[').skip(1) {
        let Some((inner, _)) = part.split_once(']') else {
            continue;
        };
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
/// Bytes of SolidCraft's refusal the status line quotes; the reply has all of it.
const REASON_BYTES: usize = 300;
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
fn numbers(list: &[usize]) -> String {
    let shown: Vec<String> = list.iter().take(LISTED).map(|n| n.to_string()).collect();
    match list.len().checked_sub(LISTED) {
        Some(more) if more > 0 => format!("{} and {more} more", shown.join(", ")),
        _ => shown.join(", "),
    }
}

/// A fix that applies nothing (CamCraftLabs#310): the reply and the panel's status line, naming
/// each corner that stopped it and why. `blocked` are the corners found by [`room`]; `refused`
/// is SolidCraft's reason when its `solid.fillet` refused the corners together.
pub fn refusal(p: &Plan, blocked: &[Blocked], refused: Option<&str>) -> (Value, String) {
    let n = p.targets.len();
    let mut corners: Vec<Value> = blocked
        .iter()
        .map(|b| json!({"finding": b.number, "at": b.at, "why": b.why}))
        .collect();
    // The status line names the first corners in full and the rest by number; the reply's
    // `refused` lists every one.
    let mut parts: Vec<String> = blocked
        .iter()
        .take(SHOWN)
        .map(|b| format!("finding {} at {}: {}", b.number, at_text(b.at), b.why))
        .collect();
    if blocked.len() > SHOWN {
        let rest: Vec<usize> = blocked[SHOWN..].iter().map(|b| b.number).collect();
        parts.push(format!(
            "{} more do not fit (findings {})",
            rest.len(),
            numbers(&rest)
        ));
    }
    if let Some(reason) = refused {
        let named = named(reason, &p.targets);
        let which = if named.is_empty() {
            let all: Vec<usize> = p.targets.iter().map(|t| t.number).collect();
            format!(
                "SolidCraft did not name the corner; it refused finding(s) {} together. Fix them one at a time with Fix chosen to find it",
                numbers(&all)
            )
        } else {
            format!("finding(s) {}", numbers(&named))
        };
        for t in p.targets.iter().filter(|t| named.contains(&t.number)) {
            corners.push(json!({"finding": t.number, "at": t.at, "why": reason}));
        }
        parts.push(format!(
            "{which}: SolidCraft's fillet said: {}",
            clip(reason, REASON_BYTES)
        ));
    }
    let status = format!(
        "Rounded none of the {n} corner(s) with R{}: {}. The design is as it was.",
        p.radius,
        parts.join("; ")
    );
    let reply = json!({
        "applied": false,
        "rule": machinability::fix::SHARP_CORNER,
        "radius": p.radius,
        "corners": 0,
        "chosen": n,
        "refused": corners,
        "solidcraft": refused,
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
