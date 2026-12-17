//! "Chamfer instead of the round" (CamCraftLabs#573): the round outside edge of a MACH-EDGE-ROUND
//! finding (an edge break) made a 45 degree chamfer whose two edges are the round's own tangent
//! lines, so that a 90 degree chamfer mill cuts it in one pass (chamfers.rs: a tool line, no
//! finding). The plugin turns the Fillet feature that made the round into a Chamfer feature of
//! the same edges (SolidCraft `timeline.redefine`), one command, so one Undo takes it back.
//! Provenance: our own geometry; the stock chamfer-tool angles are those of chamfers.rs.

use crate::analysis::Analysis;
use crate::brep::Brep;
use crate::chamfers::stock_angle;
use crate::edgegeo::{self, Round};
use crate::geom::{V, add, dot, scale, sub, unit};
use crate::holefix::{Action, EDGE_ROUND, Edit, finding};
use crate::settings::{Settings, label};
use serde::Serialize;
use serde_json::{Value, json};
use std::f64::consts::FRAC_PI_2;

/// A round counts as a square edge (faces at 90 degrees) within this angle, radians (1.5 deg).
pub const SQUARE_TOL: f64 = 0.026;

/// A round outside edge to make a chamfer: its radius (the chamfer's distance along each face),
/// its faces, the stock tool that cuts the chamfer and the material it takes away.
#[derive(Debug, Clone, Serialize)]
pub struct Bevel {
    pub number: usize,
    pub radius: f64,
    pub faces: Vec<usize>,
    pub at: V,
    /// The included angle of the stock chamfer tool, degrees, and the side it cuts from.
    pub tool: f64,
    pub from: String,
    /// Material the finding's own rounds lose, mm^3.
    pub removed: f64,
    /// Material every round of this radius in the part would lose (one Fillet feature may round
    /// more edges than this finding's), mm^3.
    pub removed_most: f64,
}

/// Material a chamfer of distance `r` from the sharp edge takes beyond a round of radius `r`,
/// per mm of edge, where the faces turn by `turn` radians: the chamfer's triangle less the
/// round's corner (fix.rs `fillet_area`). On a square edge it is the segment between the arc
/// and its chord, r^2 (pi/4 - 1/2).
pub fn extra_area(r: f64, turn: f64) -> f64 {
    let t = turn.clamp(0.01, std::f64::consts::PI - 0.01);
    r * r * (t.sin() / 2.0 - (t / 2.0).tan() + t / 2.0)
}

/// The direction out of a round's middle: the bisector of its two faces' normals.
fn outward(brep: &Brep, r: &Round) -> Option<V> {
    let f = brep.faces.get(r.face)?;
    let (o, a) = (f.origin?, unit(r.axis?));
    let c = brep.centre(f);
    let on_axis = add(o, scale(a, dot(sub(c, o), a)));
    let n = unit(sub(c, on_axis));
    n.iter().all(|x| x.is_finite()).then_some(n)
}

/// The chamfer of finding `number`, or why the round cannot be made one.
pub fn bevel(brep: &Brep, a: &Analysis, number: usize, s: &Settings) -> Result<Bevel, String> {
    finding(a, number, &[EDGE_ROUND])?;
    let mark = a.marks.get(number - 1).ok_or("a finding without a mark")?;
    let all = edgegeo::rounds(brep);
    let mine: Vec<&Round> = all
        .iter()
        .filter(|r| mark.faces.contains(&r.face))
        .collect();
    let first = *mine
        .first()
        .ok_or_else(|| format!("finding {number}: its round faces are not in the part"))?;
    if mine.iter().any(|r| !r.exact || r.axis.is_none()) {
        return Err(format!(
            "finding {number}: the round turns a corner (a torus or sphere face); only a straight round edge is made a chamfer here"
        ));
    }
    let r = first.radius;
    for x in &mine {
        if (x.angle - FRAC_PI_2).abs() > SQUARE_TOL {
            return Err(format!(
                "finding {number}: its faces meet at {:.1} deg, not 90; a 45 degree chamfer of the round's width fits a square edge only",
                180.0 - x.angle.to_degrees()
            ));
        }
    }
    let n = outward(brep, first)
        .ok_or_else(|| format!("finding {number}: the round's direction cannot be found"))?;
    let (tool, from) = s
        .directions
        .iter()
        .filter_map(|d| {
            let tilt = dot(n, *d).clamp(-1.0, 1.0).acos().to_degrees();
            let ok = tilt > 5.0 && tilt < 85.0;
            ok.then(|| stock_angle(tilt).map(|t| (t, label(*d))))
                .flatten()
        })
        .next()
        .ok_or_else(|| {
            format!("finding {number}: no tool direction meets the chamfer at a stock chamfer-tool angle")
        })?;
    let gain = |x: &Round| x.length * extra_area(r, x.angle);
    let same = all
        .iter()
        .filter(|x| x.exact && x.axis.is_some() && (x.radius - r).abs() < 1e-3);
    Ok(Bevel {
        number,
        radius: r,
        faces: mine.iter().map(|x| x.face).collect(),
        at: mark.at,
        tool,
        from,
        removed: mine.iter().map(|x| gain(x)).sum(),
        removed_most: same.map(gain).sum(),
    })
}

/// What the chamfer does, in words (the fix area and the status line).
pub fn words(b: &Bevel) -> String {
    format!(
        "R{:.2} round made a 45 deg chamfer, {:.2} mm each way: one pass of a {:.0} deg chamfer mill from the {}",
        b.radius, b.radius, b.tool, b.from
    )
}

/// The edit of a [`Bevel`] once the plugin knows the Fillet feature that made the round and the
/// Chamfer parameters of its edges (`chamfer`: `edges`, and `body` and `tangent_chain` when the
/// fillet had them; the distance is set here).
pub fn bevel_edit(b: &Bevel, feature: &Value, name: &str, chamfer: &Value) -> Edit {
    let mut params = chamfer.clone();
    if let Some(m) = params.as_object_mut() {
        m.insert("distance".into(), json!(b.radius));
    }
    Edit {
        action: Action::Chamfer,
        number: b.number,
        rule: EDGE_ROUND.into(),
        gone_rule: EDGE_ROUND.into(),
        at: b.at,
        axis: None,
        near: b.radius + 0.5,
        commands: vec![json!({"command": "timeline.redefine", "params": {
            "feature": feature, "command": "solid.chamfer", "params": params}})],
        volume_change: -b.removed,
        volume_most: Some(-b.removed_most),
        text: format!("{} (Fillet feature {name} made a Chamfer)", words(b)),
    }
}
