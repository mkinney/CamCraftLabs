//! Sharp inside corners: zero radius. The rounded ones are in radii.rs.
//! Provenance: a rotating tool leaves its own radius in an inside corner (machining texts, rules.json);
//! the geometry is our own.

use crate::access::{self, Access};
use crate::bodies;
use crate::brep::{Brep, Edge, Face, edge_dir, edge_len};
use crate::geom::{Mesh, Tri, V, add, cross, dot, len, ray_tri, scale, sub, unit};
use crate::rules::{Hit, HitSpec, Rules, SQUARE_PART, hit_with, p3};
use crate::settings::{Settings, label};
use crate::squarefit;
use crate::text::{f1, sentences, tr};

/// A sharp inside corner: its edge (an index in `brep.edges`) and the tool axis it runs along.
type Corner = (usize, V);

/// A corner that is open on two sides counts when the smallest tool leaves at least this much
/// material in it, in mm: an outline that bends by a few degrees is milled within any usual
/// tolerance. Our own number (docs/decisions/1356-open-corner.md).
const OPEN_CORNER: f64 = 0.1;

/// True when the edge is a straight inside corner between two planes.
fn sharp_edge(brep: &Brep, e: &Edge) -> bool {
    let (Some(a), Some(b)) = (
        e.faces.first().and_then(|f| brep.faces.get(*f)),
        e.faces.get(1).and_then(|f| brep.faces.get(*f)),
    ) else {
        return false;
    };
    e.faces.len() == 2
        && e.line
        && a.kind == "plane"
        && b.kind == "plane"
        && edge_len(e) >= 0.5
        && len(cross(a.normal, b.normal)) >= 0.02
        && is_concave(a, b, e.mid)
}

/// The sharp inside corners: a concave edge between two planes that runs along a tool axis, with
/// the void closed on at least three sides across that axis, or with no tool from a side that can
/// cut it (CamCraftLabs#1356).
fn sharp_corners(brep: &Brep, mesh: &Mesh, acc: &Access, s: &Settings) -> Vec<Corner> {
    let mut out = Vec::new();
    let frame = brep.frame();
    for (i, e) in brep.edges.iter().enumerate() {
        if !sharp_edge(brep, e) {
            continue;
        }
        let (fa, fb) = (e.faces[0], e.faces[1]);
        // The corner counts for a direction that runs along the edge and that reaches both walls.
        let d = edge_dir(e);
        let Some((_, axis)) = s.directions.iter().enumerate().find(|(k, t)| {
            dot(**t, d).abs() > 0.9999
                && acc.face_reach(fa, *k) >= 0.5
                && acc.face_reach(fb, *k) >= 0.5
        }) else {
            continue;
        };
        let (na, nb) = (brep.faces[fa].normal, brep.faces[fb].normal);
        if enclosed(frame, mesh, e.mid, na, nb, *axis)
            || left_by_tool(na, nb, s) >= OPEN_CORNER && !cut_from_a_side(mesh, e, na, nb, s)
        {
            out.push((i, *axis));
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
                along(e) && sharp_edge(brep, e) && !found.iter().any(|(j, _)| j == i)
            });
            if !hidden && !found.iter().any(|(i, _)| edges.contains(i)) {
                continue;
            }
            // `part` keeps the edges of the body in their order.
            let (part, _) = bodies::part(brep, &all, k);
            let mesh = Mesh::from_brep(&part);
            if hidden {
                let acc = access::compute(&part, &mesh, s);
                for (i, axis) in sharp_corners(&part, &mesh, &acc, s) {
                    if let Some(i) = edges.get(i).filter(|i| !found.iter().any(|(j, _)| j == *i)) {
                        found.push((*i, axis));
                    }
                }
            }
            *slot = Some(mesh);
        }
        found.sort_by_key(|(i, _)| *i);
    }
    let ends = if found.is_empty() {
        Vec::new()
    } else {
        squarefit::square_ends(brep)
    };
    let mut out = Vec::new();
    for (i, axis) in found {
        let e = &brep.edges[i];
        let (fa, fb) = (e.faces[0], e.faces[1]);
        let own = all.of.get(fa).and_then(|k| alone.get(*k)?.as_ref());
        let why = squarefit::why(brep, own.unwrap_or(mesh), i, &ends, s);
        let extra = tr!("corner.sharp.why", r = s.tool_min_radius);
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
                    tr!("corner.sharp.measure"),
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

/// The distance in mm from the corner to the round that the smallest tool leaves in it.
fn left_by_tool(na: V, nb: V, s: &Settings) -> f64 {
    // The tool touches both walls; half the turn between them sets how far it stays away.
    let half = ((1.0 + dot(na, nb)) / 2.0).max(1e-9).sqrt();
    s.tool_min_radius * (1.0 / half - 1.0)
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

/// True when the plane face `b` starts at `mid` towards the front of face `a`, false when it
/// starts towards its back; none when the triangles beside `mid` do not tell. A whole triangle
/// of an L-shaped face can lie on the other side than the face does at the edge.
fn starts_in_front(a: &Face, b: &Face, mid: V) -> Option<bool> {
    let across = sub(a.normal, scale(b.normal, dot(a.normal, b.normal)));
    if b.kind != "plane" || len(across) < 1e-6 {
        return None;
    }
    let across = unit(across);
    let on_face = |step: f64| {
        // From just above the face straight down on it.
        let from = add(add(mid, scale(across, step)), scale(b.normal, 0.01));
        b.triangles.iter().any(|t| {
            let corner = |i: usize| b.vertices.get(t[i]).copied();
            let (Some(p), Some(q), Some(r)) = (corner(0), corner(1), corner(2)) else {
                return false;
            };
            let tri = Tri {
                a: p,
                b: q,
                c: r,
                n: b.normal,
                face: b.id,
                area: 0.0,
            };
            ray_tri(from, scale(b.normal, -1.0), &tri).is_some_and(|d| d < 0.02)
        })
    };
    match (on_face(1e-3), on_face(-1e-3)) {
        (true, false) => Some(true),
        (false, true) => Some(false),
        _ => None,
    }
}

/// True when face `b` bends towards the front of face `a` at the edge midpoint.
pub(crate) fn is_concave(a: &Face, b: &Face, mid: V) -> bool {
    if let Some(front) = starts_in_front(a, b, mid) {
        return front;
    }
    let near = |f: &Face| {
        f.triangles
            .iter()
            .filter_map(|t| {
                let v = [
                    f.vertices.get(t[0])?,
                    f.vertices.get(t[1])?,
                    f.vertices.get(t[2])?,
                ];
                let d = v
                    .iter()
                    .map(|p| len(sub(**p, mid)))
                    .fold(f64::MAX, f64::min);
                let c = scale(add(add(*v[0], *v[1]), *v[2]), 1.0 / 3.0);
                Some((d, c))
            })
            .min_by(|x, y| x.0.total_cmp(&y.0))
            .map(|(_, c)| c)
    };
    near(b).is_some_and(|c| dot(sub(c, mid), a.normal) > 1e-6)
}
