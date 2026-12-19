//! The SolidCraft edit of each hole and radius fix (CamCraftLabs#312), with the change of
//! volume it must make. Split from holefix.rs to keep each file short.
//! Provenance: our own geometry.

use super::{
    Action, End, FILL, FLAT_BOTTOM, Hole, OVERSHOOT, Round, SMALL_RADIUS, THROUGH_NEAR, finding,
    hole,
};
use crate::analysis::Analysis;
use crate::brep::Brep;
use crate::geom::{Mesh, V, add, scale, sub};
use crate::settings::Settings;
use serde::Serialize;
use serde_json::{Value, json};
use std::f64::consts::PI;

/// One fix to apply: the SolidCraft commands, the rule whose finding must be gone after it,
/// where that finding is, and the change of volume it makes.
#[derive(Debug, Clone, Serialize)]
pub struct Edit {
    pub action: Action,
    pub number: usize,
    pub rule: String,
    /// The rule whose finding at this place must be gone after the fix.
    pub gone_rule: String,
    /// A point and direction of the hole's axis (a radius: the finding's point, no direction).
    pub at: V,
    pub axis: Option<V>,
    /// How near a finding after the fix must be to `at` (or the axis) to be this one, mm.
    pub near: f64,
    /// `{"command", "params"}` items, run in order in one plugin call.
    pub commands: Vec<Value>,
    /// The expected change of volume, mm^3 (negative: material removed).
    pub volume_change: f64,
    /// For a radius: the most the volume may grow (other edges of the same Fillet feature).
    pub volume_most: Option<f64>,
    /// What the fix did, for the status line.
    pub text: String,
}

fn hole_edit(h: &Hole, action: Action, rule: &str) -> Edit {
    Edit {
        action,
        number: h.number,
        rule: rule.into(),
        gone_rule: rule.into(),
        at: h.top,
        axis: Some(h.axis),
        near: h.d / 2.0 + 0.5,
        commands: Vec::new(),
        volume_change: 0.0,
        volume_most: None,
        text: String::new(),
    }
}

fn f2(x: f64) -> String {
    format!("{x:.2}")
}

/// The fix `action` of finding `number`, or why it cannot be done here.
pub fn plan(
    brep: &Brep,
    a: &Analysis,
    mesh: &Mesh,
    number: usize,
    action: Action,
    s: &Settings,
) -> Result<Edit, String> {
    let rule = finding(a, number, action.rules())?.to_string();
    match action {
        Action::GrowRadius => {
            return Err(
                "a radius is grown by editing its Fillet feature; see holefix::round".into(),
            );
        }
        Action::Chamfer => {
            return Err(
                "a round is made a chamfer by redefining its Fillet feature; see chamferfix::bevel"
                    .into(),
            );
        }
        Action::Widen => return crate::slotfix::widen(brep, a, mesh, number, s),
        _ => {}
    }
    let h = hole(brep, a, mesh, number)?;
    let r = h.d / 2.0;
    let flat = || -> Result<(), String> {
        match h.end {
            End::Flat => Ok(()),
            End::Cone => Err(format!(
                "finding {number}: the hole has a drill-point bottom, not a flat one"
            )),
            End::Open => Err(format!(
                "finding {number}: the hole goes through; it has no bottom"
            )),
        }
    };
    let mut e = hole_edit(&h, action, &rule);
    match action {
        Action::Through => {
            if rule == crate::bore::RULE {
                let f = &a.report.findings[number - 1];
                if !f
                    .suggestions
                    .iter()
                    .any(|s| s.fix.starts_with("Make it a through hole"))
                {
                    return Err("a through hole does not shorten the bored wall and requires a verified square exit on an outside face".into());
                }
            }
            flat()?;
            let below = h
                .below
                .ok_or_else(|| format!("finding {number}: nothing found below the floor"))?;
            if below > THROUGH_NEAR {
                return Err(format!(
                    "finding {number}: the floor is {} mm from the other side; a through hole is offered within {THROUGH_NEAR} mm",
                    f2(below)
                ));
            }
            let base = sub(h.bottom, scale(h.axis, FILL));
            e.commands = vec![json!({"command": "solid.cylinder", "params": {
                "radius": r, "height": below + FILL + OVERSHOOT, "base": base, "axis": h.axis, "operation": "cut"}})];
            e.volume_change = -PI * r * r * below;
            e.gone_rule = if rule == crate::bore::RULE {
                rule.clone()
            } else {
                FLAT_BOTTOM.into()
            };
            e.text = format!(
                "D{} hole made a through hole ({} mm of floor cut away)",
                f2(h.d),
                f2(below)
            );
        }
        Action::Shorten => {
            flat()?;
            let new_depth = s.max_hole_ratio * h.d - FILL;
            let fill = h.depth - new_depth;
            if fill <= 0.0 {
                return Err(format!(
                    "finding {number}: the hole is not deeper than {} x D",
                    s.max_hole_ratio
                ));
            }
            let base = add(h.bottom, scale(h.axis, FILL));
            e.commands = vec![json!({"command": "solid.cylinder", "params": {
                "radius": r + FILL, "height": fill + FILL, "base": base, "axis": scale(h.axis, -1.0), "operation": "join"}})];
            e.volume_change = PI * r * r * fill;
            e.text = format!(
                "D{} hole shortened from {} to {} mm ({} x D)",
                f2(h.d),
                f2(h.depth),
                f2(new_depth),
                s.max_hole_ratio
            );
        }
        Action::Smaller | Action::Larger => {
            if h.end == End::Cone {
                return Err(format!(
                    "finding {number}: the hole has a drill-point bottom; change its diameter in the feature that made it"
                ));
            }
            let smaller = action == Action::Smaller;
            let (below, above) = crate::holes::common_sizes(h.d);
            let new_d = if smaller { below } else { above }.ok_or_else(|| {
                let side = if smaller { "below" } else { "above" };
                format!("finding {number}: no common drill size {side} D{}", f2(h.d))
            })?;
            if h.wall.is_empty() {
                return Err(format!(
                    "finding {number}: no point found on the hole's wall"
                ));
            }
            let new_r = new_d / 2.0;
            // A positive offset moves a face outward from the material: into the hole, so the
            // hole gets smaller (SolidCraft `solid.offset_face`: "positive: outward").
            e.commands = vec![json!({"command": "solid.offset_face", "params": {
                "faces": h.wall, "distance": r - new_r}})];
            e.volume_change = PI * (r * r - new_r * new_r) * h.depth;
            e.near = r.max(new_r) + 0.5;
            e.text = format!(
                "D{} hole made D{} (a common drill size)",
                f2(h.d),
                f2(new_d)
            );
        }
        Action::GrowRadius | Action::Chamfer | Action::Widen => {}
    }
    Ok(e)
}

/// The edit of a [`Round`] once the plugin knows the Fillet feature that made it.
pub fn round_edit(r: &Round, feature: &Value, name: &str) -> Edit {
    Edit {
        action: Action::GrowRadius,
        number: r.number,
        rule: SMALL_RADIUS.into(),
        gone_rule: SMALL_RADIUS.into(),
        at: r.at,
        axis: None,
        near: 2.0 * r.new_radius + 0.5,
        commands: vec![json!({"command": "timeline.edit", "params": {
            "feature": feature, "set": {"radius": r.new_radius}}})],
        volume_change: r.added,
        volume_most: Some(r.added_most),
        text: format!(
            "inside radius R{} grown to R{} (Fillet feature {name})",
            f2(r.radius),
            r.new_radius
        ),
    }
}
