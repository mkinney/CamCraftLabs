//! The holes and round cuts of a part, for the least wall beside them (MACH-HOLE-EDGE,
//! CamCraftLabs#1618): bores with all their walls, conical holes with no bore, and round cuts that
//! are no whole hole (the end of a slot, a hole that is open at one side).
//! Provenance: our own geometry.

use crate::brep::Brep;
use crate::cyl::CylGroup;
use crate::geom::{Mesh, V, add, cross, dot, len, scale, sub, unit};
use crate::hole_cone::{cone, outline};
use crate::hole_stack::{GAP, Next, Stack, Wedge, facets, goes_round};
use std::collections::{BTreeMap, BTreeSet};
use std::f64::consts::{FRAC_PI_2, PI, TAU};

/// An arc of this angle or more (170 degrees) is the end of a slot, or a cut like it.
const HALF: f64 = 170.0 * TAU / 360.0;
/// A shorter arc, from this angle on (20 degrees), counts when it is open at a side.
const SHALLOW: f64 = 20.0 * TAU / 360.0;
/// A cone alone with no gap wider than this (190 degrees) is a hole that is open, or half of a slot.
const OPEN_CONE: f64 = 190.0 * TAU / 360.0;
/// An arc whose wall looks to one side at least this much is in one piece, up to half a circle.
const ONE_SIDE: f64 = 0.6;
/// A flat wall goes over into a round one when it is this near to the radius from its axis (share).
const TANGENT: f64 = 0.01;
/// A wall that leans less than this from the axis (sine) stands along the hole.
const ALONG: f64 = 0.05;

/// The holes, each with all its bores and walls. A bore is in one of them only.
pub(crate) fn holes(brep: &Brep, next: &Next, bores: &[CylGroup]) -> Vec<Stack> {
    let of: BTreeMap<usize, usize> = bores
        .iter()
        .enumerate()
        .flat_map(|(i, g)| g.faces.iter().map(move |f| (*f, i)))
        .collect();
    let mut out: Vec<Stack> = Vec::new();
    let mut taken: BTreeSet<usize> = BTreeSet::new();
    for g in bores {
        if g.faces.iter().any(|f| taken.contains(f)) {
            continue;
        }
        let mut s = Stack::new(g, false);
        s.add_group(brep, g);
        s.grow(brep, next, bores, &of);
        taken.extend(&s.faces);
        out.push(s);
    }
    out
}

/// Two blind holes in line are one hole for the reader. The thinnest material between them along the
/// axis, with the parts of the hole on its two sides. Between two flat ends it is left out when a
/// finding of MACH-THIN-WALL has both (`thin`: the faces of each).
pub(crate) fn between_ends(
    mesh: &Mesh,
    h: &Stack,
    thin: &[Vec<usize>],
) -> Option<(CylGroup, CylGroup, f64)> {
    let g = h.groups.first()?;
    let mut sections = h.sections.clone();
    sections.sort_by(|a, b| a.t[0].total_cmp(&b.t[0]));
    let part = |lo: f64, hi: f64| CylGroup {
        depth: hi - lo,
        centre: h.point((lo + hi) / 2.0, 0.0, [0.0; 3]),
        ..g.clone()
    };
    let flat = |t: f64| {
        let mut ends = h.ends.iter().zip(&h.floors);
        ends.find(|(e, _)| (e.t[0] - t).abs() < 1e-3).map(|x| *x.1)
    };
    let told = |lo: f64, hi: f64| {
        let ends = flat(lo).zip(flat(hi));
        ends.is_some_and(|(a, b)| thin.iter().any(|t| t.contains(&a) && t.contains(&b)))
    };
    // The way along the axis, a bit beside it: a tip is one point.
    let beside = scale(crate::sizes::square_to(h.axis).0, 1e-3);
    let solid = |lo: f64, hi: f64| {
        let o = add(h.point(lo - 0.05, 0.0, [0.0; 3]), beside);
        let first = mesh
            .hit(o, h.axis)
            .and_then(|(t, i)| Some((t, mesh.tris.get(i)?)));
        first.is_some_and(|(t, x)| {
            t < hi - lo + 0.05 && h.faces.contains(&x.face) && dot(x.n, h.axis) < 0.0
        })
    };
    let (mut from, mut to) = (sections.first()?.t[0], sections.first()?.t[1]);
    let mut least: Option<(CylGroup, CylGroup, f64)> = None;
    for s in &sections {
        if s.t[0] > to + 1e-3 && !told(to, s.t[0]) && solid(to, s.t[0]) {
            let web = s.t[0] - to;
            if least.as_ref().is_none_or(|l| web < l.2) {
                least = Some((part(from, to), part(s.t[0], h.span()[1]), web));
            }
            from = s.t[0];
        }
        to = to.max(s.t[1]);
    }
    least
}

/// The conical holes with no bore: a taper, or a centre mark; and those that do not go all the way
/// round, from half a turn on: the end of a slot with draft, a taper that is open at a side. `taken`
/// are the faces of the holes and the cuts.
pub(crate) fn tapers(
    brep: &Brep,
    next: &Next,
    taken: &BTreeSet<usize>,
) -> (Vec<Stack>, Vec<Stack>) {
    let cones = brep
        .faces
        .iter()
        .filter(|f| f.kind == "cone" && !taken.contains(&f.id));
    let mut out: Vec<Stack> = Vec::new();
    for f in cones {
        if out.iter().any(|s| s.faces.contains(&f.id)) {
            continue;
        }
        let one = || {
            let (origin, axis, ..) = cone(brep, next, f)?;
            let line = outline(origin, axis, f)?;
            let (a, b) = (line.first()?, line.last()?);
            let named = CylGroup {
                faces: vec![f.id],
                axis,
                // It is named by its wide end.
                radius: a[1].max(b[1]),
                depth: b[0] - a[0],
                centre: add(origin, scale(axis, (a[0] + b[0]) / 2.0)),
                angle: TAU,
            };
            let mut s = Stack::new(&named, false);
            s.taper = true;
            let sections = s.turned(brep, next, f, OPEN_CONE)?;
            s.cut = s.turned(brep, next, f, GAP).is_none();
            s.add_turned(f.id, sections);
            s.groups.push(named);
            s.grow(brep, next, &[], &BTreeMap::new());
            Some(s)
        };
        out.extend(one());
    }
    out.into_iter().partition(|s| !s.cut)
}

/// The round cuts that are no holes: the ends of slots, holes that are open at one side (`open`
/// has those that go nearly round), and shorter arcs that are open at a side.
///
/// `bores` are the holes: one that is part of a hole through a round face, for example its narrower
/// end, is taken out of them.
pub(crate) fn cuts(
    brep: &Brep,
    next: &Next,
    (arcs, open): (&[CylGroup], &[CylGroup]),
    bores: &mut Vec<CylGroup>,
) -> Vec<Stack> {
    let (whole, arcs): (Vec<CylGroup>, Vec<CylGroup>) =
        arcs.iter().cloned().partition(|g| is_whole(brep, g));
    let mut out = joined(brep, next, &whole, bores);
    let one = |g: &CylGroup| {
        let mut s = Stack::new(g, true);
        let (mut to, mut area) = ([0.0; 3], 0.0);
        let walls = g.faces.iter().filter_map(|f| brep.faces.get(*f));
        for (n, _) in walls.flat_map(facets) {
            (to, area) = (sub(to, n), area + len(n));
        }
        // An arc in one piece: the mean of its directions out is sin(a) / a, a half of its angle.
        let half = (g.angle / 2.0).min(FRAC_PI_2);
        if g.angle < 1.1 * PI && len(to) > ONE_SIDE * area {
            let to = unit(to);
            let side = cross(g.axis, to);
            let mix = |a: f64, b: f64| add(scale(to, a), scale(side, b));
            let (sin, cos) = half.sin_cos();
            s.wedge = Some(Wedge {
                bounds: [mix(sin, cos), mix(sin, -cos)],
                tips: [mix(cos, -sin), mix(cos, sin)],
            });
        }
        s.add_group(brep, g);
        s.grow(brep, next, &[], &BTreeMap::new());
        let along = sides(brep, &s);
        s.flats = along.iter().filter(|x| x.1).map(|x| (x.0, x.2)).collect();
        // The round corner of a pocket goes over into a flat wall at both of its ends.
        let counts = g.angle >= HALF || along.iter().any(|x| !x.1);
        counts.then_some(s)
    };
    let long = arcs.iter().filter(|g| g.angle >= SHALLOW);
    out.extend(long.chain(open).filter_map(one));
    out
}

/// The wall goes all the way round, though its angle is less than a turn: its mouth in a round face
/// is not level.
fn is_whole(brep: &Brep, g: &CylGroup) -> bool {
    let walls = g.faces.iter().filter_map(|f| brep.faces.get(*f));
    let points = walls.flat_map(|f| f.vertices.iter());
    goes_round(
        g.axis,
        GAP,
        points.map(|p| {
            let d = sub(*p, g.centre);
            sub(d, scale(g.axis, dot(d, g.axis)))
        }),
    )
}

/// The holes that open on a round face, each with all its bores.
fn joined(brep: &Brep, next: &Next, whole: &[CylGroup], bores: &mut Vec<CylGroup>) -> Vec<Stack> {
    let all: Vec<CylGroup> = whole.iter().chain(bores.iter()).cloned().collect();
    let mut out = holes(brep, next, &all);
    let has = |s: &Stack, g: &CylGroup| g.faces.iter().any(|f| s.faces.contains(f));
    out.retain(|s| whole.iter().any(|g| has(s, g)));
    bores.retain(|g| !out.iter().any(|s| has(s, g)));
    for s in &mut out {
        (s.cut, s.whole) = (true, true);
    }
    out
}

/// The flat faces along a cut that meet its wall: the direction from the axis to each, whether the
/// round wall goes over into it with no corner, and the face.
fn sides(brep: &Brep, s: &Stack) -> Vec<(V, bool, usize)> {
    let flat = s.beside.iter().filter_map(|f| brep.faces.get(*f));
    let flat = flat.filter(|f| f.kind == "plane" && dot(f.normal, s.axis).abs() < ALONG);
    let r = s.groups.first().map_or(0.0, |g| g.radius);
    flat.filter_map(|f| {
        let far = dot(s.across(*f.vertices.first()?), f.normal);
        Some((
            scale(f.normal, far.signum()),
            (far.abs() - r).abs() < TANGENT * r,
            f.id,
        ))
    })
    .collect()
}
