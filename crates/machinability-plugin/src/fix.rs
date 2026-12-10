//! "Apply fix" in the plugin (CamCraftLabs#264): rounds the chosen MACH-SHARP-CORNER corners of
//! the open design with SolidCraft's own `solid.fillet`, then checks the changed design again.
//! SolidCraft makes one plugin call one undo step and rolls the whole call back when it fails
//! (SolidCraft 0.60.2 `docs/plugins.md`, "Plugins", first section), so `check` failing leaves the
//! design as it was, and one Undo takes a fix back.
//! Provenance: our own code on the machinability crate's fix module (docs/decisions/264-apply-fix.md).

use machinability::brep::Brep;
use machinability::fix::{self, Outcome, Pick, Target};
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

/// The finding number of a panel row id (`<n>|<faces>`, report::rows).
pub fn row_number(row: &str) -> Result<usize, String> {
    row.split_once('|')
        .and_then(|(n, _)| n.parse::<usize>().ok())
        .filter(|n| *n > 0)
        .ok_or_else(|| format!("row `{row}` is not a finding of this panel; rate the design again"))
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

/// The panel's status line after a fix.
pub fn status(o: &Outcome) -> String {
    format!(
        "{} corner(s) rounded with R{}: {} finding(s) gone, {} left, {} new. Undo takes it back.",
        o.corners,
        o.radius,
        o.gone.len(),
        o.kept.len(),
        o.new.len()
    )
}

/// The `changed` listener's reply and the panel's new status line (none: leave it), from the
/// stored rating and the design's token now. A rating is stored as the design's token; after a
/// fix, as `{"after_fix": <token before the fix>, "status": ...}`, because SolidCraft gives the
/// design its new token only when it commits the fix, and a listener may not store anything
/// (SolidCraft 0.60.2 `docs/plugins.md`, "Per-user settings": `set` is refused from read entries).
/// So after a fix the panel keeps the fix's result and says to rate again after other changes.
pub fn freshness(rated: &Value, now: &Value) -> (Value, Option<String>) {
    if let Some(before) = rated.get("after_fix") {
        if now == before {
            return (json!({"rated": true, "stale": false}), None);
        }
        let status = rated["status"].as_str().unwrap_or_default();
        let text = format!("{status} Press Rate again after any other change.");
        return (
            json!({"rated": true, "stale": Value::Null, "after_fix": true}),
            Some(text),
        );
    }
    if now == rated {
        return (json!({"rated": true, "stale": false}), None);
    }
    let text = "The design has changed since this rating: press Rate again.";
    (json!({"rated": true, "stale": true}), Some(text.into()))
}

/// The reply of a fix: what changed and the findings that are gone, still there and new.
pub fn reply(o: &Outcome) -> Value {
    let list = |l: &[fix::Line]| -> Vec<Value> {
        l.iter()
            .map(|x| json!({"rule_id": x.rule_id, "what": x.what}))
            .collect()
    };
    json!({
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
