//! Where a hole of the Make it page starts and ends (CamCraftLabs#1295): the depth of a drill counts
//! to the end of this hole, and not to the bottom of the part. A hole through one wall ends there,
//! with the far wall behind it; two blind holes on one line are two holes with metal between them.
//! Provenance: our own geometry on the hole groups and rays through the triangles.

use crate::brep::{Brep, Face};
use crate::cyl::CylGroup;
use crate::geom::{Mesh, Tri, V, add, dot, len, scale, sub, unit};
use crate::holes;
use crate::sizes::square_to;

/// The point of a common drill (118 degrees) is this share of its size long: 0.5 / tan(59 degrees).
pub const POINT: f64 = 0.3;
/// The tip of a drill goes this much farther than its point needs, mm. Our own choice.
pub const PAST: f64 = 1.0;
/// The rays round the axis run at this share of the radius, clear of the flat sides of the mesh.
const RIM: f64 = 0.9;
const RIM_RAYS: usize = 8;
/// Distances within this (mm) count as the same.
const TOL: f64 = 0.01;
/// To see if a floor closes the hole, the rays start this far above its end at most, mm.
const ABOVE: f64 = 1.0;

/// The hole that the tool meets first along its line.
pub struct Reach {
    /// Its walls.
    pub faces: Vec<usize>,
    /// Its walls from the first to the last point, mm.
    pub long: f64,
    /// Where its walls start and end along the tool, as levels (a larger one is higher).
    pub from: f64,
    pub to: f64,
    /// Its far end is open.
    pub through: bool,
    /// The free way behind an open end, mm; none when nothing of the part is behind it.
    pub room: Option<f64>,
}

impl Reach {
    /// The point of a drill of `d` mm gets out of the hole and touches nothing behind it.
    pub fn has_room(&self, d: f64) -> bool {
        let need = POINT * d + 2.0 * PAST;
        !self.through || self.room.is_none_or(|r| r >= need)
    }
}

/// The hole of the group `g` as the tool along `d` (from the part to the tool) meets it; none when
/// something stands in it. `stepped`: a counterbore is over it, so its near end is open.
pub fn reach(brep: &Brep, mesh: &Mesh, g: &CylGroup, d: V, stepped: bool) -> Option<Reach> {
    let (from, all) = span(brep, &g.faces, d)?;
    let floor = nearest(mesh, g, d, from).map_or(f64::MIN, |t| from - t);
    let mut own = g.clone();
    let mut to = all;
    if floor > all + TOL {
        // A floor on the way: what is under it is another hole, for the tool from the other side.
        let above = |f: &usize| span(brep, &[*f], d).is_some_and(|(top, _)| top > floor + TOL);
        own.faces.retain(above);
        to = span(brep, &own.faces, d)?.1;
        if floor > to + TOL {
            return None;
        }
        own.depth = from - to;
        let middle = (from + to) / 2.0 - dot(g.centre, d);
        own.centre = add(g.centre, scale(d, middle));
    }
    // A file can leave out the edge at the end of the hole (CamCraftLabs#1350). When nothing of the
    // part is under it, out to its wall, no floor and no step closes it.
    let above = to + ((from - to) / 2.0).min(ABOVE);
    let open = || nearest(mesh, g, d, above).is_none() && clear(mesh, &own, d, above);
    let edges = holes::is_through(brep, &own) || stepped && ends(brep, &own).is_empty();
    let through = edges || open();
    let room = nearest(mesh, g, d, to).filter(|_| through);
    Some(Reach {
        faces: own.faces,
        long: from - to,
        from,
        to,
        through,
        room,
    })
}

/// The highest and the lowest point of `faces` along `d`.
fn span(brep: &Brep, faces: &[usize], d: V) -> Option<(f64, f64)> {
    let points = faces.iter().filter_map(|f| brep.faces.get(*f));
    let levels = points.flat_map(|f| &f.vertices).map(|v| dot(*v, d));
    let (hi, lo) = levels.fold((f64::MIN, f64::MAX), |(a, b), x| (a.max(x), b.min(x)));
    (hi > lo).then_some((hi, lo))
}

/// How far the part is away under the level `from` in the hole, on its axis and round it.
fn nearest(mesh: &Mesh, g: &CylGroup, d: V, from: f64) -> Option<f64> {
    let d = unit(d);
    let (u, v) = square_to(d);
    let middle = add(g.centre, scale(d, from - dot(g.centre, d)));
    let rim = (0..RIM_RAYS).map(|k| {
        let a = std::f64::consts::TAU * k as f64 / RIM_RAYS as f64;
        let r = RIM * g.radius;
        add(middle, add(scale(u, r * a.cos()), scale(v, r * a.sin())))
    });
    let hits = std::iter::once(middle).chain(rim);
    let hits = hits.filter_map(|o| mesh.hit(o, scale(d, -1.0)));
    hits.map(|(t, _)| t).reduce(f64::min)
}

/// No triangle under the level `top` reaches in past the wall of the hole `g`. The rays of
/// [`nearest`] fall through a hole that is only a little narrower than this one; its rim does not
/// get past this. A mesh vertex on a chord of the wall counts as in the way: the stricter reading.
fn clear(mesh: &Mesh, g: &CylGroup, d: V, top: f64) -> bool {
    let d = unit(d);
    let flat = |p: V| {
        let q = sub(p, g.centre);
        sub(q, scale(d, dot(q, d)))
    };
    let on = |p: V| (len(flat(p)) - g.radius).abs() < TOL;
    let sides = |t: &Tri| [(t.a, t.b), (t.b, t.c), (t.c, t.a)];
    // The wall of the mesh has flat sides, which come nearer to the axis than its corners.
    let wall = mesh.tris.iter().filter(|t| g.faces.contains(&t.face));
    let wall = wall.flat_map(sides).filter(|(a, b)| on(*a) && on(*b));
    let wall = wall.map(|(a, b)| off(flat(a), flat(b)));
    let near = wall.fold(g.radius, f64::min) - TOL;
    !mesh.tris.iter().flat_map(sides).any(|(a, b)| {
        let (low, high) = if dot(a, d) <= dot(b, d) {
            (a, b)
        } else {
            (b, a)
        };
        let (from, to) = (dot(low, d), dot(high, d));
        if from >= top {
            return false;
        }
        if len(flat(low)) < g.radius - TOL {
            return true;
        }
        if on(low) && on(high) {
            return false;
        }
        // Only the piece of the side that is under the level.
        let share = if to > top {
            (top - from) / (to - from)
        } else {
            1.0
        };
        let end = add(low, scale(sub(high, low), share));
        off(flat(low), flat(end)) < near
    })
}

/// How near the line from `a` to `b` comes to the origin.
fn off(a: V, b: V) -> f64 {
    let along = sub(b, a);
    let whole = dot(along, along);
    let share = if whole < 1e-18 {
        0.0
    } else {
        (-dot(a, along) / whole).clamp(0.0, 1.0)
    };
    len(add(a, scale(along, share)))
}

/// The floor and the drill point of a hole: the faces that touch its wall and reach no farther out.
pub fn ends(brep: &Brep, g: &CylGroup) -> Vec<usize> {
    let touch = brep.edges.iter().map(|e| &e.faces);
    let touch = touch.filter(|e| e.iter().any(|f| g.faces.contains(f)));
    let inside = |f: &&Face| {
        f.vertices.iter().all(|v| {
            let q = sub(*v, g.centre);
            len(sub(q, scale(g.axis, dot(q, g.axis)))) < g.radius + 0.01
        })
    };
    let faces = touch.flatten().filter_map(|f| brep.faces.get(*f));
    faces
        .filter(|f| !g.faces.contains(&f.id))
        .filter(inside)
        .map(|f| f.id)
        .collect()
}
