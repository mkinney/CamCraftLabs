//! The narrowest slot, hole or pocket of the part itself (CamCraftLabs#961), or the narrowest
//! space between two of its bodies: what the silicone must run into while it is poured round the
//! master. It stands beside the gap that the silicone fills by its own weight in its pot life,
//! as the thinnest wall stands beside the gap of what is cast.
//! Provenance: our own geometry, the mirror of the wall measure of `sample`: the ray runs outward
//! where that one runs inward. The gap that fills is `bubbles`; the factor for a round hole is
//! the ratio of the two textbook speeds of slow flow, in a round tube (Hagen-Poiseuille,
//! g rho d2 / 32 mu) and between two plates (g rho w2 / 12 mu).

use crate::catalog::tr;
use crate::hit::face_list;
use crate::sample::{WALL_OPPOSITE, dist, samples, spacing_for};
use crate::silicone_check::Facts;
use crate::silicone_liquid::size;
use machinability::brep::Brep;
use machinability::geom::{Mesh, V, add, cross, dot, scale};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

/// Rays that lie within this many spacings of one another are one place (our own cut).
const NEAR: f64 = 1.5;
/// A place needs this many rays that meet a face which looks back (our own cut): one ray alone
/// can be a flaw of the mesh.
const LEAST: usize = 3;
/// The most faces that a line names.
const MOST_FACES: usize = 6;
/// The ray starts this far off the surface, mm.
const OFF_MM: f64 = 1e-3;
/// Vertices nearer than this are one, mm, for telling the shells of the mesh apart.
const WELD_MM: f64 = 1e-6;
/// A round hole fills like a gap between plates that is this much narrower: sqrt(32 / 12).
const TUBE: f64 = 1.632_993_161_855_452;

/// The narrowest space of the part.
#[derive(Debug, Clone, Serialize)]
pub struct NarrowGap {
    /// The width of the space, mm: the median of the rays of its place.
    pub mm: f64,
    /// The faces on both sides of it.
    pub faces: Vec<usize>,
    pub at: V,
    /// True when the space is a round hole: most of its rays start on the inside of a cylinder.
    pub round: bool,
}

/// One ray that meets a face which looks back: its length, where it starts, and the two faces.
struct Ray {
    mm: f64,
    p: V,
    face: usize,
    met: usize,
}

/// The faces of each closed void of the part: a shell of the mesh whose normals point into it, so
/// that its volume comes out below zero. No silicone gets into such a void.
fn void_faces(mesh: &Mesh) -> BTreeSet<usize> {
    let key = |p: V| p.map(|x| (x / WELD_MM).round() as i64);
    // Faces that share a vertex are of one shell: each face points at the first face of its shell.
    let mut at: BTreeMap<[i64; 3], usize> = BTreeMap::new();
    let mut shell: BTreeMap<usize, usize> = BTreeMap::new();
    fn root(shell: &BTreeMap<usize, usize>, mut f: usize) -> usize {
        while let Some(&up) = shell.get(&f).filter(|up| **up != f) {
            f = up;
        }
        f
    }
    for t in &mesh.tris {
        shell.entry(t.face).or_insert(t.face);
        for p in [t.a, t.b, t.c] {
            let other = *at.entry(key(p)).or_insert(t.face);
            let (a, b) = (root(&shell, t.face), root(&shell, other));
            shell.insert(a.max(b), a.min(b));
        }
    }
    let mut six: BTreeMap<usize, f64> = BTreeMap::new();
    for t in &mesh.tris {
        *six.entry(root(&shell, t.face)).or_default() += dot(t.a, cross(t.b, t.c));
    }
    let faces = shell.keys().copied();
    faces
        .filter(|f| six.get(&root(&shell, *f)).is_some_and(|v| *v < 0.0))
        .collect()
}

/// The outward rays of the samples that meet a face which looks back at them. A ray out of a
/// closed void is left out, and with `board_up` one that stands over the board too: its middle
/// sees the board straight below, so it can lie in the space that the board closes.
fn rays(mesh: &Mesh, spacing: f64, board_up: Option<V>) -> Vec<Ray> {
    let voids = void_faces(mesh);
    let mut out = Vec::new();
    for sm in samples(mesh, spacing) {
        if voids.contains(&sm.face) {
            continue;
        }
        let from = add(sm.p, scale(sm.n, OFF_MM));
        let Some((t, k)) = mesh.hit(from, sm.n) else {
            continue;
        };
        let Some(tri) = mesh.tris.get(k) else {
            continue;
        };
        if dot(sm.n, tri.n) > WALL_OPPOSITE {
            continue;
        }
        let mm = t + OFF_MM;
        let middle = add(sm.p, scale(sm.n, mm / 2.0));
        if board_up.is_some_and(|up| mesh.hit(middle, scale(up, -1.0)).is_none()) {
            continue;
        }
        out.push(Ray {
            mm,
            p: sm.p,
            face: sm.face,
            met: tri.face,
        });
    }
    out
}

/// The narrowest space of the part: of every place with at least [`LEAST`] rays near one another,
/// the one whose median ray is the shortest. `board_up` is the way up of the silicone pour when the
/// board closes a space under the master: what stands over the board is then left out. None for a
/// part whose faces look at no other face, such as a block or a ball.
pub fn narrowest_gap(brep: &Brep, spacing: f64, board_up: Option<V>) -> Option<NarrowGap> {
    let mesh = Mesh::from_brep(brep);
    if mesh.tris.is_empty() || !(spacing.is_finite() && spacing > 0.0) {
        return None;
    }
    let s = spacing_for(&mesh, spacing);
    let rays = rays(&mesh, s, board_up);
    let near = NEAR * s;
    let cell = |p: V| p.map(|x| (x / near).floor() as i64);
    let mut grid: BTreeMap<[i64; 3], Vec<usize>> = BTreeMap::new();
    for (i, r) in rays.iter().enumerate() {
        grid.entry(cell(r.p)).or_default().push(i);
    }
    let place = |r: &Ray| {
        let c = cell(r.p);
        let mut all: Vec<usize> = Vec::new();
        for dx in -1..=1 {
            for dy in -1..=1 {
                for dz in -1..=1 {
                    let list = grid.get(&[c[0] + dx, c[1] + dy, c[2] + dz]);
                    let close = |i: &&usize| rays.get(**i).is_some_and(|o| dist(o.p, r.p) <= near);
                    all.extend(list.into_iter().flatten().filter(close));
                }
            }
        }
        all
    };
    let median = |place: &[usize]| {
        let mut mm: Vec<f64> = place
            .iter()
            .filter_map(|i| Some(rays.get(*i)?.mm))
            .collect();
        mm.sort_by(f64::total_cmp);
        mm.get(mm.len() / 2).copied()
    };
    let places = rays.iter().map(|r| (r, place(r)));
    let (centre, place, mm) = places
        .filter(|(_, place)| place.len() >= LEAST)
        .filter_map(|(r, place)| {
            let mm = median(&place)?;
            Some((r, place, mm))
        })
        .min_by(|a, b| a.2.total_cmp(&b.2))?;
    let sides = || place.iter().filter_map(|i| rays.get(*i));
    let faces: BTreeSet<usize> = sides().flat_map(|r| [r.face, r.met]).collect();
    // A round hole: most rays of the place start on the inside of a cylinder.
    let bore = |id: usize| {
        let face = brep.faces.iter().find(|f| f.id == id);
        face.is_some_and(|f| f.kind == "cylinder" && f.concave == Some(true))
    };
    let round = 2 * sides().filter(|r| bore(r.face)).count() > place.len();
    Some(NarrowGap {
        mm,
        faces: faces.into_iter().take(MOST_FACES).collect(),
        at: centre.p,
        round,
    })
}

/// The narrowest space for the silicone pour `pour`: when the board closes a space under the
/// master, what stands over the board is left out.
pub fn of_pour(brep: &Brep, spacing: f64, pour: &crate::air::Pour) -> Option<NarrowGap> {
    narrowest_gap(brep, spacing, (pour.board_cm3 > 0.0).then_some(pour.up))
}

/// The sentence of the narrowest space beside the gap that the silicone fills by its own weight
/// in its pot life, under the layer over the part when that is known. A round hole must be
/// [`TUBE`] times as wide as a gap between plates.
fn gap_line(gap: &NarrowGap, facts: &Facts) -> String {
    let (mm, faces) = (size(gap.mm), face_list(&gap.faces));
    let free = facts.silicone.estimate.as_ref().map(|e| e.gap_mm);
    let shape = if gap.round { TUBE } else { 1.0 };
    match facts.silicone.gap_under_mm.or(free).map(|w| w * shape) {
        Some(fills) if gap.mm < fills => tr!(
            "silicone.check.gap.narrow",
            gap = mm,
            faces = faces,
            fills = size(fills)
        ),
        Some(fills) => tr!(
            "silicone.check.gap.wide",
            gap = mm,
            faces = faces,
            fills = size(fills)
        ),
        None => tr!("silicone.check.gap", gap = mm, faces = faces),
    }
}

/// The lines of the two narrow places: the thinnest wall, for what is cast, and the narrowest
/// space of the part, for the silicone.
pub fn lines(facts: &Facts) -> Vec<String> {
    let wall = facts.thin_wall.as_ref();
    let wall = wall.map(|w| crate::silicone_extra::wall_line(w, facts.cast.as_ref()));
    let gap = facts.narrow_gap.as_ref().map(|g| gap_line(g, facts));
    wall.into_iter().chain(gap).collect()
}
