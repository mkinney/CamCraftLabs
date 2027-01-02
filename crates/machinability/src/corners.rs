//! Sharp inside corners: zero radius. The rounded ones are in radii.rs.
//! Provenance: a rotating tool leaves its own radius in an inside corner (machining texts, rules.json);
//! the geometry is our own.

use crate::access::{self, Access};
use crate::bodies;
use crate::brep::{Brep, Edge, Face, edge_dir, edge_len};
use crate::cornergeo::{self, Wall};
use crate::cornerjudge::{LEFT, REAL_CORNER, judge};
use crate::cornerroom::Rooms;
use crate::geom::{Mesh, Tri, V, add, cross, dot, len, ray_tri, scale, sub, unit};
use crate::rules::{Hit, HitSpec, Rules, SQUARE_PART, hit_with, p3};
use crate::settings::{Settings, label};
use crate::squarefit;
use crate::stand::{Stand, reference};
use crate::text::{f1, sentences, tr};
use std::cell::OnceCell;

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

/// A sharp inside corner: its edge (an index in `brep.edges`) and the tool axis it runs along.
type Corner = (usize, Along);

/// The tool axis that a corner runs along, and what the corner is for a tool on it.
#[derive(Debug, Clone, Copy)]
struct Along {
    axis: V,
    kind: Kind,
    /// The tool leaves less than [`LEFT`] in it.
    little: bool,
}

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

/// The direction indices a corner counts for: the chosen setups, or every direction of the settings
/// when no setup was chosen (CamCraftLabs#1663). A corner counts only for a side that a setup uses,
/// so more sides to choose from never make a part worse.
fn chosen(setups: &[usize], directions: &[V]) -> Vec<usize> {
    if setups.is_empty() {
        return (0..directions.len()).collect();
    }
    setups
        .iter()
        .filter_map(|&k| (k < directions.len()).then_some(k))
        .collect()
}

/// The sharp inside corners: a concave edge that runs along a tool axis, with the void closed on at
/// least three sides across that axis, or with no tool from a side that can cut it
/// (CamCraftLabs#1356), where the smallest tool leaves more than a slight bend has (cornerjudge.rs).
fn sharp_corners(
    brep: &Brep,
    mesh: &Mesh,
    acc: &Access,
    s: &Settings,
    setups: &[usize],
) -> Vec<Corner> {
    let mut out = Vec::new();
    let frame = Stand::new(brep, &s.directions).frame();
    let dirs = chosen(setups, &s.directions);
    let sides: Vec<V> = dirs.iter().map(|&k| s.directions[k]).collect();
    let mut rooms = None;
    // How much of each face a tool reaches, for each direction that a corner asks about.
    let reach: Vec<OnceCell<Vec<f64>>> = s.directions.iter().map(|_| OnceCell::new()).collect();
    let reached = |k: usize, faces: [usize; 2]| {
        let all = reach[k].get_or_init(|| acc.faces_reach(brep.faces.len(), k));
        faces.iter().all(|f| all.get(*f).is_some_and(|s| *s >= 0.5))
    };
    for (i, e) in brep.edges.iter().enumerate() {
        let Some(walls) = sharp_edge(brep, e) else {
            continue;
        };
        let (fa, fb) = (e.faces[0], e.faces[1]);
        let d = edge_dir(e);
        let along = |t: &V| dot(*t, d).abs() > 0.9999;
        if !sides.iter().any(along) {
            continue;
        }
        let [na, nb] = walls.map(|w| w.normal);
        let rooms = rooms.get_or_insert_with(|| Rooms::new(brep));
        // A tool from the first of these directions decides when it reaches both walls.
        let first = sides.iter().position(along);
        let own = || first.is_some_and(|j| reached(dirs[j], [fa, fb]));
        // A slight bend is none, open or closed (CamCraftLabs#1636).
        let Some(bend) = judge(rooms, e, &walls, s.tool_min_radius, own) else {
            continue;
        };
        // The corner counts for a direction that runs along the edge and that reaches both walls, or
        // the two that the tool touches: it has no room in front of a tiny flat in a narrow corner.
        let Some((_, axis)) = sides.iter().enumerate().find(|(j, t)| {
            along(t)
                && (reached(dirs[*j], [fa, fb]) || bend.short.is_some_and(|f| reached(dirs[*j], f)))
        }) else {
            continue;
        };
        if enclosed(frame, mesh, e.mid, na, nb, *axis)
            || !bend.little && !cut_from_a_side(mesh, e, na, nb, s)
        {
            let flat = |f: &usize| brep.faces.get(*f).is_some_and(|f| f.kind == "plane");
            let along = Along {
                axis: *axis,
                kind: if !e.faces.iter().all(flat) {
                    Kind::Round
                } else if bend.short.is_some() {
                    Kind::Short
                } else {
                    Kind::Flat
                },
                little: bend.little,
            };
            out.push((i, along));
        }
    }
    out
}

/// The findings of the sharp inside corners. In a design with several bodies each body is also
/// looked at alone: a key that stands in its pocket hides the corners it has to fit into, and the
/// pocket is milled without it (CamCraftLabs#1285).
pub fn sharp(
    rules: &Rules,
    brep: &Brep,
    mesh: &Mesh,
    acc: &Access,
    s: &Settings,
    setups: &[usize],
) -> Vec<Hit> {
    let mut found = sharp_corners(brep, mesh, acc, s, setups);
    let all = bodies::bodies(brep);
    // The mesh of each body with a corner, for the advice.
    let mut alone: Vec<Option<Mesh>> = (0..all.count).map(|_| None).collect();
    if all.count > 1 {
        let sides: Vec<V> = chosen(setups, &s.directions)
            .iter()
            .map(|&k| s.directions[k])
            .collect();
        let body = |e: &Edge| e.faces.first().and_then(|f| all.of.get(*f)).copied();
        let along = |e: &Edge| {
            let d = edge_dir(e);
            sides.iter().any(|t| dot(*t, d).abs() > 0.9999)
        };
        for (k, slot) in alone.iter_mut().enumerate() {
            let edges: Vec<usize> = (0..brep.edges.len())
                .filter(|i| body(&brep.edges[*i]) == Some(k))
                .collect();
            let hidden = edges.iter().any(|i| {
                let e = &brep.edges[*i];
                along(e) && sharp_edge(brep, e).is_some() && !found.iter().any(|(j, _)| j == i)
            });
            if !hidden && !found.iter().any(|(i, _)| edges.contains(i)) {
                continue;
            }
            // `part` keeps the edges of the body in their order.
            let (part, _) = bodies::part(brep, &all, k);
            let mesh = Mesh::from_brep(&part);
            if hidden {
                let acc = access::compute(&part, &mesh, s);
                for (i, axis) in sharp_corners(&part, &mesh, &acc, s, setups) {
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
    for (i, c) in found {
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
                    axis = label(c.axis)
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
/// width of the smallest tool is free, at a quarter, a half and three quarters of the edge. An
/// offered side counts here even when no setup uses it (CamCraftLabs#1663): the machine can come
/// from any side it is offered, to cut a corner open from the side.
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
    let u = unit(cross(axis, reference(frame, axis)));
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
