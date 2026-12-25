//! A part that also fits in the wrong way round (CamCraftLabs#1294): turned half round about the tool
//! its outline is the same and most of what is cut already looks the same, but not all of it. A mark
//! on the zero corner, made before the part comes out, tells the two ways apart.
//! Provenance: our own geometry (points of the mesh, turned half round, against the mesh); the mark is
//! general shop practice.

use crate::brep::{Brep, Face};
use crate::geom::{Mesh, V, add, cross, dot, scale, sub, unit};
use crate::plan::{Setup, all_vertices};
use crate::settings::Settings;
use crate::sizes::{hull, square_to};
use crate::small_setup::turned;
use crate::text::tr;

/// The part looks almost the same when this share of the area that is cut already does. Our own
/// number.
const ALIKE: f64 = 0.75;
/// A point of the turned part lies on the part within this (mm): a little more than the mesh of a
/// round face is off.
const NEAR: f64 = 0.15;
/// Its face looks the same way within about 25 degrees (the cosine).
const SAME: f64 = 0.9;
/// The points that are looked at on one face, at most.
const POINTS: usize = 12;

/// The hint for the first setup of the plan `rest`, which nothing comes before: the mark is made
/// there.
pub(crate) fn text(
    brep: &Brep,
    mesh: &Mesh,
    (before, rest): (&[Setup], &[Setup]),
    s: &Settings,
) -> Option<String> {
    if !before.is_empty() || !turned(s) {
        return None;
    }
    let wrong = |i: &usize| {
        let (made, p) = (&rest[..*i], &rest[*i]);
        let mut cut: Vec<usize> = made.iter().flat_map(|p| p.faces.clone()).collect();
        cut.sort_unstable();
        cut.dedup();
        !p.faces.is_empty() && both_ways(brep, mesh, p.direction, &cut)
    };
    let i = (1..rest.len()).find(wrong)?;
    Some(tr!("again.mark_corner", side = rest[i].side))
}

/// Turned half round about `d` the outline is the same, and the faces `cut` are almost the same.
fn both_ways(brep: &Brep, mesh: &Mesh, d: V, cut: &[usize]) -> bool {
    let Some(middle) = middle(brep, d) else {
        return false;
    };
    // What lies along `d` stays, and the rest turns to the other side of the middle.
    let turn = |v: V| add(scale(d, 2.0 * dot(v, d)), scale(v, -1.0));
    let same = |(p, n): (V, V)| {
        let (p, n) = (add(turn(p), scale(middle, 2.0)), turn(n));
        let back = scale(n, -1.0);
        let hit = mesh.hit(add(p, scale(n, NEAR)), back);
        hit.is_some_and(|(t, tri)| {
            let own = mesh.tris.get(tri).map(|t| dot(t.n, n));
            t <= 2.0 * NEAR && own.is_some_and(|c| c > SAME)
        })
    };
    let (mut all, mut alike) = (0.0, 0.0);
    for f in cut.iter().filter_map(|f| brep.faces.get(*f)) {
        all += f.area;
        // The mesh of a small blend is coarse, so a point of it may miss; a face that lies somewhere
        // else misses with most of them.
        let (hit, miss): (Vec<bool>, Vec<bool>) = points(f).map(same).partition(|same| *same);
        if hit.len() >= miss.len() {
            alike += f.area;
        }
    }
    alike < all - 1e-6 && alike >= ALIKE * all
}

/// The middle of the outline seen along `d`, when the outline is the same turned half round.
fn middle(brep: &Brep, d: V) -> Option<V> {
    let (u, v) = square_to(d);
    let hull = hull(all_vertices(brep), u, v);
    let ends = |k: usize| {
        let on = hull.iter().map(|p| p[k]);
        on.fold((f64::MAX, f64::MIN), |(a, b), t| (a.min(t), b.max(t)))
    };
    let ((x0, x1), (y0, y1)) = (ends(0), ends(1));
    let c = [(x0 + x1) / 2.0, (y0 + y1) / 2.0];
    let has = |p: &[f64; 2]| {
        let to = [2.0 * c[0] - p[0], 2.0 * c[1] - p[1]];
        let gap = |q: &[f64; 2]| (q[0] - to[0]).hypot(q[1] - to[1]);
        hull.iter().any(|q| gap(q) < NEAR)
    };
    let good = !hull.is_empty() && hull.iter().all(has);
    good.then(|| add(scale(u, c[0]), scale(v, c[1])))
}

/// Points on a face, spread over its triangles, each with the direction that it looks in.
fn points(f: &Face) -> impl Iterator<Item = (V, V)> + '_ {
    let step = f.triangles.len().div_ceil(POINTS).max(1);
    f.triangles.iter().step_by(step).filter_map(|t| {
        let at = |k: usize| f.vertices.get(t[k]).copied();
        let (a, b, c) = (at(0)?, at(1)?, at(2)?);
        let n = unit(cross(sub(b, a), sub(c, a)));
        Some((scale(add(a, add(b, c)), 1.0 / 3.0), n))
    })
}
