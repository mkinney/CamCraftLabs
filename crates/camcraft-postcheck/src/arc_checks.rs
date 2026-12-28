//! Arc checks (G2, G3) in the active plane: size given, R and centre not mixed, centre words of
//! the plane only, radius-format end point, centre-format start and end radius, and the swept
//! extents for the travel check. Arc formats from RS-274/NGC (NIST IR 6556) section 3.5.3.

use camcraft_nclint::token::Block;
use serde::{Deserialize, Serialize};

use crate::arc::{centre_from_radius, extents, radii, same_point};
use crate::binding::Rule;
use crate::run::Ctx;
use crate::state::{AXES, CENTRE, Plane, Units, value};

/// Arc end-radius tolerance: a centre-format arc fails when the start and end radii differ by
/// more than `max`, or by more than `small` and more than `fraction` of the radius. Values per
/// unit system, as the cited fact gives them.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArcTolerance {
    pub max_in: f64,
    pub max_mm: f64,
    pub small_in: f64,
    pub small_mm: f64,
    pub fraction: f64,
}

/// Checks one arc block; `cw` is G2. `target` is the end point in XYZ.
pub(crate) fn check(cx: &mut Ctx<'_>, b: &Block, cw: bool, target: [Option<f64>; 3]) {
    let line = b.line;
    cx.report.checked.arcs += 1;
    if cx.state.plane.is_unknown() {
        cx.report.skip(line, "arc in an unknown plane");
        crate::travel::point(cx, line, target);
        return;
    }
    let plane = cx.state.plane.get().unwrap_or(Plane::Xy);
    let (a0, a1) = plane.axes();
    let normal = plane.normal();
    let has_r = b.has('R');
    let in_plane = b.has(CENTRE[a0]) || b.has(CENTRE[a1]);
    let off_plane = b.has(CENTRE[normal]);
    let start = cx.state.pos[a0].zip(cx.state.pos[a1]);
    let end = target[a0].zip(target[a1]);
    let units = cx.state.units.get();
    let arc_absolute = cx.state.arc_absolute.get();
    let name = if cw { "G2" } else { "G3" };

    // Centre and its radii, when the geometry is known.
    let centre = match (start, end) {
        (Some(s), Some(e)) if has_r => value(b, 'R').and_then(|r| centre_from_radius(s, e, r, cw)),
        (Some(s), Some(_)) if in_plane => {
            let i = value(b, CENTRE[a0]);
            let j = value(b, CENTRE[a1]);
            match arc_absolute {
                Some(true) => i.zip(j),
                Some(false) => Some((s.0 + i.unwrap_or(0.0), s.1 + j.unwrap_or(0.0))),
                None => None,
            }
        }
        _ => None,
    };
    if !has_r && in_plane && centre.is_some() && units.is_some() {
        cx.report.checked.arc_radii_compared += 1;
    }
    let mut hits: Vec<(&Rule, String, &'static str)> = Vec::new();
    for (r, _) in cx.rules() {
        match r {
            Rule::ArcRadiusAndCentre { .. } if has_r && (in_plane || off_plane) => {
                hits.push((
                    r,
                    format!("{name} gives both R and centre offsets"),
                    "arc-radius-and-centre",
                ));
            }
            Rule::ArcOffPlaneCentre { .. } if off_plane => {
                let msg = format!("{name} gives {} outside its plane", CENTRE[normal]);
                hits.push((r, msg, "arc-off-plane-centre"));
            }
            Rule::ArcNoSize { .. } if !has_r && !in_plane => {
                hits.push((
                    r,
                    format!("{name} with neither R nor a centre offset of its plane"),
                    "arc-no-size",
                ));
            }
            Rule::ArcRadiusEndpoint { .. } if has_r => {
                if let (Some(s), Some(e)) = (start, end)
                    && same_point(s, e)
                {
                    hits.push((
                        r,
                        format!("{name} in radius format ends at its start point"),
                        "arc-radius-endpoint",
                    ));
                }
            }
            Rule::ArcRadius { tolerance: t, .. } if !has_r && in_plane => {
                let (Some(s), Some(e), Some(c), Some(u)) = (start, end, centre, units) else {
                    continue;
                };
                let (r1, r2) = radii(s, e, c);
                let d = (r1 - r2).abs();
                let (max, small, unit) = match u {
                    Units::Inch => (t.max_in, t.small_in, "in"),
                    Units::Mm => (t.max_mm, t.small_mm, "mm"),
                };
                if d > max || (d > small && d > t.fraction * r1) {
                    let msg = format!(
                        "{name} start radius {r1:.5} and end radius {r2:.5} differ by {d:.5} {unit}"
                    );
                    hits.push((r, msg, "arc-radius"));
                }
            }
            _ => {}
        }
    }
    for (r, msg, id) in hits {
        cx.emit(r, id, line, msg);
    }
    match (start, end, centre) {
        (Some(s), Some(e), Some(c)) => {
            let (lo, hi) = extents(s, e, c, cw);
            for (u, v) in [(lo.0, lo.1), (hi.0, hi.1), (lo.0, hi.1), (hi.0, lo.1)] {
                let mut p = target;
                p[a0] = Some(u);
                p[a1] = Some(v);
                crate::travel::point(cx, line, p);
                p[normal] = cx.state.pos[normal];
                crate::travel::point(cx, line, p);
            }
        }
        _ => {
            let why = if start.is_none() {
                format!("arc from an unknown {}{} position", AXES[a0], AXES[a1])
            } else if let (Some(s), Some(e), Some(r)) = (start, end, value(b, 'R'))
                && !same_point(s, e)
            {
                format!("no arc of R{r} reaches its end point: the chord is longer than 2R")
            } else {
                "arc centre not known".to_string()
            };
            cx.report.skip(line, why);
            crate::travel::point(cx, line, target);
        }
    }
}
