//! Gussets (MOLD-GUSSET): two opposite plane faces that stand on the same base plane, whose
//! free edge is sloped (a leaning face runs along it and the face is not a rectangle, as a
//! triangle or a trapezoid is) and that run into a boss (a round convex cylinder along the base normal) or
//! into a wall or rib are a gusset. The check compares its height with the braced feature,
//! its thickness with the nominal wall, and looks for a sharp inside corner at the braced
//! feature (CamCraftLabs#624). The rib check leaves a gusset out (`ribs::find`).
//! Provenance: our own geometry; the limits and the sources are in data/mold/rules.json.

use crate::hit::{Hit, HitSpec, face_list, hit, p3};
use crate::ribs::{inside_neighbours, opposite};
use crate::rules::Rules;
use crate::sample::Field;
use crate::topo::{is_concave, is_sharp, middle, pair};
use findings::{Confidence, Severity, Suggestion};
use machinability::brep::{Brep, Face};
use machinability::geom::{V, cross, dot, len, sub, unit};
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

/// The lowest plane that both sides stand on (each meets it at an inside corner, directly or
/// through an inside fillet); the two may be pieces of one plane that the CAD kernel split.
fn base_of(brep: &Brep, inside: &[BTreeSet<usize>], a: &Face, b: &Face) -> Option<usize> {
    let planes = |f: &Face| -> Vec<&Face> {
        inside[f.id]
            .iter()
            .filter_map(|p| brep.faces.get(*p))
            .filter(|p| p.kind == "plane" && dot(p.normal, f.normal).abs() < 0.2)
            .collect()
    };
    let (pa, pb) = (planes(a), planes(b));
    let height = |f: &Face| f.origin.map_or(f64::MAX, |o| dot(o, f.normal));
    pa.iter()
        .filter(|p| pb.iter().any(|q| q.id == p.id || coplanar(p, q)))
        .min_by(|p, q| height(p).total_cmp(&height(q)))
        .map(|p| p.id)
}

/// The convex cylinders on the axis and radius of `c` (a boss that the CAD kernel split).
fn boss_lump<'a>(brep: &'a Brep, c: &Face) -> Vec<&'a Face> {
    let (Some(ax), Some(o), Some(r)) = (c.axis, c.origin, c.radius) else {
        return Vec::new();
    };
    brep.faces
        .iter()
        .filter(|f| {
            let (Some(fa), Some(fo), Some(fr)) = (f.axis, f.origin, f.radius) else {
                return false;
            };
            let d = sub(fo, o);
            let off = sub(
                d,
                [ax[0] * dot(d, ax), ax[1] * dot(d, ax), ax[2] * dot(d, ax)],
            );
            f.concave == Some(false)
                && len(cross(fa, ax)) < 1e-4
                && (fr - r).abs() < 1e-4
                && len(off) < 1e-3
        })
        .collect()
}

/// The extent of the faces along `up`.
fn span(faces: &[&Face], up: V) -> f64 {
    let (mut lo, mut hi) = (f64::MAX, f64::MIN);
    for v in faces.iter().flat_map(|f| f.vertices.iter()) {
        lo = lo.min(dot(*v, up));
        hi = hi.max(dot(*v, up));
    }
    if lo > hi { 0.0 } else { hi - lo }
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

/// What a gusset braces: (height, kind, faces).
type Braced = (f64, &'static str, Vec<usize>);

/// The bosses (round about the base normal) and the walls or ribs (square to the gusset) that
/// the side faces run into.
fn braced_by(
    brep: &Brep,
    inside: &[BTreeSet<usize>],
    sides: [&Face; 2],
    skip: usize,
) -> Vec<Braced> {
    let (up, along) = (
        brep.faces[skip].normal,
        unit(cross(sides[0].normal, brep.faces[skip].normal)),
    );
    let mut out = Vec::new();
    let mut done: BTreeSet<usize> = BTreeSet::new();
    for c in sides.iter().flat_map(|s| inside[s.id].iter()) {
        let Some(c) = brep.faces.get(*c) else {
            continue;
        };
        if c.id == skip || sides.iter().any(|s| s.id == c.id) {
            continue;
        }
        let boss = c.kind == "cylinder"
            && c.concave == Some(false)
            && c.axis.is_some_and(|x| dot(x, up).abs() > 0.99);
        let wall =
            c.kind == "plane" && dot(c.normal, up).abs() < 0.2 && dot(c.normal, along).abs() > 0.8;
        if boss && !done.contains(&c.id) {
            let lump = boss_lump(brep, c);
            done.extend(lump.iter().map(|f| f.id));
            out.push((span(&lump, up), "boss", lump.iter().map(|f| f.id).collect()));
        } else if wall && done.insert(c.id) {
            out.push((brep.extent(c, up), "wall or rib", vec![c.id]));
        }
    }
    out
}

pub fn find(brep: &Brep, field: &Field) -> Vec<Gusset> {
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
        let Some(base) = base_of(brep, &inside, a, b) else {
            continue;
        };
        let up = brep.faces[base].normal;
        let along = unit(cross(a.normal, up));
        let (length, height) = (brep.extent(a, along), brep.extent(a, up));
        if height < w || length <= 0.0 || a.area >= FILL * length * height || !sloped(brep, a, up) {
            continue;
        }
        let braced = braced_by(brep, &inside, [a, b], base);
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

pub fn check(rules: &Rules, brep: &Brep, field: &Field, nominal: f64) -> Result<Vec<Hit>, String> {
    let l = Limits {
        height: rules.limit("MOLD-GUSSET", "height_ratio")?,
        thick: rules.limit("MOLD-GUSSET", "thickness_ratio")?,
        note: rules.limit("MOLD-GUSSET", "thickness_note_ratio")?,
        radius: crate::corners::radius_limit(rules, Some(nominal))?,
        nominal,
    };
    let mut out = Vec::new();
    for g in find(brep, field) {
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
