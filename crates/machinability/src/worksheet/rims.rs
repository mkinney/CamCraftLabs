//! The round sides of a part, seen from above, for the size to measure on the Make it page
//! (CamCraftLabs#1357, #1395): which sides of the part a round reaches, also over a slot in it.
//! Provenance: our own geometry on the part's faces; the middle of a circle through three points is
//! textbook geometry.

use crate::brep::{Brep, Face};
use crate::geom::{V, cross, dot, sub};
use crate::other_ways::revolved;
use std::f64::consts::{FRAC_PI_2, PI, TAU};

/// Two round faces whose middle and radius differ by less, in mm, are one round side.
const SAME_RIM: f64 = 1e-3;
/// Points whose heights differ by less, in mm, lie at one height.
const LEVEL: f64 = 1e-5;
/// The steps in 1 mm of a middle and a radius that are worked out from the points of a face.
const FITTED: f64 = 1e4;

pub fn is_upright(axis: V) -> bool {
    axis[0].hypot(axis[1]) < 1e-6
}

/// A round side about an upright axis, seen from above: its middle and radius, the points on it, and
/// the arcs from one angle to another (0 to TAU) where it is there, one for each triangle.
pub struct Rim {
    pub c: V,
    pub r: f64,
    points: Vec<V>,
    arcs: Vec<[f64; 2]>,
}

impl Rim {
    fn add(&mut self, f: &Face) {
        self.points.extend(&f.vertices);
        for t in &f.triangles {
            self.arc(t.map(|i| f.vertices.get(i).map_or(0.0, |v| self.angle(v))));
        }
    }

    /// Adds a cone or a torus where it is as wide as the rim, at the height of `c`.
    fn add_at_height(&mut self, f: &Face) {
        for p in f.triangles.iter().filter_map(|t| corners(f, t)) {
            let up = p.map(|v| v[2] - self.c[2]);
            let mut on: Vec<V> = Vec::new();
            for i in 0..3 {
                let j = (i + 1) % 3;
                if up[i].abs() <= LEVEL {
                    on.push(p[i]);
                } else if up[j].abs() > LEVEL && up[i] * up[j] < 0.0 {
                    let part = up[i] / (up[i] - up[j]);
                    on.push([0, 1, 2].map(|k| p[i][k] + part * (p[j][k] - p[i][k])));
                }
            }
            if let [a, b, ..] = on[..] {
                self.arc([self.angle(&a), self.angle(&b), self.angle(&b)]);
                self.points.extend([a, b]);
            }
        }
    }

    /// Adds the arc over the three angles of a triangle.
    fn arc(&mut self, mut a: [f64; 3]) {
        a.sort_by(f64::total_cmp);
        // A triangle is narrow, so the widest free angle lies outside it.
        let free = [a[0] + TAU - a[2], a[1] - a[0], a[2] - a[1]];
        let (low, high) = if free[0] >= free[1].max(free[2]) {
            (a[0], a[2])
        } else if free[1] >= free[2] {
            (a[1], a[0])
        } else {
            (a[2], a[1])
        };
        if low <= high {
            self.arcs.push([low, high]);
        } else {
            self.arcs.extend([[low, TAU], [0.0, high]]);
        }
    }

    fn angle(&self, v: &V) -> f64 {
        let a = (v[1] - self.c[1]).atan2(v[0] - self.c[0]);
        if a < 0.0 { a + TAU } else { a }
    }

    /// The arcs with those that touch made one, in their order.
    fn joined(&self) -> Vec<[f64; 2]> {
        let mut arcs = self.arcs.clone();
        arcs.sort_by(|a, b| a[0].total_cmp(&b[0]));
        let mut one: Vec<[f64; 2]> = Vec::new();
        for [a, b] in arcs {
            match one.last_mut() {
                Some(l) if a <= l[1] + 1e-6 => l[1] = l[1].max(b),
                _ => one.push([a, b]),
            }
        }
        one
    }

    /// Two arcs of the round lie opposite each other, so its full diameter can be measured. The two
    /// ends of a half round only touch.
    fn has_diameter(&self) -> bool {
        let one = self.joined();
        let least = SAME_RIM / self.r;
        let meet = |x: &[f64; 2], y: &[f64; 2]| (x[1] + PI).min(y[1]) - (x[0] + PI).max(y[0]);
        one.iter().any(|x| one.iter().any(|y| meet(x, y) > least))
    }

    /// How much a straight edge across the widest gap of the round lies inside it, in mm.
    pub fn deepest_gap(&self) -> f64 {
        let one = self.joined();
        let next = one.iter().skip(1).chain(one.first()).map(|a| a[0]);
        let gaps = one.iter().zip(next);
        let gaps = gaps.map(|(a, next)| (next - a[1]).rem_euclid(TAU));
        // A full round goes from 0 to TAU: its end meets its start.
        let wide = gaps.filter(|g| *g < TAU - 1e-6).fold(0.0, f64::max);
        self.r * (1.0 - (wide / 2.0).cos())
    }
}

fn corners(f: &Face, t: &[usize; 3]) -> Option<[V; 3]> {
    let [a, b, c] = t.map(|i| f.vertices.get(i).copied());
    Some([a?, b?, c?])
}

/// The middle and the radius of the circle through three points of the list that lie far apart; none
/// when all lie on one line.
fn circle(points: &[[f64; 2]]) -> Option<([f64; 2], f64)> {
    let first = *points.first()?;
    let far = |p: &[f64; 2]| p[0].hypot(p[1]);
    let from = points.iter().map(|p| [p[0] - first[0], p[1] - first[1]]);
    let b = from.clone().max_by(|p, q| far(p).total_cmp(&far(q)))?;
    let off = |p: &[f64; 2]| b[0] * p[1] - b[1] * p[0];
    let c = from.max_by(|p, q| off(p).abs().total_cmp(&off(q).abs()))?;
    let twice = 2.0 * off(&c);
    if twice.abs() <= 1e-6 * far(&b) {
        return None;
    }
    let (bb, cc) = (far(&b).powi(2), far(&c).powi(2));
    let x = (c[1] * bb - b[1] * cc) / twice;
    let y = (b[0] * cc - c[0] * bb) / twice;
    Some(([first[0] + x, first[1] + y], x.hypot(y)))
}

/// The middle of a face that is round about an upright axis. The reader gives none for a cone and a
/// torus, so it comes from the points at one height, which lie on a circle.
fn middle(f: &Face) -> Option<[f64; 2]> {
    let mut points = f.vertices.clone();
    points.sort_by(|a, b| a[2].total_cmp(&b[2]));
    let mut levels: Vec<&[V]> = points.chunk_by(|a, b| b[2] - a[2] <= LEVEL).collect();
    // One height proves nothing: a round that lies on its side has four points at the height of its
    // axis, the corners of a trapezoid, and those are always on a circle.
    if f.kind == "torus" && levels.iter().filter(|l| l.len() > 2).count() < 2 {
        return None;
    }
    levels.sort_by_key(|l| std::cmp::Reverse(l.len()));
    levels.into_iter().find_map(|level| {
        let flat: Vec<[f64; 2]> = level.iter().map(|v| [v[0], v[1]]).collect();
        let (c, r) = circle(&flat)?;
        let on = |p: &[f64; 2]| ((p[0] - c[0]).hypot(p[1] - c[1]) - r).abs() < SAME_RIM;
        let round = flat.iter().all(on) && one_outline(f, c);
        (round && revolved(f, [0.0, 0.0, 1.0], [c[0], c[1], 0.0])).then_some(c)
    })
}

/// How far each point of a face is from the upright axis through `c`, with its height.
fn outline(f: &Face, c: [f64; 2]) -> Vec<[f64; 2]> {
    let out = |v: &V| [(v[0] - c[0]).hypot(v[1] - c[1]), v[2]];
    f.vertices.iter().map(out).collect()
}

/// All points of the face, at every height, lie on the one outline that is turned about the axis
/// through `c`: a straight line for a cone, the circle of the tube for a torus.
fn one_outline(f: &Face, c: [f64; 2]) -> bool {
    let line = outline(f, c);
    if f.kind == "torus"
        && let Some((tube, t)) = circle(&line)
    {
        let on = |p: &[f64; 2]| ((p[0] - tube[0]).hypot(p[1] - tube[1]) - t).abs() < SAME_RIM;
        // With its middle on the axis the tube is a sphere: two rings of any round that lies on its
        // side are on one.
        return tube[0] > SAME_RIM && line.iter().all(on);
    }
    let by_height = |a: &&[f64; 2], b: &&[f64; 2]| a[1].total_cmp(&b[1]);
    let ends = line
        .iter()
        .min_by(by_height)
        .zip(line.iter().max_by(by_height));
    ends.is_some_and(|(a, b)| {
        let (out, up) = (b[0] - a[0], b[1] - a[1]);
        let off = |p: &[f64; 2]| ((p[0] - a[0]) * up - (p[1] - a[1]) * out) / out.hypot(up);
        up > LEVEL && line.iter().all(|p| off(p).abs() < SAME_RIM)
    })
}

/// The middle and the radius of the outside of a cone or a torus about an upright axis, where it is
/// widest; the height of the middle is that of this place.
fn widest(f: &Face) -> Option<(V, f64)> {
    let c = middle(f)?;
    let line = outline(f, c);
    let [mut r, mut z] = line.iter().copied().max_by(|a, b| a[0].total_cmp(&b[0]))?;
    // A torus can be widest between its points: at the height of the middle of its tube.
    if f.kind == "torus"
        && let Some((tube, t)) = circle(&line)
        && f.radius.is_none_or(|x| (x - t).abs() < SAME_RIM)
        && line
            .iter()
            .any(|p| p[0] > tube[0] && p[1] < tube[1] - LEVEL)
        && line
            .iter()
            .any(|p| p[0] > tube[0] && p[1] > tube[1] + LEVEL)
    {
        (r, z) = (tube[0] + t, tube[1]);
    }
    // The material is inside: there the face looks away from the axis.
    let there = |p: &[V; 3]| {
        let low = p.iter().any(|v| v[2] <= z + LEVEL);
        low && p.iter().any(|v| v[2] >= z - LEVEL)
    };
    let away = |[a, b, d]: [V; 3]| {
        let n = cross(sub(b, a), sub(d, a));
        n[0] * (a[0] - c[0]) + n[1] * (a[1] - c[1]) > -1e-9
    };
    let triangles = f.triangles.iter().filter_map(|t| corners(f, t));
    let fitted = |x: f64| (x * FITTED).round() / FITTED;
    let outside = triangles.filter(there).all(away);
    outside.then(|| ([fitted(c[0]), fitted(c[1]), z], fitted(r)))
}

/// The upright round sides; one that is cut into several faces, as by slots, is one again.
pub fn rims(brep: &Brep) -> Vec<Rim> {
    let mut out: Vec<Rim> = Vec::new();
    for f in &brep.faces {
        let straight = f.kind == "cylinder";
        let found = match f.kind.as_str() {
            "cylinder" if f.concave == Some(false) && f.axis.is_some_and(is_upright) => {
                f.origin.zip(f.radius)
            }
            "cone" | "torus" => widest(f),
            _ => None,
        };
        let Some((c, r)) = found else {
            continue;
        };
        let (points, arcs) = (Vec::new(), Vec::new());
        let mut one = Rim { c, r, points, arcs };
        if straight {
            one.add(f);
        } else {
            one.add_at_height(f);
        }
        let same = |x: &&mut Rim| {
            (x.c[0] - c[0]).hypot(x.c[1] - c[1]) < SAME_RIM && (x.r - r).abs() < SAME_RIM
        };
        if let Some(rim) = out.iter_mut().find(same) {
            rim.points.append(&mut one.points);
            rim.arcs.append(&mut one.arcs);
        } else {
            out.push(one);
        }
    }
    out
}

/// The sides of the part (0 to 3: +X, +Y, -X, -Y) that a round side of it reaches, also over a notch
/// or a slot in it, where the full diameter is the size of the part however it is turned
/// (CamCraftLabs#1357): two arcs of the round lie opposite each other, and on the other side the part
/// ends at the round too, not past it and not short of it. So the open end of a fork ends at its tips,
/// and a slot opposite a flat at its edges. A flat cut on the round is no slot: there the part is
/// smaller. `lo` and `hi` hold the points of the part. With each side: whether it lies in a gap, where
/// the round itself is not there.
pub fn reached(brep: &Brep, rim: &Rim, (lo, hi): (V, V)) -> Vec<(usize, bool)> {
    let mut round: Vec<f64> = rim.points.iter().map(|v| rim.angle(v)).collect();
    round.sort_by(f64::total_cmp);
    let first = round.first().map(|a| a + TAU);
    round.extend(first);
    let whole = rim.has_diameter();
    let there = |side: usize| {
        let d = side as f64 * FRAC_PI_2;
        rim.arcs.iter().any(|a| a[0] <= d && d <= a[1])
    };
    let reach = |side: &usize| {
        let (k, d) = (side % 2, *side as f64 * FRAC_PI_2);
        if there(*side) {
            return true;
        }
        let past = if *side < 2 {
            rim.c[k] - rim.r - lo[k]
        } else {
            hi[k] - rim.c[k] - rim.r
        };
        if !whole || past > SAME_RIM {
            return false;
        }
        let holds = |w: &&[f64], a: f64| (a - w[0]).rem_euclid(TAU) <= w[1] - w[0];
        let Some(w) = round.windows(2).find(|w| holds(w, d)) else {
            return false;
        };
        // All of the round lies behind a flat cut on it, but on both sides of the wall of a slot.
        let flat = |f: &&Face| {
            f.kind == "plane"
                && f.normal[0].hypot(f.normal[1]) > 1e-6
                && holds(&w, f.normal[1].atan2(f.normal[0]))
                && f.origin.is_some_and(|o| {
                    let behind = |v: &V| dot(sub(*v, o), f.normal) <= 1e-3;
                    rim.points.iter().all(behind)
                })
        };
        w[1] - w[0] <= FRAC_PI_2 + 1e-6 && !brep.faces.iter().any(|f| flat(&f))
    };
    let both = |side: &usize| there(*side) || (reach(side) && reach(&((side + 2) % 4)));
    let sides = (0..4).filter(both);
    sides.map(|side| (side, !there(side))).collect()
}
