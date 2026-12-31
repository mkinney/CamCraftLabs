//! "Apply fix" on the page (CamCraftLabs#264): rounds the chosen MACH-SHARP-CORNER corners of a
//! STEP file with the page's own exact fillet (fillet.rs), checks the changed part again and
//! gives the changed STEP with the findings that are gone. Nothing is given unless the changed
//! part passes the checks. Provenance: our own code on the machinability crate's fix module.

use crate::report::{answer, error, in_language, settings};
use crate::{fillet, step};
use machinability::fix::{self, Pick};
use serde::Deserialize;
use serde_json::{Value, json};

/// What the page asks for; the fields are those of the CLI's `fix` command.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    /// The analysis options (report.rs `Options`), as for `analyze`.
    #[serde(default)]
    pub options: Option<Value>,
    pub rule: String,
    /// mm; default 1.3 x the smallest tool radius.
    pub radius: Option<f64>,
    /// Finding numbers from 1; none and no `like` means every finding of the rule.
    pub findings: Option<Vec<usize>>,
    /// Every finding of the same group as this one.
    pub like: Option<usize>,
    /// The time stamp of the STEP header (the page has the clock, the module has none).
    pub stamp: Option<String>,
}

fn pick(r: &Request) -> Result<Pick, String> {
    match (&r.findings, r.like) {
        (Some(_), Some(_)) => Err("give findings or like, not both".into()),
        (Some(n), None) if !n.is_empty() => Ok(Pick::Numbers(n.clone())),
        (_, Some(n)) => Ok(Pick::Like(n)),
        _ => Ok(Pick::All),
    }
}

fn run(name: &str, text: &str, request: &str) -> Result<Value, String> {
    let r: Request = serde_json::from_str(request).map_err(|e| format!("fix request: {e}"))?;
    let options = r.options.as_ref().map(Value::to_string).unwrap_or_default();
    in_language(&options, || fixed(name, text, &r, &options))
}

fn fixed(name: &str, text: &str, r: &Request, options: &str) -> Result<Value, String> {
    let s = settings(options)?;
    let pick = pick(r)?;
    let radius = r.radius.unwrap_or_else(|| fix::default_radius(&s));
    if !(radius.is_finite() && radius > 0.0 && radius <= 100.0) {
        return Err("the radius must be above 0 and at most 100 mm".into());
    }
    let before_brep = step::read(text)?;
    let before = machinability::analyze(name, &before_brep, &s)?;
    let mut targets = fix::targets(&before_brep, &before, &r.rule, &pick)?;
    // The page's fillet is for two flat walls: "all" leaves a corner beside a round wall in the list.
    // One that is chosen, by its number or with all like it, is refused with the reason
    // (CamCraftLabs#1635).
    if pick == Pick::All && targets.iter().any(|t| t.round.is_none()) {
        targets.retain(|t| t.round.is_none());
    }
    let corners: Vec<_> = targets.iter().map(|t| t.at).collect();
    let stamp = r.stamp.as_deref().unwrap_or("1970-01-01T00:00:00");
    let done = match fillet::fillet(text, &before_brep, &corners, radius, stamp) {
        Ok(done) => done,
        Err(e) => return Ok(refused(&e, text, &before_brep, &corners, radius)),
    };
    let after = machinability::analyze(name, &done.brep, &s)?;
    let outcome = fix::compare(&before, &after, &targets, radius);
    fix::accept(&outcome, &targets, done.slack)?;
    let fixes = machinability::holefix::offers(&done.brep, &after, &s);
    let mut out = answer(&done.brep, &done.step, after);
    out["fixes"] = json!(fixes);
    out["step"] = Value::String(done.step);
    out["outcome"] = json!(outcome);
    findings::bidi::answer(&mut out, machinability::text::language());
    Ok(out)
}

/// The step of the Corner radius field; an offered radius is a multiple of it.
const RADIUS_STEP: f64 = 0.05;

/// A refused fillet (CamCraftLabs#334). When the radius was too large for the walls, the answer
/// names the radius tried (`radius_tried`) and the largest one that fits (`radius_fits`: the
/// largest multiple of `RADIUS_STEP` under the limit, or null when none fits), so that the page
/// can offer it in one click. Any other refusal is the reason alone.
fn refused(
    e: &str,
    text: &str,
    brep: &machinability::brep::Brep,
    corners: &[machinability::geom::V],
    radius: f64,
) -> Value {
    let Ok(limit) = fillet::largest_radius(text, brep, corners) else {
        return json!({ "ok": false, "error": e });
    };
    if radius < limit {
        return json!({ "ok": false, "error": e });
    }
    // Strictly under the limit: at the limit a wall edge would shrink to nothing.
    let n = ((limit - 1e-6) / RADIUS_STEP).floor();
    let fits = (n >= 1.0).then(|| (n * RADIUS_STEP * 100.0).round() / 100.0);
    let next = match fits {
        Some(r) => format!("the largest radius that fits these corners is R{r}"),
        None => format!("no radius of {RADIUS_STEP} mm or more fits these corners"),
    };
    json!({
        "ok": false,
        "error": format!("{e}: R{} was tried; {next}", (radius * 100.0).round() / 100.0),
        "radius_tried": radius,
        "radius_fits": fits,
    })
}

/// Applies the fix that `request` (JSON, see `Request`) asks for to the STEP text. The answer
/// is that of `analyze` for the changed part, with `step` (its text) and `outcome` (what the
/// check says now: the findings gone, kept and new). Never panics on bad input.
pub fn fix_json(name: &str, step_text: &str, request: &str) -> String {
    match run(name, step_text, request) {
        Ok(v) => v.to_string(),
        Err(e) => error(&e),
    }
}
