//! The cylinders and cones behind the flat triangles of a mesh, and the wall steps that are only
//! there on the flats (CamCraftLabs#1060). A ray near the edge of a flat meets the flat beside the
//! opposite one, so a taper of a small tube reads a little steeper than it is. The points of a mesh
//! are on the true surface, so they give the cylinder or cone, and the wall between two of those has
//! no such error.
//! Provenance: our own geometry; the ray test is machinability's.

use crate::refine::{ONE_WALL, Step, tolerance};
use crate::sample::{Field, WALL_OPPOSITE, dist};
use machinability::brep::{Brep, Face};
use machinability::geom::{Mesh, V, add, cross, dot, len, scale, sub, unit};
use std::collections::BTreeMap;

/// The points of a face are on its cylinder or cone within this many mm (the rounding of a file).
const ON_ROUND_MM: f64 = 1e-3;
/// A closer look at a step takes this many points to each side of it (our own choice).
const LOOK_POINTS: i32 = 40;
/// The closer look reaches this many times the shortest permitted length of the step.
const LOOK_REACH: f64 = 2.0;
/// The surface of the closer look is looked for within this many mm of the true one.
const LIFT_MM: f64 = 0.1;
/// The flats change a wall by at most this (mm, as for the copies of a step in `copies`). When the
/// true wall is off by more, its ray met something else, next to an edge: it is another wall.
const FLATS_MM: f64 = 0.1;
/// A step has to be shorter than permitted by more than this share (rounding only, no tolerance).
const HAIR: f64 = 1e-5;

/// A cylinder or cone: at the height `h` over `at`, along `axis`, its radius is `r0 + slope * h`.
#[derive(Clone, Copy)]
struct Round {
    at: V,
    axis: V,
    r0: f64,
    slope: f64,
}

impl Round {
    /// The surface about this line through all the points of the face, if there is one.
    fn about((at, axis): (V, V), points: &[V]) -> Option<Round> {
        let polar = |p: &V| {
            let v = sub(*p, at);
            let h = dot(v, axis);
            (h, len(sub(v, scale(axis, h))))
        };
        let by_height = |a: &&V, b: &&V| polar(a).0.total_cmp(&polar(b).0);
        let (h0, low) = polar(points.iter().min_by(by_height)?);
        let (h1, high) = polar(points.iter().max_by(by_height)?);
        let slope = if h1 - h0 > ON_ROUND_MM {
            (high - low) / (h1 - h0)
        } else {
            return None;
        };
        let r0 = low - slope * h0;
        let on = |p: &V| {
            let (h, r) = polar(p);
            (r0 + slope * h - r).abs() <= ON_ROUND_MM
        };
        points.iter().all(on).then_some(Round {
            at,
            axis,
            r0,
            slope,
        })
    }

    /// The direction away from the axis at `p`, and how far the surface is from `p` that way.
    fn gap(&self, p: V) -> Option<(V, f64)> {
        let v = sub(p, self.at);
        let h = dot(v, self.axis);
        let across = sub(v, scale(self.axis, h));
        let r = len(across);
        (r > ON_ROUND_MM).then(|| (scale(across, 1.0 / r), self.r0 + self.slope * h - r))
    }

    /// The normal of the surface, away from the axis, where that direction is `away`.
    fn normal(&self, away: V) -> V {
        unit(sub(away, scale(self.axis, self.slope)))
    }

    /// The point `p` moved by `h` along the axis, on the surface, and turned about it by `turn`.
    fn moved(&self, p: V, h: f64, turn: f64) -> Option<V> {
        let (away, gap) = self.gap(p)?;
        let v = sub(p, self.at);
        let height = dot(v, self.axis) + h;
        let r = dot(v, away) + gap + self.slope * h;
        let (sin, cos) = turn.sin_cos();
        let out = add(scale(away, cos), scale(cross(self.axis, away), sin));
        let foot = add(self.at, scale(self.axis, height));
        Some(add(foot, scale(out, r)))
    }

    /// How far `q` is from `p` along the axis, and around it.
    fn between(&self, p: V, q: V) -> Option<(f64, f64)> {
        let (a, b) = (self.gap(p)?.0, self.gap(q)?.0);
        let turn = f64::atan2(dot(cross(a, b), self.axis), dot(a, b));
        Some((dot(sub(q, p), self.axis), turn))
    }
}

/// The axis of a face from its own triangles: across the change of the normals, through the point
/// as far from both ends of every chord that lies across it.
fn own_axis(face: &Face) -> Option<(V, V)> {
    let corner = |t: &[usize; 3], k: usize| face.vertices.get(t[k]).copied();
    let normal = |t: &[usize; 3]| {
        let (a, b, c) = (corner(t, 0)?, corner(t, 1)?, corner(t, 2)?);
        let n = cross(sub(b, a), sub(c, a));
        (len(n) > 1e-12).then(|| unit(n))
    };
    let normals: Vec<V> = face.triangles.iter().filter_map(normal).collect();
    let first = *normals.first()?;
    let far = |n: &&V, m: &&V| dist(**n, first).total_cmp(&dist(**m, first));
    let one = sub(*normals.iter().max_by(far)?, first);
    let sides = normals.iter().map(|n| cross(one, sub(*n, first)));
    let side = sides.max_by(|a, b| len(*a).total_cmp(&len(*b)))?;
    // The normals of a cylinder and of a cone end on a circle about the axis.
    if len(side) < 1e-6 {
        return None;
    }
    let axis = unit(side);
    let e1 = unit(cross(
        axis,
        if axis[0].abs() < 0.9 {
            [1.0, 0.0, 0.0]
        } else {
            [0.0, 1.0, 0.0]
        },
    ));
    let e2 = cross(axis, e1);
    let start = *face.vertices.first()?;
    let (mut m, mut b) = ([0.0; 3], [0.0; 2]);
    for t in &face.triangles {
        for k in 0..3 {
            let (p, q) = (corner(t, k)?, corner(t, (k + 1) % 3)?);
            let chord = sub(q, p);
            if dot(chord, axis).abs() > 1e-6 * len(chord) {
                continue;
            }
            let (x, y) = (dot(chord, e1), dot(chord, e2));
            let to = dot(chord, sub(scale(add(p, q), 0.5), start));
            m = [m[0] + x * x, m[1] + x * y, m[2] + y * y];
            b = [b[0] + x * to, b[1] + y * to];
        }
    }
    let det = m[0] * m[2] - m[1] * m[1];
    if det <= 1e-9 * (m[0] + m[2]).powi(2) {
        return None;
    }
    let u = (m[2] * b[0] - m[1] * b[1]) / det;
    let v = (m[0] * b[1] - m[1] * b[0]) / det;
    Some((add(start, add(scale(e1, u), scale(e2, v))), axis))
}

/// A place on the true surface, its outward normal there, and the wall under it.
struct Spot {
    p: V,
    n: V,
    wall: f64,
    /// A cylinder or cone is on one of the sides of the wall.
    round: bool,
}

/// The cylinders and cones of a part, by the id of their face.
pub(crate) struct Rounds<'a> {
    mesh: &'a Mesh,
    faces: BTreeMap<usize, Round>,
}

impl<'a> Rounds<'a> {
    /// A face whose axis is not found, or whose points are not on one cylinder or cone, is left
    /// out: its walls keep the measure on the mesh.
    pub(crate) fn of(brep: &Brep, mesh: &'a Mesh) -> Rounds<'a> {
        let given = |f: &Face| Some((f.origin?, unit(f.axis?)));
        let lines: Vec<(V, V)> = brep.faces.iter().filter_map(given).collect();
        let round = |f: &Face| {
            let own = given(f).into_iter().chain(own_axis(f));
            let mut all = own.chain(lines.iter().copied());
            all.find_map(|line| Round::about(line, &f.vertices))
        };
        let turned = |f: &&Face| matches!(f.kind.as_str(), "cylinder" | "cone");
        let faces = brep.faces.iter().filter(turned);
        Rounds {
            mesh,
            faces: faces.filter_map(|f| Some((f.id, round(f)?))).collect(),
        }
    }

    /// The true place of the point `p` of the mesh, on the face `face` with the normal `n`, and
    /// the wall from there. None when the ray meets no surface that faces back at it.
    fn spot(&self, p: V, n: V, face: usize) -> Option<Spot> {
        let (mut at, mut out) = (p, n);
        let own = self.faces.get(&face);
        if let Some(r) = own {
            let (away, gap) = r.gap(p)?;
            at = add(p, scale(away, gap));
            out = scale(r.normal(away), dot(n, away).signum());
        }
        let inward = scale(out, -1.0);
        let start = add(p, scale(inward, 1e-3));
        let (t, k) = self.mesh.hit(start, inward)?;
        let tri = self.mesh.tris.get(k)?;
        if dot(out, tri.n) > WALL_OPPOSITE {
            return None;
        }
        let mut wall = t + 1e-3 + dot(sub(at, p), out);
        let other = self.faces.get(&tri.face);
        if let Some(r) = other {
            let (away, gap) = r.gap(add(start, scale(inward, t)))?;
            let m = r.normal(away);
            wall += gap * dot(away, m) / dot(inward, m);
        }
        let round = own.is_some() || other.is_some();
        Some(Spot {
            p: at,
            n: out,
            wall,
            round,
        })
    }

    /// The steps that are there on the true surfaces too: between the two samples, or in a closer
    /// look near them. A step between flat or freeform faces, or one that can't be measured here,
    /// is kept as it is.
    pub(crate) fn real(&self, field: &Field, steps: Vec<Step>, taper: f64, top: f64) -> Vec<Step> {
        let real = |s: &Step| self.is_real(field, s, taper, top).unwrap_or(true);
        steps.into_iter().filter(real).collect()
    }

    fn is_real(&self, field: &Field, step: &Step, taper: f64, top: f64) -> Option<bool> {
        let [i, j] = [step.0, step.1].map(|k| &field.samples[k]);
        let a = self.spot(i.p, i.n, i.face)?;
        let b = self.spot(j.p, j.n, j.face)?;
        let same = |s: &Spot, k: usize| Some((s.wall - field.wall(k)?).abs() <= FLATS_MM);
        if !same(&a, step.0)? || !same(&b, step.1)? {
            return None;
        }
        if !(a.round || b.round) || steep(&a, &b, taper) {
            return Some(true);
        }
        let reach = LOOK_REACH * taper * step.2;
        let from = self.faces.get(&i.face);
        let paths: Vec<Vec<V>> = match from {
            Some(r) => {
                let (h, turn) = r.between(a.p, b.p)?;
                let k = 1.0 / step.3.max(1e-9);
                let ways = [(1.0, 0.0), (h * k, turn * k)];
                let path = |(h, turn): (f64, f64)| {
                    places(reach).filter_map(move |s| r.moved(a.p, s * h, s * turn))
                };
                ways.into_iter().map(|w| path(w).collect()).collect()
            }
            None => {
                let axes = [i, j].map(|sm| self.opposite(sm.p, sm.n));
                let ways = axes.into_iter().flatten().chain([sub(b.p, a.p)]);
                let flat = ways.map(|w| sub(w, scale(a.n, dot(w, a.n))));
                let flat = flat.filter(|w| len(*w) > 1e-6).map(unit);
                let path = |w: V| places(reach).map(|s| add(a.p, scale(w, s))).collect();
                flat.map(path).collect()
            }
        };
        // The other sample can be beyond a shoulder, on a surface farther up or down: the look goes
        // along the same line there too.
        let to = self.faces.get(&j.face);
        let beyond = |p: V| {
            let q = onto(to, &b, p).filter(|_| i.face != j.face)?;
            self.near(q, to, b.n)
        };
        let any = paths.into_iter().any(|path| {
            let here = path.iter().filter_map(|&p| self.near(p, from, a.n));
            let there = path.iter().filter_map(|&p| beyond(p));
            let spots: Vec<Spot> = here.chain(there).filter(|s| s.wall <= top).collect();
            (0..spots.len()).any(|x| {
                spots[x + 1..]
                    .iter()
                    .any(|o| one_wall(&spots[x], o) && steep(&spots[x], o, taper))
            })
        });
        Some(any)
    }

    /// The axis of the cylinder or cone on the other side of the wall under `p`.
    fn opposite(&self, p: V, n: V) -> Option<V> {
        let (_, k) = self.mesh.hit(add(p, scale(n, -1e-3)), scale(n, -1.0))?;
        Some(self.faces.get(&self.mesh.tris.get(k)?.face)?.axis)
    }

    /// The spot on the surface at `p`, a place on `round` or on a plane with the normal `flat`.
    fn near(&self, p: V, round: Option<&Round>, flat: V) -> Option<Spot> {
        let out = match round {
            Some(r) => {
                let n = r.normal(r.gap(p)?.0);
                // A hole and a shaft differ in the side that the material is on.
                let side = |s: f64| self.surface(p, scale(n, s));
                return side(1.0).or_else(|| side(-1.0));
            }
            None => flat,
        };
        self.surface(p, out)
    }

    fn surface(&self, p: V, out: V) -> Option<Spot> {
        let inward = scale(out, -1.0);
        let from = add(p, scale(out, LIFT_MM));
        let (t, k) = self.mesh.hit(from, inward)?;
        let tri = self.mesh.tris.get(k)?;
        if t > 2.0 * LIFT_MM || dot(tri.n, out) < ONE_WALL {
            return None;
        }
        self.spot(add(from, scale(inward, t)), tri.n, tri.face)
    }
}

/// The place over or under `p` on the cylinder or cone `round`, or else on the plane of `spot`.
fn onto(round: Option<&Round>, spot: &Spot, p: V) -> Option<V> {
    let (way, gap) = match round {
        Some(r) => r.gap(p)?,
        None => (spot.n, dot(sub(spot.p, p), spot.n)),
    };
    Some(add(p, scale(way, gap)))
}

/// The places of a closer look, up to `reach` mm to each side.
fn places(reach: f64) -> impl Iterator<Item = f64> {
    (-LOOK_POINTS..=LOOK_POINTS).map(move |k| reach * f64::from(k) / f64::from(LOOK_POINTS))
}

/// True when the wall changes between the two spots, and faster than `taper` permits. Both are on one
/// wall: the samples of a step are, by the normals of their flats.
fn steep(a: &Spot, b: &Spot, taper: f64) -> bool {
    let change = (a.wall - b.wall).abs();
    change > tolerance(a.wall.min(b.wall)) && dist(a.p, b.p) < taper * change * (1.0 - HAIR)
}

fn one_wall(a: &Spot, b: &Spot) -> bool {
    dot(a.n, b.n) >= ONE_WALL
}
