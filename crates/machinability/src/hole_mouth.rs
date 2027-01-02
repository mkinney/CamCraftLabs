//! Which part of a hole a face beside it belongs to (MACH-HOLE-EDGE, CamCraftLabs#1618): its own mouth,
//! or the flat face under its own end. Such a face is left out for that part only. A wider part of
//! the same hole behind the mouth, for example a counterbore from the far side, is measured.
//! Provenance: our own geometry (distances from a point to lines in a plane through the axis).

use crate::brep::Face;
use crate::geom::{V, dot, len, sub, unit};
use crate::hole_skin::goes_on;
use crate::hole_stack::{Section, Stack};
use crate::hole_surface::Surface;
use crate::hole_wall::{MEET, OPENS, Part};
use crate::hole_wall_cell::{Cell, Look};
use std::collections::{BTreeMap, BTreeSet};

/// A part is wider than another by more than this (mm).
const WIDER: f64 = 1e-2;
/// How much a place counts as farther away for each mm that the mouth is nearer to it: so much that
/// the search ends where both are equally far, and there within `EQUAL` (mm).
const NEARER: f64 = 1000.0;
const EQUAL: f64 = 2e-3;
/// The wall of a cut within this angle (cosine) of the flat wall that it goes over into.
const END: f64 = 0.9998;

/// The face is flat and square to the hole.
pub(crate) fn level(hole: &Stack, f: &Face) -> bool {
    f.kind == "plane" && dot(f.normal, hole.axis).abs() > 0.9999
}

/// The face lies in the plane of the other one and looks the same way.
pub(crate) fn same_plane(m: &Face, f: &Face) -> bool {
    let way = m.vertices.first().zip(f.vertices.first());
    let level = |(a, b): (&V, &V)| dot(sub(*b, *a), m.normal).abs() < MEET;
    let flat = m.kind == "plane" && f.kind == "plane";
    flat && dot(m.normal, f.normal) > 1.0 - 1e-9 && way.is_some_and(level)
}

impl Part<'_> {
    /// The parts of the hole (places in [`Stack::walls`]) that come out at the face. A file can have
    /// the face of a mouth in two pieces: a flat one in the same plane counts.
    pub(crate) fn come_out_at(&self, hole: &Stack, f: &Face) -> BTreeSet<usize> {
        let across = f.kind == "plane" && dot(f.normal, hole.axis).abs() >= OPENS;
        let its = |m: usize| self.brep.faces.get(m).is_some_and(|m| same_plane(m, f));
        self.parts_at(hole, |m| m == f.id || (across && its(m)))
    }

    /// The parts of the hole that end at a floor or a step which MACH-THIN-WALL tells together with
    /// this face.
    pub(crate) fn told_as_floor(&self, hole: &Stack, f: &Face) -> BTreeSet<usize> {
        if !level(hole, f) {
            return BTreeSet::new();
        }
        let flat = |x: usize| self.brep.faces.get(x).is_some_and(|x| level(hole, x));
        let with = |x: usize| {
            self.floors
                .iter()
                .any(|t| t.contains(&f.id) && t.contains(&x))
        };
        self.parts_at(hole, |m| m != f.id && flat(m) && with(m))
    }

    /// The parts of the hole that end at a floor or a step which a finding of MACH-THIN-WALL tells
    /// together with a face that is not square to the hole, and the places of those findings in
    /// [`Part::floors`]. The wall beside such a part is the least place of the material over the
    /// step, while the finding tells the middle thickness of it: the finding is left to the wall
    /// of the hole (CamCraftLabs#1660).
    pub(crate) fn told_over(&self, hole: &Stack, f: &Face) -> BTreeMap<usize, Vec<usize>> {
        if level(hole, f) {
            return BTreeMap::new();
        }
        let flat = |x: usize| self.brep.faces.get(x).is_some_and(|x| level(hole, x));
        let mut out: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
        for (i, m) in hole.met.iter().enumerate() {
            for x in m.iter().filter(|x| **x != f.id && flat(**x)) {
                for (k, t) in self.floors.iter().enumerate() {
                    if t.contains(&f.id) && t.contains(x) {
                        out.entry(i).or_default().push(k);
                    }
                }
            }
        }
        out
    }

    /// The thinnest place is where the round wall of a cut goes over into a flat wall, the side is
    /// parallel to that one, and MACH-THIN-WALL has a finding with the two. (It takes the middle
    /// value over a face, so a side beside a small part of the flat wall gives none.)
    pub(crate) fn told_by_the_flat(&self, look: &Look, c: &Cell, f: &Face) -> bool {
        if f.kind != "plane" || look.hole.flats.is_empty() {
            return false;
        }
        let from = unit(look.hole.across(look.line(c, 0.0)[0]));
        let its = |x: &usize| self.brep.faces.get(*x).is_some_and(|x| same_plane(x, f));
        let told = |m: usize| {
            let mut all = self.floors.iter();
            all.any(|t| t.contains(&m) && t.iter().any(|x| *x == f.id || its(x)))
        };
        let mut flats = look.hole.flats.iter();
        flats.any(|(n, m)| dot(*n, f.normal) > END && dot(*n, from) > END && told(*m))
    }

    /// The parts of the hole that meet a face which `is_it`.
    fn parts_at(&self, hole: &Stack, is_it: impl Fn(usize) -> bool) -> BTreeSet<usize> {
        let all = hole.met.iter().enumerate();
        let at = all.filter(|(_, m)| m.iter().any(|x| is_it(*x)));
        at.map(|(i, _)| i).collect()
    }
}

/// The part of the hole is wider than the narrowest place of those that come out at a face (`out`):
/// it lies behind that mouth, with material between it and the face. For one that is not wider the
/// mouth itself is nearer to each place of the face.
pub(crate) fn behind(hole: &Stack, out: &BTreeSet<usize>, s: &Section) -> bool {
    let mouth = hole.sections.iter().filter(|x| out.contains(&x.wall));
    let least = mouth.flat_map(|x| x.r).fold(f64::MAX, f64::min);
    !out.contains(&s.wall) && s.r[0].max(s.r[1]) > least + WIDER
}

/// The part of the hole goes on into one that comes out at the face, with the same radius and no wider
/// than that one: the two are one wall, and it runs out to nothing at the mouth.
pub(crate) fn runs_out(hole: &Stack, out: &BTreeSet<usize>, s: &Section) -> bool {
    let into = |k: usize| goes_on(hole, s, k).is_some_and(|q| out.contains(&q.wall));
    !out.contains(&s.wall) && !behind(hole, out, s) && (into(0) || into(1))
}

impl Look<'_> {
    /// How much nearer the mouth of the hole in this face is to a place of it than `web`, 0 where it
    /// is not. (A round face along the hole is a side, also beside the place where the hole is open.)
    fn nearer(&self, p: V, n: V, web: f64) -> f64 {
        let flat = matches!(self.surface, Some(Surface::Flat));
        if self.mouth.is_empty() || !flat && dot(n, self.hole.axis).abs() < OPENS {
            return 0.0;
        }
        let (t, r) = (self.hole.depth(p), len(self.hole.across(p)));
        let far = self.mouth.iter().map(|s| {
            let [a, b] = s.nearest(t, r);
            (a - t).hypot(b - r)
        });
        (web - far.fold(f64::MAX, f64::min)).max(0.0)
    }

    /// What the wall at a place of the face counts as for the search: a place that is nearer to the
    /// mouth counts as thicker.
    pub(crate) fn counted(&self, p: V, n: V, web: f64) -> f64 {
        web + NEARER * self.nearer(p, n, web)
    }

    /// The wall at the thinnest place of a piece, `None` when that place belongs to the mouth.
    pub(crate) fn wall(&self, c: &Cell) -> Option<f64> {
        let by = self.nearer(c.place(0.0), c.normal(), c.web) / (1.0 + NEARER);
        (by < EQUAL).then_some(c.web - NEARER * by)
    }
}
