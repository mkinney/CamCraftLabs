//! Gussets (MOLD-GUSSET): two opposite plane faces that stand on the same base plane, whose
//! free edge is sloped (a leaning face runs along it and the face is not a rectangle, as a
//! triangle or a trapezoid is) and that run into a boss (a round convex cylinder along the base normal) or
//! into a wall or rib are a gusset. The check compares its height with the braced feature,
//! its thickness with the nominal wall, and looks for a sharp inside corner at the braced
//! feature (CamCraftLabs#624). The rib check leaves a gusset out (`ribs::find`).
//! Provenance: our own geometry; the limits and the sources are in data/mold/rules.json.

use crate::catalog::{f0, f1, f2, sure, tr};
use crate::gusset_braced::{braced_by, reach};
use crate::hit::{Hit, HitSpec, face_list, hit, p3};
use crate::ribs::{inside_neighbours, opposite};
use crate::rules::Rules;
use crate::sample::Field;
use crate::topo::{is_concave_edge, is_sharp_edge, middle, pair};
use findings::{Severity, Suggestion};
use machinability::brep::{Brep, Face};
use machinability::geom::{V, cross, dot, sub, unit};
use std::collections::BTreeSet;

/// A side face that fills less than this share of its bounding box is a triangle or a
/// trapezoid and not a rectangle (our own definition).
const FILL: f64 = 0.9;
/// The free edge is sloped when the face next to the side face along it leans between these
/// angles to the base (cosines of the angle to the base normal; our own definition: a rib's top
/// is parallel to the base and its end is square to it).
const LEAN: (f64, f64) = (0.1, 0.97);
/// The base along the wall that the sources give as typical, in walls (a tip, not a limit).
const TYPICAL_BASE: f64 = 2.0;

#[derive(Debug, Clone)]
pub struct Gusset {
    pub sides: [usize; 2],
    pub base: usize,
    pub thickness: f64,
    pub height: f64,
    /// The extent along the wall.
    pub length: f64,
    /// The height of the boss, wall or rib that it braces, above the same base.
    pub braced_height: f64,
    /// `boss`, or `wall or rib`.
    pub braced_kind: &'static str,
    /// True when a side meets the braced feature at a sharp inside edge.
    pub sharp: bool,
    pub at: V,
}

fn coplanar(p: &Face, q: &Face) -> bool {
    match (p.origin, q.origin) {
        (Some(po), Some(qo)) => {
            dot(p.normal, q.normal) > 0.999 && dot(sub(qo, po), p.normal).abs() < 1e-4
        }
        _ => false,
    }
}

/// The plane that both sides stand on (each meets it at an inside corner, directly or through
/// an inside fillet); the two may be pieces of one plane that the CAD kernel split. A gusset on
/// a wall meets the floor and the wall: the base is the plane most square to the pull, then the
/// larger one, so the result does not depend on where the part sits.
fn base_of(brep: &Brep, inside: &[BTreeSet<usize>], a: &Face, b: &Face, pull: V) -> Option<usize> {
    let planes = |f: &Face| -> Vec<&Face> {
        inside[f.id]
            .iter()
            .filter_map(|p| brep.faces.get(*p))
            .filter(|p| p.kind == "plane" && dot(p.normal, f.normal).abs() < 0.2)
            .collect()
    };
    let (pa, pb) = (planes(a), planes(b));
    let square = |f: &Face| (dot(f.normal, pull).abs() * 100.0).round();
    pa.iter()
        .filter(|p| pb.iter().any(|q| q.id == p.id || coplanar(p, q)))
        .max_by(|p, q| {
            square(p)
                .total_cmp(&square(q))
                .then(p.area.total_cmp(&q.area))
        })
        .map(|p| p.id)
}

/// True when a plane face leans (see `LEAN`) next to `a`, over an edge of `a`: the sloped free edge.
fn sloped(brep: &Brep, a: &Face, up: V) -> bool {
    brep.edges
        .iter()
        .filter(|e| e.faces.contains(&a.id))
        .flat_map(|e| e.faces.iter().filter(|f| **f != a.id))
        .filter_map(|f| brep.faces.get(*f))
        .any(|o| o.kind == "plane" && (LEAN.0..LEAN.1).contains(&dot(o.normal, up).abs()))
}

pub fn find(brep: &Brep, field: &Field, pull: V) -> Vec<Gusset> {
    let inside = inside_neighbours(brep);
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    for a in brep.faces.iter().filter(|f| f.kind == "plane") {
        let Some((bid, w)) = opposite(field, a.id) else {
            continue;
        };
        let Some(b) = brep.faces.get(bid).filter(|b| b.kind == "plane") else {
            continue;
        };
        if dot(a.normal, b.normal) > -0.97 || !seen.insert((a.id.min(b.id), a.id.max(b.id))) {
            continue;
        }
        let Some(base) = base_of(brep, &inside, a, b, pull) else {
            continue;
        };
        let up = brep.faces[base].normal;
        let Some(level) = brep.faces[base].origin.map(|o| dot(o, up)) else {
            continue;
        };
        let along = unit(cross(a.normal, up));
        let (length, height) = (brep.extent(a, along), reach(a, up).1 - level);
        if height < w || length <= 0.0 || a.area >= FILL * length * height || !sloped(brep, a, up) {
            continue;
        }
        let braced = braced_by(brep, field, &inside, [a, b], base, level);
        let Some((bh, kind, _)) = braced
            .iter()
            .filter(|(h, _, _)| *h > 0.0)
            .max_by(|x, y| x.0.total_cmp(&y.0))
        else {
            continue;
        };
        let touches: BTreeSet<usize> = braced.iter().flat_map(|(_, _, f)| f.clone()).collect();
        let sharp = brep.edges.iter().any(|e| {
            pair(brep, e).is_some_and(|(x, y)| {
                let (g, o) = if touches.contains(&x.id) {
                    (y, x)
                } else {
                    (x, y)
                };
                [a.id, b.id].contains(&g.id)
                    && touches.contains(&o.id)
                    && is_sharp_edge(e, g, o)
                    && is_concave_edge(e, g, o)
            })
        });
        out.push(Gusset {
            sides: [a.id, b.id],
            base,
            thickness: w,
            height,
            length,
            braced_height: *bh,
            braced_kind: kind,
            sharp,
            at: middle(&[brep.centre(a), brep.centre(b)]),
        });
    }
    out
}

/// The limits of MOLD-GUSSET.
struct Limits {
    height: f64,
    thick: f64,
    note: f64,
    radius: f64,
    nominal: f64,
}

/// The findings of one gusset: (severity, what, (measured, limit), first fix).
type Row = (Option<Severity>, String, (String, String), Suggestion);

fn rows(g: &Gusset, l: &Limits) -> Vec<Row> {
    let (h, t) = (g.height / g.braced_height, g.thickness / l.nominal);
    let (pc_h, pc_t) = (f0(100.0 * h), f0(100.0 * t));
    let braced = tr!(g.braced_kind);
    let (low, high) = (f2(l.note * l.nominal), f2(l.thick * l.nominal));
    let mut out: Vec<Row> = Vec::new();
    if h > l.height + 1e-6 {
        let to = f1(l.height * g.braced_height);
        out.push((
            None,
            tr!(
                "gusset.tall.what",
                height = f1(g.height),
                percent = pc_h,
                braced = braced
            ),
            (
                tr!(
                    "gusset.tall.measure",
                    height = f1(g.height),
                    percent = pc_h,
                    braced = braced
                ),
                tr!(
                    "gusset.tall.limit",
                    max = to,
                    percent = f0(100.0 * l.height),
                    height = f1(g.braced_height)
                ),
            ),
            sure(
                tr!("gusset.tall.fix", max = to, braced = braced),
                tr!("gusset.tall.cost"),
            ),
        ));
    }
    let thick = f2(g.thickness);
    let measured = tr!("gusset.thick.measure", t = thick, percent = pc_t);
    if t > l.thick + 1e-6 {
        out.push((
            None,
            tr!("gusset.thick.what", t = thick, percent = pc_t),
            (
                measured,
                tr!("gusset.thick.limit", max = high, ratio = l.thick),
            ),
            sure(
                tr!(
                    "gusset.thick.fix",
                    min = low,
                    max = high,
                    low = l.note,
                    high = l.thick
                ),
                tr!("gusset.thick.cost"),
            ),
        ));
    } else if t >= l.note - 1e-6 {
        out.push((
            Some(Severity::Note),
            tr!("gusset.thick.note.what", t = thick, percent = pc_t),
            (
                measured,
                tr!(
                    "gusset.thick.note.limit",
                    low = l.note,
                    high = l.thick,
                    min = low,
                    max = high
                ),
            ),
            sure(
                tr!("gusset.thick.note.fix", min = low, ratio = l.note),
                tr!("gusset.thick.note.cost"),
            ),
        ));
    }
    if g.sharp {
        out.push((
            Some(Severity::Note),
            tr!("gusset.sharp.what", braced = braced),
            (
                tr!("corner.sharp.measure"),
                tr!("gusset.sharp.limit", min = f2(l.radius)),
            ),
            sure(
                tr!("gusset.sharp.fix", braced = braced, min = f2(l.radius)),
                tr!("gusset.sharp.cost"),
            ),
        ));
    }
    out
}

pub fn check(
    rules: &Rules,
    brep: &Brep,
    field: &Field,
    nominal: f64,
    pull: V,
) -> Result<Vec<Hit>, String> {
    let l = Limits {
        height: rules.limit("MOLD-GUSSET", "height_ratio")?,
        thick: rules.limit("MOLD-GUSSET", "thickness_ratio")?,
        note: rules.limit("MOLD-GUSSET", "thickness_note_ratio")?,
        radius: crate::corners::radius_limit(rules, Some(nominal))?,
        nominal,
    };
    let mut out = Vec::new();
    for g in find(brep, field, pull) {
        let (h, t) = (g.height / g.braced_height, g.thickness / nominal);
        let faces = vec![g.sides[0], g.sides[1]];
        let label = face_list(&faces);
        let extra = tr!(
            "gusset.why",
            height = f1(g.height),
            h_percent = f0(100.0 * h),
            braced_height = f1(g.braced_height),
            braced = tr!(g.braced_kind),
            h = f2(h),
            thick = f2(g.thickness),
            t_percent = f0(100.0 * t),
            nominal = f2(nominal),
            t = f2(t),
            length = f1(g.length),
            typical = TYPICAL_BASE,
            typical_mm = f1(TYPICAL_BASE * nominal),
        );
        let detail = tr!("gusset.place", faces = label, base = g.base, at = p3(g.at));
        for (severity, what, measure, first_fix) in rows(&g, &l) {
            out.push(hit(
                rules,
                HitSpec {
                    rule: "MOLD-GUSSET",
                    severity,
                    what: tr!(
                        "gusset.what",
                        faces = label,
                        h = f2(h),
                        t = f2(t),
                        problem = what
                    ),
                    detail: detail.clone(),
                    measure: Some(measure),
                    extra: extra.clone(),
                    first_fix: Some(first_fix),
                    faces: faces.clone(),
                    at: g.at,
                },
            ));
        }
    }
    Ok(out)
}
