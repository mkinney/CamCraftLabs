//! The flat legs of a bent sheet part (CamCraftLabs#641): each leg's two skins, the outline of one
//! skin with what borders it (the cut edge, a bend, something else), and the round holes through it.
//! Provenance: our own geometry on the reader's faces, edges and mesh.

use crate::brep::{Brep, Face};
use crate::cyl::{self, CylGroup};
use crate::geom::{Mesh, V, add, cross, dot, len, scale, sub, unit};
use crate::holes;
use crate::sheet::{Sheet, cylinder, neighbours, off_axis, sweep, wall_pieces};
use std::collections::{BTreeMap, BTreeSet};

/// Two directions are square within this (the cosine of the angle between them).
const SQUARE: f64 = 0.02;
/// A mesh corner lies on a surface within this, in mm.
const ON: f64 = 2e-3;
/// Largest open angle between neighbouring wall points of a round hole, in radians.
const MAX_GAP: f64 = 1.1;

/// What borders a piece of a leg's outline.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Border {
    /// A cut edge square to the sheet: a plane or a cylinder face.
    Cut(usize),
    /// The tangent line of a bend: the bend's cylinder face.
    Bend(usize),
    /// Any other face (a chamfered or rounded edge, a countersink, a freeform edge).
    Other(usize),
}

/// One straight piece of a leg's outline, in the order that keeps the material on its left.
#[derive(Debug, Clone, Copy)]
pub struct Seg {
    pub a: V,
    pub b: V,
    pub border: Border,
    /// On the outside of the leg, not round a hole or a window.
    pub outer: bool,
}

/// A bend as a leg's holes see it.
#[derive(Debug, Clone, Copy)]
pub struct BendAt {
    /// The inside radius.
    pub radius: f64,
    /// From the tangent line back to the corner where the inside skins of the two legs would meet,
    /// at most the radius: R for a bend of 90 degrees and more.
    pub setback: f64,
}

#[derive(Debug, Clone)]
pub struct Leg {
    /// The outward normal of the skin that `segs` runs round.
    pub n: V,
    pub thickness: f64,
    pub segs: Vec<Seg>,
    /// The round holes through the leg, each with only its own wall faces in this leg.
    pub holes: Vec<CylGroup>,
    /// The holes (indexes into `holes`) whose wall runs into a bend.
    pub in_bend: Vec<usize>,
}

impl Leg {
    /// The direction across a piece of the outline, into the material.
    pub fn inward(&self, s: &Seg) -> V {
        unit(cross(self.n, sub(s.b, s.a)))
    }

    /// The point `p` of the skin moved to the middle of the sheet.
    pub fn middle(&self, p: V) -> V {
        add(p, scale(self.n, -self.thickness / 2.0))
    }
}

fn key(v: V) -> [i64; 3] {
    v.map(|c| (c * 1e5).round() as i64)
}

/// The bend with the cylinder face `f`, when `f` is the inside or the outside of one (a kernel may
/// split a bend into several faces, so the axis and the radius are compared, not the face).
pub fn bend_at(brep: &Brep, sh: &Sheet, f: &Face) -> Option<BendAt> {
    let (o, a, r, hollow) = cylinder(f)?;
    sh.bends.iter().find_map(|&(inner, outer)| {
        let g = brep.faces.get(if hollow { inner } else { outer })?;
        let (o2, a2, r2, hollow2) = cylinder(g)?;
        let same = hollow == hollow2
            && dot(a, a2).abs() > 0.999
            && (r - r2).abs() < ON
            && off_axis(o, o2, a2) < ON;
        let i = brep.faces.get(inner)?;
        let radius = i.radius?;
        let angle = sweep(brep, i, a2, radius).min(std::f64::consts::FRAC_PI_2);
        same.then_some(BendAt {
            radius,
            setback: radius * (angle / 2.0).tan(),
        })
    })
}

/// The flat legs next to the bends of a sheet part.
pub fn legs(brep: &Brep, mesh: &Mesh, sh: &Sheet) -> Vec<Leg> {
    let bends: Vec<usize> = brep
        .faces
        .iter()
        .filter(|f| bend_at(brep, sh, f).is_some())
        .map(|f| f.id)
        .collect();
    // The skins: the planes that a bend runs into, tangent to its cylinder.
    let skins: Vec<&Face> = neighbours(brep, &bends)
        .into_iter()
        .filter_map(|i| brep.faces.get(i))
        .filter(|f| f.kind == "plane" && bends.iter().any(|&b| tangent(brep, f, b)))
        .collect();
    let groups = cyl::groups(brep);
    let mut seen: BTreeSet<usize> = BTreeSet::new();
    let mut out = Vec::new();
    for f in skins {
        if seen.contains(&f.id) {
            continue;
        }
        let front = wall_pieces(brep, f);
        seen.extend(&front);
        let Some((back, thickness)) = other_skin(brep, mesh, f, sh.thickness) else {
            continue;
        };
        let back = wall_pieces(brep, back);
        seen.extend(&back);
        let n = unit(f.normal);
        let segs = outline(brep, &front, n, &bends);
        let next: Vec<usize> = front.iter().chain(&back).copied().collect();
        let next = neighbours(brep, &next);
        let mut leg = Leg {
            n,
            thickness,
            segs,
            holes: Vec::new(),
            in_bend: Vec::new(),
        };
        for g in &groups {
            if let Some((h, bent)) = hole_in(brep, g, &leg, &next, &bends) {
                if bent {
                    leg.in_bend.push(leg.holes.len());
                }
                leg.holes.push(h);
            }
        }
        out.push(leg);
    }
    out
}

fn tangent(brep: &Brep, f: &Face, bend: usize) -> bool {
    let (Some(o), Some((c, a, r, _))) = (f.origin, brep.faces.get(bend).and_then(cylinder)) else {
        return false;
    };
    let n = unit(f.normal);
    dot(n, a).abs() < SQUARE && (dot(sub(c, o), n).abs() - r).abs() < 0.01 * r + ON
}

/// The skin on the other side of the sheet from `f`, and the distance between the two.
fn other_skin<'a>(brep: &'a Brep, mesh: &Mesh, f: &Face, t: f64) -> Option<(&'a Face, f64)> {
    let (n, o) = (unit(f.normal), f.origin?);
    f.triangles.iter().find_map(|tri| {
        let [a, b, c] = [tri[0], tri[1], tri[2]].map(|i| f.vertices.get(i).copied());
        let p = scale(add(add(a?, b?), c?), 1.0 / 3.0);
        let (_, hit) = mesh.hit(add(p, scale(n, -1e-3)), scale(n, -1.0))?;
        let g = brep.faces.get(mesh.tris.get(hit)?.face)?;
        let d = dot(sub(o, g.origin?), n);
        let back = g.kind == "plane" && dot(unit(g.normal), n) < -0.999;
        (back && (d - t).abs() <= 0.1 * t + 0.01).then_some((g, d))
    })
}

/// The outline of the skin made of the faces `front`: the mesh edges that only one triangle uses.
fn outline(brep: &Brep, front: &[usize], n: V, bends: &[usize]) -> Vec<Seg> {
    let mut edges: BTreeMap<([i64; 3], [i64; 3]), (V, V)> = BTreeMap::new();
    for f in front.iter().filter_map(|&i| brep.faces.get(i)) {
        for t in &f.triangles {
            let (Some(&a), Some(&b), Some(&c)) = (
                f.vertices.get(t[0]),
                f.vertices.get(t[1]),
                f.vertices.get(t[2]),
            ) else {
                continue;
            };
            let up = dot(cross(sub(b, a), sub(c, a)), n) > 0.0;
            let turn = if up { [a, b, c] } else { [a, c, b] };
            for k in 0..3 {
                let (p, q) = (turn[k], turn[(k + 1) % 3]);
                if edges.remove(&(key(q), key(p))).is_none() {
                    edges.insert((key(p), key(q)), (p, q));
                }
            }
        }
    }
    let next: Vec<&Face> = neighbours(brep, front)
        .into_iter()
        .filter_map(|i| brep.faces.get(i))
        .collect();
    let mut segs: Vec<Seg> = edges
        .values()
        .filter_map(|&(a, b)| {
            border(&next, n, bends, a, b).map(|border| Seg {
                a,
                b,
                border,
                outer: false,
            })
        })
        .collect();
    mark_outside(&mut segs, n);
    segs
}

/// The face that borders the skin along `a` to `b`: the plane or cylinder that holds both points,
/// else another face with both points among its mesh corners.
fn border(next: &[&Face], n: V, bends: &[usize], a: V, b: V) -> Option<Border> {
    let on = |f: &&&Face| match (f.kind.as_str(), f.origin) {
        ("plane", Some(o)) => [a, b].iter().all(|p| dot(sub(*p, o), f.normal).abs() < ON),
        _ => cylinder(f)
            .is_some_and(|(o, x, r, _)| [a, b].iter().all(|p| (off_axis(*p, o, x) - r).abs() < ON)),
    };
    let has = |f: &&&Face| {
        let ends = [key(a), key(b)];
        ends.iter()
            .all(|e| f.vertices.iter().any(|v| key(*v) == *e))
    };
    let f = next
        .iter()
        .filter(|f| f.kind == "plane")
        .find(on)
        .or_else(|| next.iter().filter(|f| f.kind == "cylinder").find(on))
        .or_else(|| next.iter().find(has))?;
    Some(if bends.contains(&f.id) {
        Border::Bend(f.id)
    } else if square_to(f, n) {
        Border::Cut(f.id)
    } else {
        Border::Other(f.id)
    })
}

/// True for a plane or cylinder face that stands square on the sheet.
fn square_to(f: &Face, n: V) -> bool {
    match cylinder(f) {
        Some((_, a, _, _)) => dot(a, n).abs() > 1.0 - SQUARE * SQUARE,
        None => f.kind == "plane" && dot(unit(f.normal), n).abs() < SQUARE,
    }
}

/// Marks the pieces of the loop with the largest area: the outside of the leg.
fn mark_outside(segs: &mut [Seg], n: V) {
    let mut from: BTreeMap<[i64; 3], Vec<usize>> = BTreeMap::new();
    for (i, s) in segs.iter().enumerate() {
        from.entry(key(s.a)).or_default().push(i);
    }
    let mut best: (f64, Vec<usize>) = (0.0, Vec::new());
    for start in 0..segs.len() {
        let (mut at, mut ring, mut area) = (start, Vec::new(), 0.0);
        // every piece is taken out of `from` once, so each belongs to one ring
        while let Some(list) = from.get_mut(&key(segs[at].a))
            && let Some(k) = list.iter().position(|&i| i == at)
        {
            list.swap_remove(k);
            ring.push(at);
            let (a, b) = (
                sub(segs[at].a, segs[start].a),
                sub(segs[at].b, segs[start].a),
            );
            area += dot(cross(a, b), n) / 2.0;
            match from.get(&key(segs[at].b)).and_then(|l| l.first()) {
                Some(&i) => at = i,
                None => break,
            }
        }
        if area > best.0 {
            best = (area, ring);
        }
    }
    for i in best.1 {
        segs[i].outer = true;
    }
}

/// The part of the cylinder group `g` that is a round hole through this leg, and whether its wall
/// runs into a bend. Holes on one axis in two legs are one group: only the faces at this leg count.
fn hole_in(
    brep: &Brep,
    g: &CylGroup,
    leg: &Leg,
    next: &[usize],
    bends: &[usize],
) -> Option<(CylGroup, bool)> {
    if dot(g.axis, leg.n).abs() < 0.999 {
        return None;
    }
    let mut faces: Vec<usize> = g
        .faces
        .iter()
        .copied()
        .filter(|f| next.contains(f))
        .collect();
    // a hole split into several faces along its axis or round it
    faces.extend(
        neighbours(brep, &faces)
            .into_iter()
            .filter(|f| g.faces.contains(f)),
    );
    let walls: Vec<&Face> = faces.iter().filter_map(|&i| brep.faces.get(i)).collect();
    let points: Vec<V> = walls.iter().flat_map(|f| f.vertices.clone()).collect();
    let along = |p: &V| dot(sub(*p, g.centre), g.axis);
    let lo = points.iter().map(along).fold(f64::MAX, f64::min);
    let hi = points.iter().map(along).fold(f64::MIN, f64::max);
    if hi - lo < 1e-6 || !goes_round(&points, g) {
        return None;
    }
    let bent = neighbours(brep, &faces).iter().any(|f| bends.contains(f));
    let depth = hi - lo;
    let area: f64 = walls.iter().map(|f| f.area).sum();
    let hole = CylGroup {
        axis: g.axis,
        radius: g.radius,
        depth,
        centre: add(g.centre, scale(g.axis, (lo + hi) / 2.0)),
        angle: area / (g.radius * depth),
        faces,
    };
    let through = depth <= 1.1 * leg.thickness && holes::is_through(brep, &hole);
    (bent || through).then_some((hole, bent))
}

/// True when the wall points leave no wide gap round the axis: a hole, not an inside corner.
fn goes_round(points: &[V], g: &CylGroup) -> bool {
    let Some(first) = points.first() else {
        return false;
    };
    let flat = |p: V| {
        let d = sub(p, g.centre);
        sub(d, scale(g.axis, dot(d, g.axis)))
    };
    let x = unit(flat(*first));
    let y = cross(g.axis, x);
    if len(x) < 0.5 {
        return false;
    }
    let mut turn: Vec<f64> = points
        .iter()
        .map(|p| dot(flat(*p), y).atan2(dot(flat(*p), x)))
        .collect();
    turn.sort_by(f64::total_cmp);
    let wrap = turn[0] + std::f64::consts::TAU - turn[turn.len() - 1];
    turn.windows(2).map(|w| w[1] - w[0]).fold(wrap, f64::max) <= MAX_GAP
}
