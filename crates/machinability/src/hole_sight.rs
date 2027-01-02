//! Is there only material between a place on the wall of a hole and a place on a face
//! (MACH-HOLE-EDGE, CamCraftLabs#1618).
//! Provenance: our own geometry (rays through the mesh).

use crate::brep::Face;
use crate::geom::{V, add, dot, len, scale, sub, unit};
use crate::hole_stack::{Section, Stack};
use crate::hole_wall::{MEET, MESH, OPENS, Part};
use crate::hole_wall_cell::{Cell, Look};
use crate::sizes::square_to;

/// The flat triangles of a round end lie this share of its radius inside it (steps of 17 degrees along
/// it and round it: 2 (1 - cos 8.5), and some more).
const SAG: f64 = 0.03;

/// A way that lies in a surface is moved by this into the material (mm): a round wall is flat
/// triangles in the mesh, and nearer to it they can be in the way.
const ASIDE: f64 = 0.05;
/// Past its end a way is in the hole within these (mm).
const PAST: [f64; 2] = [0.01, 0.1];
/// How deep under the surface that is asked (mm). A mouth with a round or a blunt cone goes down
/// slowly from its rim: `ASIDE` under the surface the hole starts far past the end of the way, just
/// under it the hole is there. Past the wall that stands on a floor it is there at none of them. The
/// sections of the hole are exact, so this needs no distance from the triangles of the mesh.
const UNDER: [f64; 4] = [1e-4, 1e-3, 1e-2, ASIDE];

/// A way that runs just along the wall of a hole is in it (mm).
const ALONG: f64 = 1e-4;

impl Part<'_> {
    /// The way between two holes is a wall: it comes out of the one, has material all round it, and
    /// goes on into the other. A way that lies in a surface, with the open on one side of it, is one
    /// only when such a way is still there beside it, in the material. The land between two
    /// countersinks is one. The floor of a hole, from a small hole in it to the wall that stands on
    /// it, is none: under the floor no way comes to the wide hole.
    pub(crate) fn is_within(&self, hole: &Stack, other: &Stack, look: &Look, c: &Cell) -> bool {
        let [from, to] = look.line(c, 0.0);
        let wall = other.walls.iter().position(|w| w.contains(&c.face));
        if hole.is_flat_nearer(Some(c.wall()), from, to) || other.is_flat_nearer(wall, to, from) {
            return false;
        }
        let d = unit(sub(to, from));
        let (u, v) = square_to(d);
        let around = [0, 1, 2, 3, 4, 5, 6, 7].map(|i| {
            let (sin, cos) = (f64::from(i) * std::f64::consts::FRAC_PI_4).sin_cos();
            add(scale(u, cos), scale(v, sin))
        });
        // On each side of the place there is material, for `by` at least.
        let solid = |p: V, by: f64| {
            around.iter().all(|a| {
                let hit = self.mesh.hit(p, *a);
                let hit = hit.and_then(|(t, i)| Some((t, self.mesh.tris.get(i)?)));
                hit.is_some_and(|(t, tri)| t > by && dot(tri.n, *a) > 0.0)
            })
        };
        let goes_in = |h: &Stack, p: V, d: V| {
            let mut past = PAST.iter().map(|s| add(p, scale(d, *s)));
            past.any(|p| h.holds(p, ALONG))
        };
        // The way goes on into both holes, just beside it to the side `a`.
        let leads = |a: V| {
            let under = UNDER.iter().map(|by| scale(a, *by));
            let ends = |h: &Stack, p: V, d: V| under.clone().any(|by| goes_in(h, add(p, by), d));
            ends(hole, from, scale(d, -1.0)) && ends(other, to, d)
        };
        let at = |k: f64| add(from, scale(sub(to, from), k));
        if solid(at(0.5), ASIDE) {
            return leads([0.0; 3]);
        }
        around.iter().any(|a| {
            let clear = |k: f64| solid(add(at(k), scale(*a, ASIDE)), 0.4 * ASIDE);
            leads(*a) && [0.25, 0.5, 0.75].into_iter().all(clear)
        })
    }

    /// On the way from the hole to a face comes the wall of the hole first and then a face that
    /// `is_it`, with the material between them. The ray has to start in the hole, and the place on
    /// the exact wall can be behind the flat triangles of the mesh: it starts a bit nearer to the axis
    /// or, at a round end, a bit back on its way.
    pub(crate) fn passes(
        &self,
        hole: &Stack,
        [from, to]: [V; 2],
        web: f64,
        is_it: impl Fn(usize) -> bool,
    ) -> bool {
        let over = hole.across(from);
        let r = len(over);
        // Square to the axis: further back on its own way can be behind the floor of the hole.
        let back = (0.02 * r + MEET).min(r / 2.0);
        let beside = sub(from, scale(unit(over), back));
        let radii = hole.sections.iter().flat_map(|s| s.r);
        let wide = SAG * radii.fold(0.0, f64::max) + MEET;
        let behind = sub(from, scale(unit(sub(to, from)), wide));
        self.leads(hole, [beside, to], web, false, &is_it)
            || self.leads(hole, [behind, to], web, true, &is_it)
    }

    /// The same for one start. With `inside` the ray has to leave the hole first: a start that is not
    /// in the hole does not count.
    fn leads(
        &self,
        hole: &Stack,
        [mut o, to]: [V; 2],
        web: f64,
        inside: bool,
        is_it: &impl Fn(usize) -> bool,
    ) -> bool {
        let (start, d) = (len(sub(to, o)), unit(sub(to, o)));
        // A step of the hole is a flat face beside it, square to it, that looks into it. Another face
        // there is the wall of what the hole opens into.
        let level = |f: &Face| f.kind == "plane" && dot(f.normal, hole.axis).abs() > 0.9999;
        let step = |f: usize| hole.beside.contains(&f) && self.brep.faces.get(f).is_some_and(level);
        let (mut gone, mut wall, mut there) = (0.0, false, false);
        for _ in 0..8 {
            let Some((t, tri)) = self.mesh.hit(o, d) else {
                break;
            };
            let Some(tri) = self.mesh.tris.get(tri) else {
                break;
            };
            gone += t;
            // The triangles of the two can lie past each other when the wall is very thin.
            let thin = web < 3.0 * MESH;
            let leaves = dot(tri.n, d) < 0.0;
            let own = hole.faces.contains(&tri.face)
                || hole.floors.contains(&tri.face)
                || (!wall && leaves && step(tri.face));
            if inside && !wall && !(own && leaves) {
                break;
            }
            if own && (!there || thin) {
                wall = true;
            } else if is_it(tri.face) && (wall || thin) && !leaves {
                there = true;
            } else {
                break;
            }
            if wall && there {
                return (gone - start).abs() < 3.0 * MESH;
            }
            o = add(o, scale(d, t + 1e-7));
            gone += 1e-7;
        }
        false
    }
}

impl Stack {
    /// `p` lies straight over the flat end or step that this part of the wall stands on, and that flat
    /// is nearer to it than the place `on` the wall is. The two are one convex body, with no thinnest
    /// place at the wall: the material gets thinner along the flat, up to where that is measured
    /// itself or the hole of `p` opens on it.
    fn is_flat_nearer(&self, wall: Option<usize>, on: V, p: V) -> bool {
        let (t, r) = (self.depth(p), len(self.across(p)));
        let rims = |s: &Section| [0, 1].map(|k| (s.t[k], s.r[k]));
        let mine = self.sections.iter().filter(|s| Some(s.wall) == wall);
        mine.flat_map(rims).any(|(at, wide)| {
            // The flat goes in to the axis, or to the next part of the wall.
            let level = |x: f64| (x - at).abs() < MEET;
            let end = self.ends.iter().filter(|e| level(e.t[0])).map(|_| 0.0);
            let next = self.sections.iter().flat_map(rims);
            let next = next.filter(|q| level(q.0)).map(|q| q.1);
            let inner = end.chain(next).fold(wide, f64::min);
            let over = inner < wide - MEET && r < wide - MEET;
            over && (t - at).hypot(r - r.max(inner)) < len(sub(p, on)) - MEET
        })
    }
}

/// The hole and a face that is not next to it in the file are no way apart, and the material is
/// between them: nothing is left of the wall. (The mouth of a hole can lie on a face of another
/// body, and a face can start where the hole ends: there is no wall between those.)
pub(crate) fn touches(hole: &Stack, look: &Look, c: &Cell) -> bool {
    if hole.cut || hole.beside.contains(&c.face) {
        return false;
    }
    let (to, n) = (look.line(c, 0.0)[1], c.normal());
    let (t, [lo, hi]) = (hole.depth(to), hole.span());
    let along = dot(n, hole.axis);
    if along.abs() < OPENS {
        return t > lo + MEET && t < hi - MEET && dot(n, hole.across(to)) > 0.0;
    }
    let end = if along > 0.0 { hi } else { lo };
    let r = hole
        .sections
        .iter()
        .flat_map(|s| [0, 1].map(|k| (s.t[k], s.r[k])));
    let open = r
        .filter(|(t, _)| (t - end).abs() < MEET)
        .any(|(_, r)| r > MEET);
    let floor = hole.ends.iter().any(|s| (s.t[0] - end).abs() < MEET);
    (t - end).abs() < 2.0 * MEET && (floor || !open)
}
