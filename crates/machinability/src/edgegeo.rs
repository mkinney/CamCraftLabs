//! The geometry of outside edge rounds and chamfers (CamCraftLabs#291): convex round faces
//! (cylinder, torus, sphere) with their radius, and chamfer faces (narrow tilted planes between
//! two convex edges, and cones) with their size; and the ball-end passes over a convex arc.
//! Provenance: our own geometry on the B-rep faces and their mesh. The cusp between two ball
//! passes on a convex arc is the law of cosines; on a flat floor (an infinite radius) it is the
//! formula `scallop-ball-flat` of data/formulas/formulas.jsonl, which a test checks.

use crate::brep::{Brep, Edge, Face, edge_dir};
use crate::cone_parts;
use crate::cones::{self, Holes, InHole};
use crate::corners::is_concave;
use crate::geom::{V, add, cross, dot, len, scale, sub, unit};
use std::collections::HashMap;

/// A round face (convex across the edge it rounds) covers less than this angle; a boss or a
/// shaft goes round (2 pi).
const MAX_ROUND_ANGLE: f64 = 3.0;
/// The angle across a torus or sphere round, whose angle the mesh does not give: a square edge.
const ASSUMED_ANGLE: f64 = std::f64::consts::FRAC_PI_2;
/// A sphere face is a corner round when its area is at most this times pi r^2: a quarter of the
/// sphere, twice the eighth at a square corner (our own screen).
const MAX_CORNER_SPHERE: f64 = 1.0;
/// A chamfer is at most this share of its length wide, so a bevel or a ramp is not one.
const MAX_CHAMFER_SHARE: f64 = 0.25;
/// Widest chamfer a stock chamfer tool cuts in one pass: the largest tool of the sources
/// (1/2 in, Little Machine Shop catalog 33 p. 20) in mm.
pub const MAX_CHAMFER_WIDTH: f64 = 12.7;

/// A convex round face.
#[derive(Debug, Clone)]
pub struct Round {
    pub face: usize,
    pub radius: f64,
    /// The radius is the surface's own, as the file has it; else estimated from the mesh.
    pub exact: bool,
    /// Angle across the round, in radians.
    pub angle: f64,
    /// Length along the edge, in mm.
    pub length: f64,
    /// A cylinder's axis.
    pub axis: Option<V>,
}

/// The convex round faces of a part.
pub fn rounds(brep: &Brep) -> Vec<Round> {
    let mut out = Vec::new();
    for f in &brep.faces {
        match f.kind.as_str() {
            "cylinder" => {
                let (Some(a), Some(r), Some(false)) = (f.axis, f.radius, f.concave) else {
                    continue;
                };
                let a = unit(a);
                let length = brep.extent(f, a);
                if length < 1e-6 || r <= 0.0 {
                    continue;
                }
                let angle = f.area / (r * length);
                if angle < MAX_ROUND_ANGLE {
                    out.push(Round {
                        face: f.id,
                        radius: r,
                        exact: true,
                        angle,
                        length,
                        axis: Some(a),
                    });
                }
            }
            "torus" => {
                let (r, exact) = radius(brep, f);
                if let Some(r) = r.filter(|r| *r > 0.0) {
                    out.push(Round {
                        face: f.id,
                        radius: r,
                        exact,
                        angle: ASSUMED_ANGLE,
                        length: f.area / (r * ASSUMED_ANGLE),
                        axis: None,
                    });
                }
            }
            "sphere" => {
                // A sphere round is the corner where rounded edges meet (an eighth of a sphere at
                // a square corner): no length of its own. A larger piece of a sphere (a dome, a
                // ball end) is not an edge round.
                let (r, exact) = radius(brep, f);
                if let Some(r) = r.filter(|r| *r > 0.0)
                    && f.area <= MAX_CORNER_SPHERE * std::f64::consts::PI * r * r
                {
                    out.push(Round {
                        face: f.id,
                        radius: r,
                        exact,
                        angle: ASSUMED_ANGLE,
                        length: 0.0,
                        axis: None,
                    });
                }
            }
            _ => {}
        }
    }
    out
}

/// The radius of a torus or sphere face, below 0 for an inside round, and whether it is that of the
/// file (CamCraftLabs#1638) or only [`mesh_radius`].
pub fn radius(brep: &Brep, f: &Face) -> (Option<f64>, bool) {
    match crate::exact_round::radius(brep, f) {
        Some(r) => (Some(r), true),
        None => (mesh_radius(f), false),
    }
}

/// The smallest radius of curvature of a face, from its mesh: positive when the face is convex
/// there (its outward normals spread apart), negative when concave. Each mesh edge between two
/// inner vertices gives the curvature along it, (n_i - n_j) . (p_i - p_j) / |p_i - p_j|^2 with
/// the vertex normals; the largest (the 90th per cent of their sizes, against noise) is the
/// curvature across a round. None when the face has too few inner vertices.
pub fn mesh_radius(f: &Face) -> Option<f64> {
    let nv = f.vertices.len();
    let mut normals = vec![[0.0; 3]; nv];
    let mut uses: HashMap<(usize, usize), usize> = HashMap::new();
    for t in &f.triangles {
        let (Some(a), Some(b), Some(c)) = (
            f.vertices.get(t[0]),
            f.vertices.get(t[1]),
            f.vertices.get(t[2]),
        ) else {
            continue;
        };
        let n = cross(sub(*b, *a), sub(*c, *a));
        for k in 0..3 {
            normals[t[k]] = add(normals[t[k]], n);
            let (i, j) = (t[k], t[(k + 1) % 3]);
            *uses.entry((i.min(j), i.max(j))).or_insert(0) += 1;
        }
    }
    let mut boundary = vec![false; nv];
    for (&(i, j), &n) in &uses {
        if n == 1 {
            boundary[i] = true;
            boundary[j] = true;
        }
    }
    let k: Vec<f64> = uses
        .keys()
        .filter(|(i, j)| !boundary[*i] && !boundary[*j])
        .filter_map(|&(i, j)| {
            let dp = sub(f.vertices[i], f.vertices[j]);
            let dn = sub(unit(normals[i]), unit(normals[j]));
            let d2 = dot(dp, dp);
            (d2 > 1e-12).then(|| dot(dn, dp) / d2)
        })
        .filter(|x| x.is_finite())
        .collect();
    curvature(k).map(|c| 1.0 / c)
}

/// The curvature across a round from the curvatures along its mesh edges: the size is the 90th
/// per cent of their sizes; the sign is that of most of the edges at least half that size, so
/// one edge of the other sign (a saddle, a badly shaped triangle) does not turn it.
fn curvature(mut k: Vec<f64>) -> Option<f64> {
    if k.len() < 3 {
        return None;
    }
    k.sort_by(|a, b| a.abs().total_cmp(&b.abs()));
    let at = ((k.len() - 1) as f64 * 0.9).round() as usize;
    let size = k[at.min(k.len() - 1)].abs();
    if size <= 1e-9 {
        return None;
    }
    let big: Vec<f64> = k.into_iter().filter(|x| x.abs() >= 0.5 * size).collect();
    let convex = big.iter().filter(|x| **x > 0.0).count();
    Some(if 2 * convex >= big.len() { size } else { -size })
}

/// A chamfer face: its tilt is judged against a tool direction by the caller.
#[derive(Debug, Clone)]
pub struct Chamfer {
    pub face: usize,
    /// Width across the edge (plane) or slant width (cone), in mm.
    pub width: f64,
    /// Length along the edge, in mm.
    pub length: f64,
    /// A cone's own axis (a chamfer tool cuts it only along that one).
    pub axis: Option<V>,
}

/// The chamfer faces of a part: a narrow plane between two convex edges along it, or a cone
/// whose slant is at most the widest chamfer tool. `dirs` are the tool directions (a cone counts
/// only around one of them). The point that a drill leaves at the end of a hole is not one. A cone in
/// several faces is judged as a whole: each of its faces is one, or none is (CamCraftLabs#1651).
pub fn chamfers(brep: &Brep, dirs: &[V]) -> Vec<Chamfer> {
    let mut out = Vec::new();
    let holes = Holes::new(brep);
    let point = |f: &Face, a: V| cones::in_hole(brep, &holes, f.id, a) == Some(InHole::Point);
    for f in brep.faces.iter().filter(|f| f.kind == "plane") {
        out.extend(plane_chamfer(brep, f));
    }
    for group in cone_parts::groups(brep) {
        let faces: Vec<&Face> = group.iter().filter_map(|&f| brep.faces.get(f)).collect();
        // The whole cone about its one axis; a single face, or faces that are not surely one cone,
        // each for itself.
        let whole = cone_axis(brep, &holes, &faces, dirs)
            .filter(|_| group.len() > 1)
            .and_then(|a| Some((a, cone_parts::size(brep, &group, a)?.0)));
        if let Some((axis, width)) = whole {
            if width <= MAX_CHAMFER_WIDTH && !faces.iter().any(|f| point(f, axis)) {
                out.extend(faces.iter().filter_map(|f| cone_chamfer(brep, f, axis)));
            }
            continue;
        }
        for f in faces {
            let Some(axis) = cone_axis(brep, &holes, &[f], dirs) else {
                continue;
            };
            out.extend(cone_chamfer(brep, f, axis).filter(|_| !point(f, axis)));
        }
    }
    out.sort_by_key(|c| c.face);
    out
}

fn plane_chamfer(brep: &Brep, f: &Face) -> Option<Chamfer> {
    let mine: Vec<_> = brep
        .edges
        .iter()
        .filter(|e| e.line && e.faces.contains(&f.id))
        .collect();
    let longest = mine
        .iter()
        .max_by(|a, b| len(sub(a.b, a.a)).total_cmp(&len(sub(b.b, b.a))))?;
    let along = edge_dir(longest);
    let length = brep.extent(f, along);
    let width = brep.extent(f, unit(cross(f.normal, along)));
    if width <= 1e-6 || width > MAX_CHAMFER_SHARE * length || width > MAX_CHAMFER_WIDTH {
        return None;
    }
    // Both long sides are convex edges to plane faces at another angle, and the face leans
    // between the two (a strip beside a round, or a wall between a floor and a top, is not).
    let sides: Vec<V> = mine
        .iter()
        .filter(|e| dot(edge_dir(e), along).abs() > 0.999)
        .filter_map(|e| {
            let g = brep.faces.get(*e.faces.iter().find(|&&g| g != f.id)?)?;
            (g.kind == "plane" && len(cross(f.normal, g.normal)) > 0.02 && !is_concave(f, g, e.mid))
                .then_some(g.normal)
        })
        .collect();
    let between = sides.iter().enumerate().any(|(i, a)| {
        sides.iter().skip(i + 1).any(|b| {
            let (na, nb) = (dot(f.normal, *a), dot(f.normal, *b));
            na > 0.0 && nb > 0.0 && dot(*a, *b) < na.min(nb)
        })
    });
    between.then_some(Chamfer {
        face: f.id,
        width,
        length,
        axis: None,
    })
}

/// The axis of the cone that `faces` are, along one of `dirs`. The tool direction can be a little off
/// the axis of the cone, which is the one that counts.
fn cone_axis(brep: &Brep, holes: &Holes, faces: &[&Face], dirs: &[V]) -> Option<V> {
    let own = faces.iter().find_map(|f| holes.axis(brep, f));
    let along = |d: &V| match own {
        Some(a) => (dot(a, *d).abs() >= 0.9999).then(|| scale(a, dot(a, *d).signum())),
        None => Some(*d),
    };
    dirs.iter().filter_map(along).find(|a| {
        let all: Option<Vec<[f64; 2]>> = faces.iter().map(|f| cones::leans(f, *a)).collect();
        let Some(all) = all else {
            return false;
        };
        let lo = all.iter().map(|l| l[0]).fold(f64::MAX, f64::min);
        let hi = all.iter().map(|l| l[1]).fold(f64::MIN, f64::max);
        // All faces lean the same, as the facets of one do.
        hi - lo < 0.04 && lo.abs() < 0.996 && lo.abs() > 0.087
    })
}

fn cone_chamfer(brep: &Brep, f: &Face, axis: V) -> Option<Chamfer> {
    let cos = cones::tilt_cos(brep, f.id, axis)?;
    let sin = (1.0 - cos * cos).max(0.0).sqrt();
    let width = brep.extent(f, axis) / sin.max(1e-9);
    if width > MAX_CHAMFER_WIDTH || width <= 1e-6 {
        return None;
    }
    Some(Chamfer {
        face: f.id,
        width,
        length: f.area / width,
        axis: Some(axis),
    })
}

/// True when `a` and `b` are two faces of one cone, split along a seam: the surface runs smooth
/// over the edge between them, so that edge is a seam of the cone and not a step between two
/// cones (CamCraftLabs#1637, and the two halves of one chamfer cone are one chamfer,
/// CamCraftLabs#1651). The reader's exact normals of the two faces agree along a seam; a file
/// that gives none: the seam of a cone is its generatrix, a straight line.
pub fn same_cone(brep: &Brep, a: usize, b: usize) -> bool {
    if a == b {
        return false;
    }
    let cone = |id: usize| brep.faces.get(id).is_some_and(|f| f.kind == "cone");
    if !(cone(a) && cone(b)) {
        return false;
    }
    brep.edges
        .iter()
        .any(|e| e.faces.len() == 2 && e.faces.contains(&a) && e.faces.contains(&b) && smooth(e))
}

/// True when the edge `e` between two cone faces can be a seam of one cone ([`same_cone`]).
pub(crate) fn smooth(e: &Edge) -> bool {
    match &e.normals {
        Some([x, y]) => dot(unit(*x), unit(*y)) > 1.0 - 1e-6,
        None => e.line,
    }
}

/// Ball-end passes over a convex arc of radius `r` and angle `angle` (radians) with a ball of
/// radius `ball`, for a scallop (cusp) of height `h`: the angle step between passes, and the
/// passes, `ceil(angle / step) + 1` (a pass on each end). The cusp between two passes lies
/// `r + h` from the arc's centre and `ball` from both ball centres, which lie `r + ball` from it,
/// so `cos(step / 2) = ((r + ball)^2 + (r + h)^2 - ball^2) / (2 (r + ball) (r + h))`.
pub fn passes(r: f64, angle: f64, ball: f64, h: f64) -> Option<(f64, u64)> {
    if r <= 0.0 || ball <= 0.0 || h <= 0.0 || h >= ball || angle <= 0.0 {
        return None;
    }
    let (c, d) = (r + ball, r + h);
    let cos_half = (c * c + d * d - ball * ball) / (2.0 * c * d);
    let step = 2.0 * cos_half.clamp(-1.0, 1.0).acos();
    if step <= 1e-12 {
        return None;
    }
    Some((step, (angle / step).ceil() as u64 + 1))
}

/// The middle of a set of faces' mesh points, for the place of a finding.
pub fn middle(brep: &Brep, faces: &[usize]) -> V {
    let pts: Vec<V> = faces
        .iter()
        .filter_map(|&i| brep.faces.get(i))
        .map(|f| brep.centre(f))
        .collect();
    if pts.is_empty() {
        return [0.0; 3];
    }
    scale(
        pts.iter().fold([0.0; 3], |s, p| add(s, *p)),
        1.0 / pts.len() as f64,
    )
}

#[cfg(test)]
#[path = "edgegeo_tests.rs"]
mod tests;
