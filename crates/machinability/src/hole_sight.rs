//! Is there only material between a place on the wall of a hole and a place on a face
//! (MACH-HOLE-EDGE, CamCraftLabs#1618).
//! Provenance: our own geometry (rays through the mesh).

use crate::brep::Face;
use crate::geom::{V, add, dot, len, scale, sub, unit};
use crate::hole_stack::Stack;
use crate::hole_wall::{MEET, MESH, OPENS, Part};
use crate::hole_wall_cell::{Cell, Look};

/// The flat triangles of a round end lie this share of its radius inside it (steps of 17 degrees along
/// it and round it: 2 (1 - cos 8.5), and some more).
const SAG: f64 = 0.03;

impl Part<'_> {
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
