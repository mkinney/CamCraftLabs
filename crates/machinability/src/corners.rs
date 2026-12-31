//! Sharp inside corners: zero radius. The rounded ones are in radii.rs.
//! Provenance: a rotating tool leaves its own radius in an inside corner (machining texts, rules.json);
//! the geometry is our own.

use crate::access::{self, Access};
use crate::bodies;
use crate::brep::{Brep, Edge, Face, edge_dir, edge_len};
use crate::cornergeo::{self, Wall};
use crate::cornerrun::Runs;
use crate::geom::{Mesh, Tri, V, add, cross, dot, len, ray_tri, scale, sub, unit};
use crate::rules::{Hit, HitSpec, Rules, SQUARE_PART, hit_with, p3};
use crate::settings::{Settings, label};
use crate::squarefit;
use crate::text::{f1, sentences, tr};

/// What makes a corner another problem than its neighbours: each kind has its own measured value, so
/// "fix all like this" never takes one of another kind.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Kind {
    /// Between two flat walls that the tool touches.
    Flat,
    /// Beside a round wall or another curved one.
    Round,
    /// Beside a flat that is too short for the tool, so the walls after it count too.
    Short,
}

/// A sharp inside corner.
#[derive(Debug, Clone, Copy)]
struct Corner {
    /// Its edge, an index in `brep.edges`.
    edge: usize,
    /// The tool axis that it runs along.
    axis: V,
    kind: Kind,
    /// The tool leaves less than [`LEFT`] in it.
    little: bool,
}

/// A corner counts when the smallest tool leaves at least this much material in it, in mm: a wall
/// that bends by a few degrees is milled within any usual tolerance. Our own number
/// (docs/decisions/1356-open-corner.md, docs/decisions/1635-corners.md).
const LEFT: f64 = 0.1;
/// A closed corner that turns by more than this counts however little the tool leaves, in degrees:
/// 60 is the corner of a hexagon, which something has to fit into; 45, that of an octagon, can be a
/// round wall drawn with flats. Our own number (docs/decisions/1635-corners.md).
const REAL_CORNER: f64 = 50.0;
/// A corner of that turn that is drawn in small flats counts in the same way when the tool leaves at
/// least this share of what it leaves without the flats. In a round of radius r the tool leaves the
/// share 1 - r/R, so one of more than half the radius of the tool is none. Our own number
/// (docs/decisions/1635-corners.md).
const SHARE: f64 = 0.5;
/// The walls after a short flat make the corner another one when the tool leaves more than this many
/// times what the two walls beside it make it leave.
const MORE: f64 = 1.1;

/// The walls of the edge at its middle when it is a straight inside corner, between flat or round
/// walls (CamCraftLabs#1635).
fn sharp_edge(brep: &Brep, e: &Edge) -> Option<[Wall; 2]> {
    let [fa, fb] = e.faces.as_slice() else {
        return None;
    };
    let (a, b) = (brep.faces.get(*fa)?, brep.faces.get(*fb)?);
    if !e.line || edge_len(e) < 0.5 {
        return None;
    }
    let walls = cornergeo::walls(brep, e)?;
    let [na, nb] = walls.map(|w| w.normal);
    // Before the look at the triangles, since it costs least.
    if len(cross(na, nb)) < 0.02 {
        return None;
    }
    let inside = if a.kind == "plane" && b.kind == "plane" {
        is_concave(a, b, e.mid)
    } else {
        starts_in_front(na, b, nb, e.mid)
            .or_else(|| starts_in_front(nb, a, na, e.mid))
            .unwrap_or_else(|| lies_in_front(na, b, e.mid))
    };
    inside.then_some(walls)
}

/// The sharp inside corners: a concave edge that runs along a tool axis, with the void closed on at
/// least three sides across that axis, or with no tool from a side that can cut it
/// (CamCraftLabs#1356), where the smallest tool leaves more than a slight bend has. Bends with only
/// small flats between them count together (cornerrun.rs).
fn sharp_corners(brep: &Brep, mesh: &Mesh, acc: &Access, s: &Settings) -> Vec<Corner> {
    let mut out = Vec::new();
    let frame = brep.frame();
    let mut runs = None;
    for (i, e) in brep.edges.iter().enumerate() {
        let Some(walls) = sharp_edge(brep, e) else {
            continue;
        };
        let (fa, fb) = (e.faces[0], e.faces[1]);
        let d = edge_dir(e);
        let along = |t: &V| dot(*t, d).abs() > 0.9999;
        if !s.directions.iter().any(along) {
            continue;
        }
        let [na, nb] = walls.map(|w| w.normal);
        let alone = cornergeo::left(&walls, s.tool_min_radius);
        let run = runs
            .get_or_insert_with(|| Runs::new(brep))
            .left(i, &walls, s.tool_min_radius)
            .unwrap_or_default();
        let left = alone.max(run.most) >= LEFT;
        let real = cornergeo::turn(&walls).to_degrees() >= REAL_CORNER
            || run.turn >= REAL_CORNER && run.share >= SHARE;
        // A slight bend is none, open or closed (CamCraftLabs#1636).
        if !left && !real {
            continue;
        }
        // The corner counts for a direction that runs along the edge and that reaches both walls, or
        // the two that the tool touches: it has no room in front of a tiny flat in a narrow corner.
        let short = run.most > MORE * alone;
        let reached =
            |k: usize, faces: [usize; 2]| faces.iter().all(|f| acc.face_reach(*f, k) >= 0.5);
        let Some((_, axis)) =
            s.directions.iter().enumerate().find(|(k, t)| {
                along(t) && (reached(*k, [fa, fb]) || short && reached(*k, run.faces))
            })
        else {
            continue;
        };
        if enclosed(frame, mesh, e.mid, na, nb, *axis)
            || left && !cut_from_a_side(mesh, e, na, nb, s)
        {
            let flat = |f: &usize| brep.faces.get(*f).is_some_and(|f| f.kind == "plane");
            out.push(Corner {
                edge: i,
                axis: *axis,
                kind: if !e.faces.iter().all(flat) {
                    Kind::Round
                } else if short {
                    Kind::Short
                } else {
                    Kind::Flat
                },
                little: !left,
            });
        }
    }
    out
}

/// The findings of the sharp inside corners. In a design with several bodies each body is also
/// looked at alone: a key that stands in its pocket hides the corners it has to fit into, and the
/// pocket is milled without it (CamCraftLabs#1285).
pub fn sharp(rules: &Rules, brep: &Brep, mesh: &Mesh, acc: &Access, s: &Settings) -> Vec<Hit> {
    let mut found = sharp_corners(brep, mesh, acc, s);
    let all = bodies::bodies(brep);
    // The mesh of each body with a corner, for the advice.
    let mut alone: Vec<Option<Mesh>> = (0..all.count).map(|_| None).collect();
    if all.count > 1 {
        let body = |e: &Edge| e.faces.first().and_then(|f| all.of.get(*f)).copied();
        let along = |e: &Edge| {
            let d = edge_dir(e);
            s.directions.iter().any(|t| dot(*t, d).abs() > 0.9999)
        };
        for (k, slot) in alone.iter_mut().enumerate() {
            let edges: Vec<usize> = (0..brep.edges.len())
                .filter(|i| body(&brep.edges[*i]) == Some(k))
                .collect();
            let hidden = edges.iter().any(|i| {
                let e = &brep.edges[*i];
                along(e) && sharp_edge(brep, e).is_some() && !found.iter().any(|c| c.edge == *i)
            });
            if !hidden && !found.iter().any(|c| edges.contains(&c.edge)) {
                continue;
            }
            // `part` keeps the edges of the body in their order.
            let (part, _) = bodies::part(brep, &all, k);
            let mesh = Mesh::from_brep(&part);
            if hidden {
                let acc = access::compute(&mesh, s);
                for c in sharp_corners(&part, &mesh, &acc, s) {
                    let edge = edges.get(c.edge).copied();
                    if let Some(edge) = edge.filter(|i| !found.iter().any(|c| c.edge == *i)) {
                        found.push(Corner { edge, ..c });
                    }
                }
            }
            *slot = Some(mesh);
        }
        found.sort_by_key(|c| c.edge);
    }
    let ends = if found.is_empty() {
        Vec::new()
    } else {
        squarefit::square_ends(brep)
    };
    let mut out = Vec::new();
    for c in found {
        let (i, axis) = (c.edge, c.axis);
        let e = &brep.edges[i];
        let (fa, fb) = (e.faces[0], e.faces[1]);
        let own = all.of.get(fa).and_then(|k| alone.get(*k)?.as_ref());
        let why = squarefit::why(brep, own.unwrap_or(mesh), i, &ends, s);
        let mut extra = tr!("corner.sharp.why", r = s.tool_min_radius);
        if c.little {
            let little = tr!("sharp.corner.little", least = LEFT, deg = REAL_CORNER);
            extra = sentences(&[extra, little]);
        }
        let met: &[&str] = if why.is_some() { &[SQUARE_PART] } else { &[] };
        out.push(hit_with(
            rules,
            HitSpec {
                rule: "MACH-SHARP-CORNER",
                severity: None,
                what: tr!(
                    "corner.sharp.what",
                    a = fa,
                    b = fb,
                    length = f1(edge_len(e)),
                    axis = label(axis)
                ),
                detail: tr!("corner.sharp.at", a = fa, b = fb, at = p3(e.mid)),
                measure: Some((
                    match c.kind {
                        Kind::Flat => tr!("corner.sharp.measure"),
                        Kind::Round => tr!("sharp.corner.round"),
                        Kind::Short => tr!("sharp.corner.short"),
                    },
                    tr!("corner.sharp.limit", r = s.tool_min_radius),
                )),
                extra: match why {
                    Some(w) => sentences(&[extra, w.text(s)]),
                    None => extra,
                },
                faces: vec![fa, fb],
                at: e.mid,
            },
            met,
        ));
    }
    out
}

/// True when an allowed direction across the edge lets an end mill cut the corner sharp: the
/// square end of the tool fits between the two walls with its tip on the edge, and the whole
/// width of the smallest tool is free, at a quarter, a half and three quarters of the edge.
fn cut_from_a_side(mesh: &Mesh, e: &Edge, na: V, nb: V, s: &Settings) -> bool {
    // About 1 degree, as a wall counts in access.rs.
    const LEAN: f64 = 0.02;
    let d = edge_dir(e);
    let within = |v: V| dot(v, na) >= -LEAN && dot(v, nb) >= -LEAN;
    let clear = scale(unit(add(na, nb)), 0.05);
    s.directions.iter().any(|t| {
        if dot(*t, d).abs() > LEAN || !within(*t) {
            return false;
        }
        let beside = unit(cross(d, *t));
        [beside, scale(beside, -1.0)].iter().any(|w| {
            within(*w)
                && [0.25, 0.5, 0.75].iter().all(|k| {
                    let tip = add(add(e.a, scale(sub(e.b, e.a), *k)), clear);
                    // The tip, the axis and just inside the far flank of the tool.
                    [0.0, 1.0, 1.9].iter().all(|r| {
                        let p = add(tip, scale(*w, r * s.tool_min_radius));
                        !mesh.blocked(p, *t)
                    })
                })
        })
    })
}

/// True when the void beside the corner is closed on at least three of four sides in the
/// plane across the tool axis: a pocket, slot end or window, not a rib or a step.
fn enclosed(frame: Option<V>, mesh: &Mesh, mid: V, n1: V, n2: V, axis: V) -> bool {
    let p = add(mid, scale(unit(add(n1, n2)), 0.05));
    // The four sides lie square to the tool along the part's own directions, not along the
    // axes of the file (CamCraftLabs#1212).
    let reference = if axis[2].abs() < 0.9 {
        [0.0, 0.0, 1.0]
    } else {
        frame.unwrap_or([1.0, 0.0, 0.0])
    };
    let u = unit(cross(axis, reference));
    let v = cross(axis, u);
    [u, scale(u, -1.0), v, scale(v, -1.0)]
        .iter()
        .filter(|d| mesh.blocked(p, **d))
        .count()
        >= 3
}

/// True when the face `b`, which looks to `nb` at `mid`, starts there towards the front of a face
/// that looks to `na`, false when it starts towards its back; none when the triangles beside `mid`
/// do not tell. A whole triangle of an L-shaped face can lie on the other side than the face does
/// at the edge.
fn starts_in_front(na: V, b: &Face, nb: V, mid: V) -> Option<bool> {
    let across = sub(na, scale(nb, dot(na, nb)));
    if len(across) < 1e-6 {
        return None;
    }
    let across = unit(across);
    let on_face = |step: f64| {
        // From just above the face straight down on it.
        let from = add(add(mid, scale(across, step)), scale(nb, 0.01));
        b.triangles.iter().any(|t| {
            let corner = |i: usize| b.vertices.get(t[i]).copied();
            let (Some(p), Some(q), Some(r)) = (corner(0), corner(1), corner(2)) else {
                return false;
            };
            let tri = Tri {
                a: p,
                b: q,
                c: r,
                n: nb,
                face: b.id,
                area: 0.0,
            };
            ray_tri(from, scale(nb, -1.0), &tri).is_some_and(|d| d < 0.02)
        })
    };
    match (on_face(1e-3), on_face(-1e-3)) {
        (true, false) => Some(true),
        (false, true) => Some(false),
        _ => None,
    }
}

/// True when the triangle of `b` nearest to `mid` lies in front of a face that looks to `na`.
fn lies_in_front(na: V, b: &Face, mid: V) -> bool {
    let near = b
        .triangles
        .iter()
        .filter_map(|t| {
            let v = [
                b.vertices.get(t[0])?,
                b.vertices.get(t[1])?,
                b.vertices.get(t[2])?,
            ];
            let d = v
                .iter()
                .map(|p| len(sub(**p, mid)))
                .fold(f64::MAX, f64::min);
            let c = scale(add(add(*v[0], *v[1]), *v[2]), 1.0 / 3.0);
            Some((d, c))
        })
        .min_by(|x, y| x.0.total_cmp(&y.0));
    near.is_some_and(|(_, c)| dot(sub(c, mid), na) > 1e-6)
}

/// True when face `b` bends towards the front of face `a` at the edge midpoint. A curved face is
/// judged by its triangles alone.
pub(crate) fn is_concave(a: &Face, b: &Face, mid: V) -> bool {
    let flat = (b.kind == "plane").then(|| starts_in_front(a.normal, b, b.normal, mid));
    flat.flatten()
        .unwrap_or_else(|| lies_in_front(a.normal, b, mid))
}
