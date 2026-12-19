//! Gussets (MOLD-GUSSET): two opposite plane faces that stand on the same base plane, whose
//! free edge is sloped (a leaning face runs along it and the face is not a rectangle, as a
//! triangle or a trapezoid is) and that run into a boss (a round convex cylinder along the base normal) or
//! into a wall or rib are a gusset. The check compares its height with the braced feature,
//! its thickness with the nominal wall, and looks for a sharp inside corner at the braced
//! feature (CamCraftLabs#624). The rib check leaves a gusset out (`ribs::find`).
//! Provenance: our own geometry; the limits and the sources are in data/mold/rules.json.

use crate::gusset_braced::{braced_by, reach};
use crate::hit::{Hit, HitSpec, face_list, hit, p3};
use crate::ribs::{inside_neighbours, opposite};
use crate::rules::Rules;
use crate::sample::Field;
use crate::topo::{is_concave, is_sharp, middle, pair};
use findings::{Confidence, Severity, Suggestion};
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
                    && is_sharp(g, o, e.mid)
                    && is_concave(g, o, e.mid)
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

fn fix(text: String, trade_off: &str) -> Suggestion {
    Suggestion {
        fix: text,
        trade_off: trade_off.into(),
        confidence: Confidence::Sure,
    }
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
    let (pc_h, pc_t) = (100.0 * h, 100.0 * t);
    let mut out: Vec<Row> = Vec::new();
    if h > l.height + 1e-6 {
        let to = l.height * g.braced_height;
        out.push((
            None,
            format!(
                "{:.1} mm high, {pc_h:.0} % of the {}",
                g.height, g.braced_kind
            ),
            (
                format!(
                    "height {:.1} mm ({pc_h:.0} % of the {})",
                    g.height, g.braced_kind
                ),
                format!(
                    "at most {to:.1} mm ({:.0} % of {:.1} mm)",
                    100.0 * l.height,
                    g.braced_height
                ),
            ),
            fix(
                format!(
                    "Lower the gusset to at most {to:.1} mm, under the top of the {} it braces.",
                    g.braced_kind
                ),
                "The feature is braced over a little less of its height.",
            ),
        ));
    }
    let measured = format!("thickness {:.2} mm ({pc_t:.0} % of the wall)", g.thickness);
    if t > l.thick + 1e-6 {
        let to = l.thick * l.nominal;
        out.push((
            None,
            format!("{:.2} mm thick, {pc_t:.0} % of the wall", g.thickness),
            (
                measured,
                format!("at most {to:.2} mm ({} x the wall)", l.thick),
            ),
            fix(
                format!(
                    "Thin the gusset to {:.2} to {to:.2} mm ({} to {} x the wall).",
                    l.note * l.nominal,
                    l.note,
                    l.thick
                ),
                "A thinner gusset braces less; add a gusset if it must.",
            ),
        ));
    } else if t >= l.note - 1e-6 {
        out.push((
            Some(Severity::Note),
            format!(
                "{:.2} mm thick, {pc_t:.0} % of the wall: a sink may show where it matters",
                g.thickness
            ),
            (
                measured,
                format!(
                    "{} to {} x the wall ({:.2} to {:.2} mm)",
                    l.note,
                    l.thick,
                    l.note * l.nominal,
                    l.thick * l.nominal
                ),
            ),
            fix(
                format!(
                    "Thin the gusset to {:.2} mm ({} x the wall) where a sink must not show.",
                    l.note * l.nominal,
                    l.note
                ),
                "A thinner gusset braces less.",
            ),
        ));
    }
    if g.sharp {
        out.push((
            Some(Severity::Note),
            format!("sharp inside corner where it meets the {}: air is trapped there", g.braced_kind),
            (
                "inside radius 0 mm".into(),
                format!("inside radius at least {:.2} mm (the MOLD-CORNER limit)", l.radius),
            ),
            fix(
                format!("Round the corner between the gusset and the {} with a radius of at least {:.2} mm.", g.braced_kind, l.radius),
                "A little more material in the corner.",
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
        let extra = format!(
            "The gusset is {:.1} mm high, {:.0} % of the {:.1} mm {} it braces (height ratio {h:.2}), and {:.2} mm thick, {:.0} % of the nominal wall of {nominal:.2} mm (thickness ratio {t:.2}). Its base along the wall is {:.1} mm; about {TYPICAL_BASE} x the wall ({:.1} mm) is typical (a tip, not a limit).",
            g.height,
            100.0 * h,
            g.braced_height,
            g.braced_kind,
            g.thickness,
            100.0 * t,
            g.length,
            TYPICAL_BASE * nominal,
        );
        let detail = format!("gusset faces {label} on face F{} near {}", g.base, p3(g.at));
        for (severity, what, measure, first_fix) in rows(&g, &l) {
            out.push(hit(
                rules,
                HitSpec {
                    rule: "MOLD-GUSSET",
                    severity,
                    what: format!(
                        "gusset {label} (height ratio {h:.2}, thickness ratio {t:.2}): {what}"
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
