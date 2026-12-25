//! Inside corners: zero radius, radius below the smallest tool, and radius too deep for its tool.
//! Provenance: a rotating tool leaves its own radius in an inside corner (machining texts, rules.json);
//! the geometry is our own.

use crate::access::{self, Access};
use crate::bodies;
use crate::brep::{Brep, Edge, Face, edge_dir, edge_len};
use crate::cyl::{self, CylGroup};
use crate::geom::{Mesh, V, add, cross, dot, len, scale, sub, unit};
use crate::rules::{Hit, HitSpec, Rules, SQUARE_PART, hit, hit_with, p3};
use crate::settings::{Settings, label};
use crate::squarefit;
use crate::text::{f1, f2, faces_near, sentences, tr};

/// A sharp inside corner: its edge (an index in `brep.edges`) and the tool axis it runs along.
type Corner = (usize, V);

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

/// The sharp inside corners: a concave edge between two planes that runs along a tool axis,
/// with the void closed on at least three sides across that axis.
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
        if enclosed(frame, mesh, e.mid, na, nb, *axis) {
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
                let acc = access::compute(&mesh, s);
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

/// True when face `b` bends towards the front of face `a` at the edge midpoint.
pub(crate) fn is_concave(a: &Face, b: &Face, mid: V) -> bool {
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

/// Inside radii (arcs that do not go round) against the smallest tool and the depth.
/// Arcs of one radius that lie close together (the corners at one end of a slot) are one finding.
pub fn radii(rules: &Rules, brep: &Brep, s: &Settings) -> Vec<Hit> {
    let mut clusters: Vec<Vec<CylGroup>> = Vec::new();
    for g in cyl::groups(brep).into_iter().filter(|g| !g.is_hole()) {
        let near = |c: &Vec<CylGroup>| {
            c.iter().any(|o| {
                (o.radius - g.radius).abs() < 1e-3
                    // The reach is a heuristic cut, and two corners that lie exactly on it
                    // (the snap-root parts: 3.0 mm apart at r 0.5) stay two findings, not one:
                    // a turn of the part moves the distance by a rounding error, so a distance
                    // at the cut, within that error, does not cluster (CamCraftLabs#1255).
                    && len(sub(o.centre, g.centre)) < 4.0 * g.radius + 1.0 - 1e-9
            })
        };
        match clusters.iter_mut().find(|c| near(c)) {
            Some(c) => c.push(g),
            None => clusters.push(vec![g]),
        }
    }
    let mut out = Vec::new();
    for c in &clusters {
        let Some(g) = c.first() else { continue };
        let at = g.centre;
        let ids: Vec<usize> = c.iter().flat_map(|g| g.faces.clone()).collect();
        let list: Vec<String> = ids.iter().map(usize::to_string).collect();
        let place = faces_near(&list.join(", "), &p3(at));
        let depth = c.iter().map(|g| g.depth).fold(0.0, f64::max);
        if g.radius < s.tool_min_radius - 1e-6 {
            out.push(hit(
                rules,
                HitSpec {
                    rule: "MACH-SMALL-RADIUS",
                    severity: None,
                    what: tr!("corner.small.what", r = f2(g.radius)),
                    detail: place.clone(),
                    measure: Some((
                        tr!("corner.small.measure", r = f2(g.radius)),
                        tr!("corner.small.limit", r = s.tool_min_radius),
                    )),
                    extra: String::new(),
                    faces: ids.clone(),
                    at,
                },
            ));
        }
        let ratio = depth / (2.0 * g.radius);
        if ratio > s.max_depth_ratio {
            out.push(hit(
                rules,
                HitSpec {
                    rule: "MACH-DEEP-RADIUS",
                    severity: None,
                    what: tr!("corner.deep.what", r = f2(g.radius), depth = f1(depth)),
                    detail: place,
                    measure: Some((
                        tr!("corner.deep.measure", ratio = f1(ratio)),
                        format!("{} x", s.max_depth_ratio),
                    )),
                    extra: tr!("corner.deep.why", d = f1(2.0 * g.radius), depth = f1(depth)),
                    faces: ids,
                    at,
                },
            ));
        }
    }
    out
}
