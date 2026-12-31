//! Room for a drill in its own hole (CamCraftLabs#1617): the wall of a round hole that is smaller
//! than the smallest tool of the settings is cut by a drill that comes down the hole's axis, not by
//! the side of that tool. The drill needs its whole circle free, not only some points of it.
//! Provenance: our own geometry (the shadow of the mesh on the circle of the drill); no published rule.

use crate::brep::Brep;
use crate::cyl::{self, CylGroup};
use crate::disc::{self, P2, Solid};
use crate::geom::{Mesh, Sample, Tri, V, add, cross, dot, len, scale, sub, unit};
use crate::hole_cross::has_full_ring;
use crate::raygrid::RayGrid;
use std::collections::HashMap;

/// A direction runs along a hole when it lies within about 1 degree of the axis: the same angle at
/// which `access` takes a facet for a wall.
const ALONG: f64 = 0.9998;
/// Two lengths closer than this are equal: in mm, or as a share of a radius above 1 mm. A corner of
/// the mesh on the rim of a hole lies this near the true circle.
const SAME: f64 = 1e-3;
/// The flats of a mesh lie at most this share of the radius deep in the hole (a step of 0.3 radians
/// gives 1.1 %, tools/step-reader and machinability-web's mesh.rs); a wall whose mesh is coarser
/// than this gets no more margin.
const LEAST_FLAT: f64 = 0.97;

/// A hole and how near its axis the flats of its own wall come, in mm.
struct Hole {
    group: CylGroup,
    flat: f64,
}

/// The round holes that are smaller than the smallest tool, by the faces of their walls.
pub struct Drilled {
    holes: Vec<Hole>,
    of: HashMap<usize, usize>,
}

/// What is known already for one direction: for each hole, the level of the highest thing in the
/// way of its drill, along that direction from the middle of the hole.
pub type Seen = HashMap<usize, f64>;

impl Drilled {
    /// The holes of `brep` with a radius under `tool` (mm), also those that are open on one side
    /// over a part of their depth. `mesh` is the surface of `brep`.
    pub fn new(brep: &Brep, mesh: &Mesh, tool: f64) -> Drilled {
        let (mut holes, mut of) = (Vec::new(), HashMap::new());
        for g in cyl::groups(brep) {
            if g.radius >= tool - 1e-6 || !(g.is_hole() || has_full_ring(brep, mesh, &g)) {
                continue;
            }
            of.extend(g.faces.iter().map(|f| (*f, holes.len())));
            let flat = flat(brep, &g);
            holes.push(Hole { group: g, flat });
        }
        Drilled { holes, of }
    }

    /// Whether a drill as wide as the hole comes from `d` down to the sample `sm` of its wall:
    /// nothing above the sample reaches into the circle of the drill. None when `sm` is not on the
    /// wall of such a hole along `d`. `grid` holds `mesh` as seen along `d`, and `seen` the answers
    /// for `d` so far.
    pub fn reaches(
        &self,
        sm: &Sample,
        d: V,
        (mesh, grid): (&Mesh, &RayGrid),
        seen: &mut Seen,
    ) -> Option<bool> {
        let k = *self.of.get(&sm.face)?;
        let hole = self.holes.get(k)?;
        if dot(hole.group.axis, d).abs() < ALONG {
            return None;
        }
        let top = *seen.entry(k).or_insert_with(|| hole.top(d, mesh, grid));
        Some(top <= dot(sub(sm.p, hole.group.centre), d) + SAME)
    }
}

impl Hole {
    /// The level along `d` of the highest thing in the circle of the drill.
    fn top(&self, d: V, mesh: &Mesh, grid: &RayGrid) -> f64 {
        let g = &self.group;
        let same = SAME * g.radius.max(1.0);
        let circle = g.radius - same;
        // Two axes square to the direction.
        let across = if d[2].abs() < 0.9 {
            [0.0, 0.0, 1.0]
        } else {
            [1.0, 0.0, 0.0]
        };
        let u = unit(cross(d, across));
        let v = cross(d, u);
        let seen = |p: V| {
            let w = sub(p, g.centre);
            Solid {
                at: [dot(w, u), dot(w, v)],
                level: dot(w, d),
            }
        };
        let (own, near): (Vec<Seen3>, Vec<Seen3>) = grid
            .near(g.centre, g.radius)
            .into_iter()
            .filter_map(|i| mesh.tris.get(i))
            .map(|t| (t, [seen(t.a), seen(t.b), seen(t.c)]))
            .partition(|(t, _)| g.faces.contains(&t.face));
        // Inside the flats there is no doubt.
        let sure = near
            .iter()
            .filter_map(|(_, c)| disc::level_in(c, self.flat - same));
        let sure = sure.fold(f64::MIN, f64::max);
        // Between the flats and the true circle: only what has an outline there, for a face that
        // covers all of it is found above. No metal are the flats of a rim: they join corners on
        // the circle, or on that of the next step of the hole when it is a little wider. A cone
        // has more points along the same flats.
        let wide = g.radius * g.radius / self.flat + same;
        let on = |p: P2| (circle..=wide).contains(&p[0].hypot(p[1]));
        let deep = |a: P2, b: P2| disc::gap(a, b) >= self.flat - same;
        let flats: Vec<[P2; 2]> = own
            .iter()
            .chain(&near)
            .flat_map(|(_, c)| [(0, 1), (1, 2), (2, 0)].map(|(i, j)| [c[i].at, c[j].at]))
            .filter(|[a, b]| on(*a) && on(*b) && deep(*a, *b))
            .collect();
        let of_rim = |p: P2| on(p) || flats.iter().any(|[a, b]| disc::apart(p, *a, *b) < same);
        outlines(&near)
            .into_iter()
            .filter(|[a, b]| disc::gap(a.at, b.at) < circle)
            .filter(|[a, b]| !(deep(a.at, b.at) && of_rim(a.at) && of_rim(b.at)))
            .filter_map(|[a, b]| disc::level_on(a, b, circle))
            .fold(sure, f64::max)
    }
}

/// A triangle of the mesh and its corners as seen along the direction.
type Seen3<'a> = (&'a Tri, [Solid; 3]);

/// The edges of `near` where the shadow of the surface may end: the edge of a face, or a fold where
/// both triangles lie on one side of it.
fn outlines(near: &[Seen3]) -> Vec<[Solid; 2]> {
    let key = |p: V| p.map(f64::to_bits);
    let mut edges: HashMap<_, (Vec<f64>, [Solid; 2])> = HashMap::new();
    for (t, c) in near {
        let p = [key(t.a), key(t.b), key(t.c)];
        for i in 0..3 {
            let (j, k) = ((i + 1) % 3, (i + 2) % 3);
            // One order for the two triangles of an edge, so that the sides compare.
            let (i, j) = if p[i] <= p[j] { (i, j) } else { (j, i) };
            let side = disc::side(c[i].at, c[j].at, c[k].at);
            let edge = edges
                .entry((t.face, p[i], p[j]))
                .or_insert_with(|| (Vec::new(), [c[i], c[j]]));
            edge.0.push(side);
        }
    }
    let inner = |sides: &[f64]| matches!(sides, [a, b] if a * b < 0.0);
    let all = edges.into_values();
    all.filter(|(sides, _)| !inner(sides))
        .map(|(_, e)| e)
        .collect()
}

/// How near the axis the flats of the wall of `g` come, in mm.
fn flat(brep: &Brep, g: &CylGroup) -> f64 {
    let along = g.axis;
    let across = |v: V| {
        let w = sub(v, g.centre);
        sub(w, scale(along, dot(w, along)))
    };
    let faces = g.faces.iter().filter_map(|f| brep.faces.get(*f));
    let edges = faces.flat_map(|f| {
        let sides = f.triangles.iter().flat_map(|t| {
            let [a, b, c] = *t;
            [(a, b), (b, c), (c, a)]
        });
        sides.filter_map(|(a, b)| Some((*f.vertices.get(a)?, *f.vertices.get(b)?)))
    });
    // The two ends lie on the circle, so the middle is the nearest point.
    edges
        .map(|(a, b)| len(scale(add(across(a), across(b)), 0.5)))
        .fold(g.radius, f64::min)
        .max(LEAST_FLAT * g.radius)
}
