//! One skin of a bent sheet, piece by piece in the flat (CamCraftLabs#1296, split from unroll.rs): how
//! each flat leg and each bend starts where the one before it ends, until no more is reached.
//! Provenance: our own geometry. The bend allowance is plain arc length, angle x (R + k x t).

use super::creases;
use super::unroll::ON;
use crate::brep::{Brep, Face};
use crate::geom::{V, add, cross, dot, len, scale, sub, unit};
use crate::sheet::{Sheet, cylinder, neighbours, off_axis, sweep, wall_pieces};
use crate::sheet_flat::bend_at;
use std::f64::consts::{PI, TAU};

/// A piece of the skin laid flat: a point `p` of it lies at `f`, and the directions `a` (along the
/// bends that lead here) and `d` (away from them) lie along `a2` and `d2`.
#[derive(Clone, Copy)]
pub(super) struct Laid {
    pub p: V,
    pub a: V,
    pub d: V,
    pub f: [f64; 2],
    pub a2: [f64; 2],
    pub d2: [f64; 2],
    pub round: Option<Roll>,
}

/// One skin laid flat: its pieces, each with its faces, and the pairs of pieces that run on into
/// each other.
pub(super) struct Laying {
    pub pieces: Vec<(Laid, Vec<usize>)>,
    pub joined: Vec<(usize, usize)>,
}

/// A bend that starts at the point `p` of its [`Laid`].
#[derive(Clone, Copy)]
pub(super) struct Roll {
    /// On the axis, beside `p`.
    centre: V,
    /// From the axis to `p`.
    out: V,
    /// The radius of the skin that is unrolled.
    radius: f64,
    /// The radius at which the length is counted.
    neutral: f64,
}

impl Laid {
    /// The angle from the start of the bend to `q`.
    fn turn(&self, r: &Roll, q: V) -> f64 {
        let v = sub(q, r.centre);
        let turn = dot(v, self.d).atan2(dot(v, r.out));
        if turn < -0.02 { turn + TAU } else { turn }
    }

    /// Where the point `q` of this piece lies in the flat.
    pub fn flat(&self, q: V) -> [f64; 2] {
        let v = sub(q, self.p);
        let along = dot(v, self.a);
        let away = match &self.round {
            Some(r) => self.turn(r, q) * r.neutral,
            None => dot(v, self.d),
        };
        [0, 1].map(|i| self.f[i] + self.a2[i] * along + self.d2[i] * away)
    }

    /// The direction in which the skin runs at the point `q`.
    fn heading(&self, q: V) -> V {
        match &self.round {
            Some(r) => {
                let (s, c) = self.turn(r, q).sin_cos();
                add(scale(r.out, -s), scale(self.d, c))
            }
            None => self.d,
        }
    }
}

/// The inside of a hem that is square outside: a hollow half round between two legs of the sheet that
/// look at each other. A kernel may split the round into several faces.
fn is_hem(brep: &Brep, sh: &Sheet, f: &Face) -> bool {
    let Some((_, a, r, true)) = cylinder(f) else {
        return false;
    };
    let pieces = round_pieces(brep, f);
    let legs = neighbours(brep, &pieces).into_iter();
    let legs = legs.filter(|i| sh.skins.contains(i));
    let legs = legs.filter_map(|i| brep.faces.get(i));
    let legs: Vec<V> = legs
        .filter(|g| touches(f, g))
        .map(|g| unit(g.normal))
        .collect();
    let faced = legs
        .iter()
        .any(|n| legs.iter().any(|m| dot(*n, *m) < -0.999));
    let pieces = pieces.iter().filter_map(|&i| brep.faces.get(i));
    let turn: f64 = pieces.map(|p| sweep(brep, p, a, r)).sum();
    faced && turn > 0.9 * PI
}

/// The inside radius of the bend whose round face is `f`: 0 for the outside of a sharp bend.
pub(super) fn inside(brep: &Brep, sh: &Sheet, f: &Face) -> Option<f64> {
    let sharp = || sh.sharp.iter().flat_map(|b| &b.outside);
    let round = |o: &Vec<usize>| o.as_slice() == [f.id];
    let bend = bend_at(brep, sh, f).map(|b| b.radius);
    bend.or_else(|| sharp().any(round).then_some(0.0))
        .or_else(|| f.radius.filter(|_| is_hem(brep, sh, f)))
}

/// The bend cylinder `f` as a roll: a point on the axis, the axis, the radius and the neutral one.
fn roll(brep: &Brep, sh: &Sheet, f: &Face, k: f64) -> Option<(V, V, f64, f64)> {
    let inside = inside(brep, sh, f)?;
    let (o, a, r, _) = cylinder(f)?;
    Some((o, a, r, inside + k * sh.thickness))
}

/// The bend face `f` and the faces of the same cylinder joined to it.
pub(super) fn round_pieces(brep: &Brep, f: &Face) -> Vec<usize> {
    let Some((o, a, r, hollow)) = cylinder(f) else {
        return vec![f.id];
    };
    let same = |g: &Face| {
        cylinder(g).is_some_and(|(o2, a2, r2, h2)| {
            h2 == hollow
                && dot(a, a2).abs() > 0.999
                && (r - r2).abs() < ON
                && off_axis(o2, o, a) < ON
        })
    };
    let mut out = vec![f.id];
    loop {
        let next = neighbours(brep, &out).into_iter();
        let more: Vec<usize> = next
            .filter(|&i| brep.faces.get(i).is_some_and(same))
            .collect();
        if more.is_empty() {
            return out;
        }
        out.extend(more);
    }
}

/// The mesh corners of these faces.
fn corners<'a>(brep: &'a Brep, faces: &'a [usize]) -> impl Iterator<Item = &'a V> {
    let faces = faces.iter().filter_map(|&i| brep.faces.get(i));
    faces.flat_map(|f| f.vertices.iter())
}

/// A strip with no flat leg starts at an end of one of its bends (its pieces are `faces`): at the
/// corner behind the widest open angle round the axis.
pub(super) fn from_roll(brep: &Brep, sh: &Sheet, k: f64, faces: &[usize]) -> Option<Laid> {
    let (o, a, radius, neutral) = roll(brep, sh, brep.faces.get(*faces.first()?)?, k)?;
    let from_axis = |p: V| sub(p, add(o, scale(a, dot(sub(p, o), a))));
    let x = unit(from_axis(*corners(brep, faces).next()?));
    let y = cross(a, x);
    let angle = |p: V| dot(sub(p, o), y).atan2(dot(sub(p, o), x));
    let mut round: Vec<(f64, V)> = corners(brep, faces).map(|p| (angle(*p), *p)).collect();
    round.sort_by(|p, q| p.0.total_cmp(&q.0));
    let last = round.last()?.0 - TAU;
    let before = std::iter::once(last).chain(round.iter().map(|p| p.0));
    let gaps = round.iter().zip(before).map(|(p, b)| (p.0 - b, p.1));
    let (_, p) = gaps.max_by(|p, q| p.0.total_cmp(&q.0))?;
    let out = unit(from_axis(p));
    Some(Laid {
        p,
        a,
        d: cross(a, out),
        f: [0.0, 0.0],
        a2: [1.0, 0.0],
        d2: [0.0, 1.0],
        round: Some(Roll {
            centre: sub(p, from_axis(p)),
            out,
            radius,
            neutral,
        }),
    })
}

/// The flat plane face `g` that starts where the bend `from` ends.
fn to_plane(from: &Laid, g: &Face) -> Option<Laid> {
    let r = from.round.as_ref()?;
    let (n, o) = (unit(g.normal), g.origin?);
    let gap = dot(sub(r.centre, o), n);
    if dot(n, from.a).abs() > 1e-3 || (gap.abs() - r.radius).abs() > ON {
        return None;
    }
    let p = sub(r.centre, scale(n, gap));
    Some(Laid {
        p,
        d: from.heading(p),
        f: from.flat(p),
        round: None,
        ..*from
    })
}

/// The bend face `g` (its pieces are `faces`) that starts where `from` ends; `behind` are the
/// pieces of `from`.
fn to_roll(
    (brep, sh, k): (&Brep, &Sheet, f64),
    (from, behind): (&Laid, &[usize]),
    g: &Face,
    faces: &[usize],
) -> Option<Laid> {
    let (o, axis, radius, neutral) = roll(brep, sh, g, k)?;
    let centre = |p: V| add(o, scale(axis, dot(sub(p, o), axis)));
    if let Some(r) = &from.round {
        // From one bend straight into the next: the two cylinders touch on a line.
        let v = sub(centre(r.centre), r.centre);
        let side = [1.0, -1.0].map(|s| add(r.centre, scale(unit(v), s * r.radius)));
        let c = centre(r.centre);
        let p = side
            .into_iter()
            .find(|p| (len(sub(*p, c)) - radius).abs() < ON)?;
        if dot(axis, from.a).abs() < 0.999 || len(v) < ON {
            return None;
        }
        let out = unit(sub(p, c));
        let round = Some(Roll {
            centre: c,
            out,
            radius,
            neutral,
        });
        // At the far end of `from` the skin runs on, and at its start the next bend lies behind it.
        let end = corners(brep, behind).map(|q| from.turn(r, *q));
        let back = from.turn(r, p) < end.fold(0.0, f64::max) / 2.0;
        let way = if back { -1.0 } else { 1.0 };
        return Some(Laid {
            p,
            d: scale(from.heading(p), way),
            f: from.flat(p),
            d2: from.d2.map(|x| x * way),
            round,
            ..*from
        });
    }
    // The line where the flat leg touches the cylinder. The skin runs from it to the side where
    // the bend's own points are.
    let n = unit(cross(from.a, from.d));
    let gap = dot(sub(o, from.p), n);
    if dot(n, axis).abs() > 1e-3 || (gap.abs() - radius).abs() > ON {
        return None;
    }
    let p = sub(o, scale(n, gap));
    let d = unit(cross(n, axis));
    let lean: f64 = corners(brep, faces).map(|q| dot(sub(*q, p), d)).sum();
    let d = if lean < 0.0 { scale(d, -1.0) } else { d };
    let f = from.flat(p);
    let toward = |v: V| {
        let q = from.flat(add(p, v));
        [q[0] - f[0], q[1] - f[1]]
    };
    Some(Laid {
        p,
        a: axis,
        d,
        f,
        a2: toward(axis),
        d2: toward(d),
        round: Some(Roll {
            centre: o,
            out: unit(sub(p, o)),
            radius,
            neutral,
        }),
    })
}

/// Whether the flat face `g` runs on from the bend face `f` without an edge.
pub(super) fn touches(f: &Face, g: &Face) -> bool {
    let (Some((o, a, r, _)), Some(p)) = (cylinder(f), g.origin) else {
        return false;
    };
    let n = unit(g.normal);
    g.kind == "plane" && dot(n, a).abs() < 1e-3 && (dot(sub(o, p), n).abs() - r).abs() < ON
}

/// The flat leg `first`, where the unrolling starts.
pub(super) fn from_leg(first: &Face) -> Option<Laid> {
    let n = unit(first.normal);
    let edge = if n[0].abs() < 0.9 {
        [1.0, 0.0, 0.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    let a = unit(cross(n, edge));
    Some(Laid {
        p: first.origin?,
        a,
        d: cross(n, a),
        f: [0.0, 0.0],
        a2: [1.0, 0.0],
        d2: [0.0, 1.0],
        round: None,
    })
}

/// The skin laid flat from `start` on. None when it comes back to a face somewhere else than where
/// that face lies: a ring, or walls that meet round a corner.
pub(super) fn lay(part: (&Brep, &Sheet, f64), start: (Laid, Vec<usize>)) -> Option<Laying> {
    let (brep, sh, _) = part;
    let mut out = Laying {
        pieces: vec![start],
        joined: Vec::new(),
    };
    let mut at = 0;
    while let Some((from, faces)) = out.pieces.get(at).cloned() {
        at += 1;
        for g in neighbours(brep, &faces) {
            let Some(g) = brep.faces.get(g) else {
                continue;
            };
            let (next, pieces) = if inside(brep, sh, g).is_some() {
                let pieces = round_pieces(brep, g);
                (to_roll(part, (&from, &faces), g, &pieces), pieces)
            } else if g.kind == "plane" {
                let next = to_plane(&from, g).or_else(|| creases::over(part, (&from, &faces), g));
                (next, wall_pieces(brep, g))
            } else {
                continue;
            };
            let Some(next) = next else {
                continue;
            };
            let Some(i) = out.pieces.iter().position(|(_, p)| p.contains(&g.id)) else {
                out.joined.push((at - 1, out.pieces.len()));
                out.pieces.push((next, pieces));
                continue;
            };
            out.joined.push((at - 1, i));
            // Reached a second time: round a window in the sheet the face lies where it lay, and
            // round a ring it lies one turn further on.
            let old = &out.pieces[i].0;
            let moved = |q: &V| {
                let (x, y) = (old.flat(*q), next.flat(*q));
                (x[0] - y[0]).hypot(x[1] - y[1])
            };
            if g.vertices.iter().map(moved).fold(0.0, f64::max) > sh.thickness {
                return None;
            }
        }
    }
    Some(out)
}
