//! Hole checks: depth to diameter, common drill sizes, flat bottoms, slanted starts.
//! Provenance: twist drill practice (Machinery's Handbook, named in rules.json); the hole finder is our own.

use crate::brep::{Brep, Face};
use crate::cbore;
use crate::cyl::{self, CylGroup};
use crate::geom::{Mesh, V, cross, dot, len, scale, sub, unit};
use crate::hole_cross;
use crate::hole_open;
use crate::rules::{Hit, HitSpec, Rules, THROUGH_HOLE, hit, hit_with, p3};
use crate::settings::Settings;
use crate::tapdrills;
use crate::text::{f0, f1, f2, tr};
use crate::through;

/// Common drill sizes (mm): 0.1 steps to 3 mm, 0.5 steps to 32 mm, 1/64 inch steps to 1 1/4
/// inch, and the metric tap drills, number drills and letter drills of [`tapdrills`]
/// (CamCraftLabs#611).
pub fn is_common_size(d: f64) -> bool {
    let near = |x: f64| (d - x).abs() < tapdrills::SAME;
    let metric = (d <= 3.0 && near((d * 10.0).round() / 10.0)) || near((d * 2.0).round() / 2.0);
    let inch = near((d / 25.4 * 64.0).round() / 64.0 * 25.4);
    metric || inch || tapdrills::is_standard(d)
}

/// The nearest common drill sizes below and above `d` (mm), of the same series as
/// [`is_common_size`] (CamCraftLabs#312: "change to the nearest standard drill").
pub fn common_sizes(d: f64) -> (Option<f64>, Option<f64>) {
    let tenths = (1..=30).map(|i| f64::from(i) / 10.0);
    let halves = (1..=64).map(|i| f64::from(i) * 0.5);
    let inch = (1..=80).map(|i| f64::from(i) * 25.4 / 64.0);
    let all: Vec<f64> = tenths
        .chain(halves)
        .chain(inch)
        .chain(tapdrills::sizes())
        .collect();
    let below = all
        .iter()
        .copied()
        .filter(|x| *x < d - 0.02)
        .fold(None, |m: Option<f64>, x| Some(m.map_or(x, |m| m.max(x))));
    let above = all
        .iter()
        .copied()
        .filter(|x| *x > d + 0.02)
        .fold(None, |m: Option<f64>, x| Some(m.map_or(x, |m| m.min(x))));
    (below, above)
}

#[derive(Default)]
struct Ends {
    flat_bottom: bool,
    /// The flat floor face, when there is one.
    bottom: Option<usize>,
    cone_bottom: bool,
    slanted: Option<(usize, f64)>,
}

/// True when the hole is blind: it is not through (CamCraftLabs#610: the mold core-pin check
/// tells a blind core from one held at both ends). Every hole that is not proved through is
/// read as blind, the stricter reading.
pub fn is_blind(brep: &Brep, g: &CylGroup) -> bool {
    !is_through(brep, g)
}

/// True when a face of the part closes an end of the hole — a floor, or the step of a
/// counterbore — so the hole is not proved open at that end (CamCraftLabs#1290: advice for a
/// blind hole must stay silent on a through hole whose open ends the file does not prove, as
/// [`is_blind`] reads them). The step of a through counterbore closes the wide bore, and the
/// advice asks where the hole is blind, so its words read right there too (CamCraftLabs#1290,
/// the review of #1347).
pub fn has_closed_end(brep: &Brep, g: &CylGroup) -> bool {
    ends_open(brep, g).iter().any(|&(_, closes)| closes)
}

/// True only when both ends of the hole open onto the outside: at each end, every face that
/// meets the hole wall faces away from the hole (a plane whose normal points out of the hole,
/// or a face that reaches past the wall radius, such as a countersink). A flat or drill-point
/// floor, a filleted or ball floor, or the step of a counterbore closes an end.
pub fn is_through(brep: &Brep, g: &CylGroup) -> bool {
    ends_open(brep, g)
        .iter()
        .all(|&(opens, closes)| opens && !closes)
}

/// [low end, high end]: (a face opens it, a face closes it), read from the edges at the two ends
/// of the hole wall.
fn ends_open(brep: &Brep, g: &CylGroup) -> [(bool, bool); 2] {
    let mut end = [(false, false); 2];
    let slack = 1e-3 * (1.0 + g.depth);
    for e in &brep.edges {
        let [a, b] = match e.faces.as_slice() {
            [a, b] => [*a, *b],
            _ => continue,
        };
        let other = match (g.faces.contains(&a), g.faces.contains(&b)) {
            (true, false) => b,
            (false, true) => a,
            _ => continue,
        };
        let Some(f) = brep.faces.get(other) else {
            continue;
        };
        let s = dot(sub(e.mid, g.centre), g.axis);
        if (g.depth / 2.0 - s.abs()).abs() > slack {
            continue; // not at an end of the hole (a cross hole, a seam)
        }
        let out = if s > 0.0 { g.axis } else { scale(g.axis, -1.0) };
        let opens = match f.kind.as_str() {
            "plane" => {
                if dot(f.normal, g.axis).abs() < 0.05 {
                    continue;
                }
                dot(f.normal, out) > 0.0
            }
            _ => f.vertices.iter().any(|v| {
                let d = sub(*v, g.centre);
                len(sub(d, scale(g.axis, dot(d, g.axis)))) > g.radius + slack
            }),
        };
        let i = usize::from(s > 0.0);
        if opens {
            end[i].0 = true;
        } else {
            end[i].1 = true;
        }
    }
    end
}

/// The walls that open the side of a drilled hole: MACH-HOLE-CROSS reports them, so they are not a
/// slanted end too (CamCraftLabs#636).
fn side_faces(brep: &Brep, g: &CylGroup) -> Vec<usize> {
    if 2.0 * g.radius > hole_cross::MAX_DRILL {
        return Vec::new();
    }
    let next: Vec<&Face> = hole_open::neighbours(brep, &g.faces)
        .into_iter()
        .filter_map(|f| brep.faces.get(f))
        .collect();
    hole_open::side(brep, g, &next).map_or_else(Vec::new, |(faces, _)| faces)
}

/// True when a flat face closes an end of the hole: the axis of the hole passes through the
/// face, or the whole face lies inside the wall (CamCraftLabs#1641: a flat ring beside the mouth
/// of a through hole, with about the area of the hole, is no floor). Provenance: our own geometry.
fn closes(g: &CylGroup, f: &Face) -> bool {
    let slack = 1e-3 * (1.0 + g.depth);
    let outside = |p: V| {
        let d = sub(p, g.centre);
        len(sub(d, scale(g.axis, dot(d, g.axis)))) > g.radius + slack
    };
    !f.vertices.iter().any(|p| outside(*p)) || on_axis(f, g)
}

/// True when the axis of the hole passes through the region of `f`, read from its own triangles.
fn on_axis(f: &Face, g: &CylGroup) -> bool {
    let axis = unit(g.axis);
    let reference = if axis[2].abs() < 0.9 {
        [0.0, 0.0, 1.0]
    } else {
        [1.0, 0.0, 0.0]
    };
    let u = unit(cross(axis, reference));
    let v = cross(axis, u);
    let at = |p: &V| (dot(*p, u), dot(*p, v));
    let c = at(&g.centre);
    let side = |p: (f64, f64), q: (f64, f64)| (q.0 - p.0) * (c.1 - p.1) - (q.1 - p.1) * (c.0 - p.0);
    f.triangles.iter().any(|t| {
        let (Some(a), Some(b), Some(d)) = (
            f.vertices.get(t[0]).map(at),
            f.vertices.get(t[1]).map(at),
            f.vertices.get(t[2]).map(at),
        ) else {
            return false;
        };
        let (s1, s2, s3) = (side(a, b), side(b, d), side(d, a));
        (s1 >= 0.0 && s2 >= 0.0 && s3 >= 0.0) || (s1 <= 0.0 && s2 <= 0.0 && s3 <= 0.0)
    })
}

fn ends(brep: &Brep, g: &CylGroup) -> Ends {
    let mut out = Ends::default();
    let disc = std::f64::consts::PI * g.radius * g.radius;
    let side = side_faces(brep, g);
    for e in &brep.edges {
        let [a, b] = match e.faces.as_slice() {
            [a, b] => [*a, *b],
            _ => continue,
        };
        let (inside, other) = match (g.faces.contains(&a), g.faces.contains(&b)) {
            (true, false) => (a, b),
            (false, true) => (b, a),
            _ => continue,
        };
        let _ = inside;
        let Some(f) = brep.faces.get(other) else {
            continue;
        };
        let along = dot(f.normal, g.axis).abs();
        match f.kind.as_str() {
            "plane" if along > 0.9999 => {
                if (f.area - disc).abs() < 0.08 * disc && closes(g, f) {
                    out.flat_bottom = true;
                    out.bottom = Some(other);
                }
            }
            "plane" if along > 0.05 && !side.contains(&other) => {
                out.slanted = Some((other, along.acos().to_degrees()))
            }
            "cone" if f.axis.is_some_and(|x| dot(x, g.axis).abs() > 0.9999) => {
                let only_hole = brep
                    .edges
                    .iter()
                    .filter(|x| x.faces.contains(&other))
                    .all(|x| x.faces.iter().all(|i| *i == other || g.faces.contains(i)));
                if only_hole {
                    out.cone_bottom = true;
                }
            }
            _ => {}
        }
    }
    out
}

/// Where a hole of diameter `d` is, with the thread that this diameter is the tap drill of.
pub(crate) fn place(d: f64, at: crate::geom::V) -> String {
    match tapdrills::thread_for(d) {
        Some(t) => tr!("hole.at_tap", d = f2(d), thread = t, at = p3(at)),
        None => tr!("hole.at", d = f2(d), at = p3(at)),
    }
}

/// The hole notes. The bores of a counterbore sized for a cap screw ([`cbore::screw_bores`]) get
/// no MACH-HOLE-SIZE: a counterbore tool cuts them (CamCraftLabs#640).
pub fn check(rules: &Rules, brep: &Brep, mesh: &Mesh, s: &Settings) -> Result<Vec<Hit>, String> {
    let screw_bores = cbore::screw_bores(brep)?;
    let mut out = Vec::new();
    for g in cyl::groups(brep).iter().filter(|g| g.is_hole()) {
        let d = 2.0 * g.radius;
        let at = g.centre;
        let ids = g.faces.clone();
        let place = place(d, at);
        let e = ends(brep, g);
        let ratio = g.depth / d;
        out.extend(crate::bore::check(rules, brep, mesh, g, s));
        // A hole whose ratio is at the limit is within it: the comparison takes a slack of a
        // billionth, so that the round-off of a turned part does not change the answer
        // (CamCraftLabs#1212).
        if !crate::bore::applies(g, s) && ratio > s.max_hole_ratio + 1e-9 {
            out.push(hit(
                rules,
                HitSpec {
                    rule: "MACH-HOLE-DEEP",
                    severity: None,
                    what: tr!("hole.deep.what", d = f2(d), depth = f1(g.depth)),
                    detail: place.clone(),
                    measure: Some((
                        tr!("hole.deep.measure", ratio = f1(ratio)),
                        format!("{} x", s.max_hole_ratio),
                    )),
                    extra: String::new(),
                    faces: ids.clone(),
                    at,
                },
            ));
        }
        let for_screw = g.faces.iter().any(|f| screw_bores.contains(f));
        if d <= 32.0 && !is_common_size(d) && !for_screw {
            out.push(hit(
                rules,
                HitSpec {
                    rule: "MACH-HOLE-SIZE",
                    severity: None,
                    what: tr!("hole.name", d = f2(d)),
                    detail: place.clone(),
                    measure: Some((tr!("hole.size.measure", d = f2(d)), tr!("hole.size.limit"))),
                    extra: String::new(),
                    faces: ids.clone(),
                    at,
                },
            ));
        }
        if e.flat_bottom && !e.cone_bottom {
            let through = e
                .bottom
                .and_then(|b| through::exit(brep, mesh, g, b))
                .filter(|x| x.floor < s.max_through_floor_ratio * d);
            let (extra, met) = match &through {
                Some(x) => (
                    tr!(
                        "hole.through",
                        floor = f1(x.floor),
                        ratio = s.max_through_floor_ratio,
                        face = x.face
                    ),
                    vec![THROUGH_HOLE],
                ),
                None => (String::new(), Vec::new()),
            };
            out.push(hit_with(
                rules,
                HitSpec {
                    rule: "MACH-HOLE-FLAT-BOTTOM",
                    severity: None,
                    what: tr!("hole.deep.what", d = f2(d), depth = f1(g.depth)),
                    detail: place.clone(),
                    measure: None,
                    extra,
                    faces: ids.clone(),
                    at,
                },
                &met,
            ));
        }
        if let Some((face, angle)) = e.slanted {
            out.push(hit(
                rules,
                HitSpec {
                    rule: "MACH-HOLE-SLANTED",
                    severity: None,
                    what: tr!(
                        "hole.slanted.what",
                        d = f2(d),
                        face = face,
                        angle = f0(angle)
                    ),
                    detail: place,
                    measure: Some((
                        tr!("hole.slanted.measure", angle = f0(angle)),
                        tr!("hole.slanted.limit"),
                    )),
                    extra: String::new(),
                    faces: ids.into_iter().chain([face]).collect(),
                    at,
                },
            ));
        }
    }
    Ok(out)
}
