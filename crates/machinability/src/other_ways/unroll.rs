//! One skin of a bent sheet laid flat (CamCraftLabs#1296): each flat leg keeps its size, and each
//! bend counts as its angle times the radius of the neutral axis. A skin that comes back to its
//! start is a frame or a tube: no flat piece can be bent to it without a joined seam.
//! Provenance: our own geometry. The bend allowance is plain arc length, angle x (R + k x t).

use crate::brep::{Brep, Face};
use crate::checks::waste::{hull, rect_sides};
use crate::geom::{V, add, cross, dot, len, scale, sub, unit};
use crate::sheet::{Sheet, cylinder, neighbours, off_axis, wall_pieces};
use crate::sheet_flat::bend_at;
use std::f64::consts::{PI, TAU};

/// Two surfaces touch within this, in mm.
const ON: f64 = 0.02;
/// The unrolled skin is at least this share of the whole surface, or a leg was missed: one of the
/// two skins of a sheet is nearly half of it. Our own number.
const SKIN: f64 = 0.35;

/// What the skin of a bent sheet is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Skin {
    /// It comes back to its start: a frame or a tube.
    Closed,
    /// Bends only, with no flat leg between them.
    Curved,
    /// The flat piece: thickness, width and length in mm.
    Flat([f64; 3]),
    /// The unrolling does not reach the whole sheet.
    Unclear,
}

/// A piece of the skin laid flat: a point `p` of it lies at `f`, and the directions `a` (along the
/// bends that lead here) and `d` (away from them) lie along `a2` and `d2`.
#[derive(Clone, Copy)]
struct Laid {
    p: V,
    a: V,
    d: V,
    f: [f64; 2],
    a2: [f64; 2],
    d2: [f64; 2],
    round: Option<Roll>,
}

/// A bend that starts at the point `p` of its [`Laid`].
#[derive(Clone, Copy)]
struct Roll {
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
    fn flat(&self, q: V) -> [f64; 2] {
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

/// The bend cylinder `f` as a roll: a point on the axis, the axis, the radius and the neutral one.
fn roll(brep: &Brep, sh: &Sheet, f: &Face, k: f64) -> Option<(V, V, f64, f64)> {
    let inside = bend_at(brep, sh, f)?.radius;
    let (o, a, r, _) = cylinder(f)?;
    Some((o, a, r, inside + k * sh.thickness))
}

/// The bend face `f` and the faces of the same cylinder joined to it.
fn round_pieces(brep: &Brep, f: &Face) -> Vec<usize> {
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

/// The bend face `g` (its pieces are `faces`) that starts where `from` ends.
fn to_roll(
    brep: &Brep,
    sh: &Sheet,
    k: f64,
    from: &Laid,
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
        return Some(Laid {
            p,
            d: from.heading(p),
            f: from.flat(p),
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
    let points = faces.iter().filter_map(|&i| brep.faces.get(i));
    let points = points.flat_map(|f| f.vertices.iter());
    let lean: f64 = points.map(|q| dot(sub(*q, p), d)).sum();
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
fn touches(f: &Face, g: &Face) -> bool {
    let (Some((o, a, r, _)), Some(p)) = (cylinder(f), g.origin) else {
        return false;
    };
    let n = unit(g.normal);
    g.kind == "plane" && dot(n, a).abs() < 1e-3 && (dot(sub(o, p), n).abs() - r).abs() < ON
}

/// Whether two bend faces run on into each other: their axes are parallel, and as far apart as the
/// sum or the difference of the radii.
fn rolls_on(f: &Face, g: &Face) -> bool {
    let (Some((o, a, r, _)), Some((o2, a2, r2, _))) = (cylinder(f), cylinder(g)) else {
        return false;
    };
    let far = off_axis(o2, o, a);
    let on = (far - (r + r2)).abs() < ON || (far - (r - r2).abs()).abs() < ON;
    dot(a, a2).abs() > 0.999 && far > ON && on
}

/// Whether the pieces of one round face go nearly all the way round.
fn is_tube(brep: &Brep, pieces: &[usize]) -> bool {
    let faces = || pieces.iter().filter_map(|&i| brep.faces.get(i));
    let Some((_, a, r, _)) = faces().next().and_then(cylinder) else {
        return false;
    };
    let along = faces().flat_map(|f| f.vertices.iter()).map(|q| dot(*q, a));
    let (lo, hi) = along.fold((f64::MAX, f64::MIN), |(x, y), t| (x.min(t), y.max(t)));
    let area: f64 = faces().map(|f| f.area).sum();
    hi > lo && area / (r * (hi - lo)) > 1.9 * PI
}

/// Whether bends with no flat leg between them make a loop, such as an oval ring.
fn is_loop(brep: &Brep, rolls: &[Vec<usize>]) -> bool {
    let first = |p: &[usize]| p.first().and_then(|&i| brep.faces.get(i));
    let next = rolls.iter().map(|p| {
        let near = neighbours(brep, p);
        let on = |q: &Vec<usize>| {
            let ends = first(p).zip(first(q));
            q.iter().any(|i| near.contains(i)) && ends.is_some_and(|(f, g)| rolls_on(f, g))
        };
        (0..rolls.len()).filter(|&j| on(&rolls[j])).collect()
    });
    let next: Vec<Vec<usize>> = next.collect();
    // What is left when every open end is taken off again and again is a loop.
    let mut left = vec![true; rolls.len()];
    loop {
        let ends = |i: usize| next[i].iter().filter(|&&j| left[j]).count() < 2;
        match (0..rolls.len()).find(|&i| left[i] && ends(i)) {
            Some(i) => left[i] = false,
            None => return left.contains(&true),
        }
    }
}

/// One skin of the sheet unrolled, with the neutral axis `k` thicknesses from the inside of each
/// bend, and the least rectangle round it.
pub fn skin(brep: &Brep, sh: &Sheet, k: f64) -> Skin {
    let bent = |f: &Face| bend_at(brep, sh, f).is_some();
    let mut rolls: Vec<Vec<usize>> = Vec::new();
    for f in brep.faces.iter().filter(|f| bent(f)) {
        if !rolls.iter().any(|p| p.contains(&f.id)) {
            rolls.push(round_pieces(brep, f));
        }
    }
    if rolls.iter().any(|p| is_tube(brep, p)) {
        return Skin::Closed;
    }
    let mut legs: Vec<&Face> = Vec::new();
    for p in &rolls {
        let near = neighbours(brep, p);
        let on = |g: &&Face| {
            let mut f = p.iter().filter_map(|&i| brep.faces.get(i));
            f.any(|f| touches(f, g))
        };
        legs.extend(near.iter().filter_map(|&i| brep.faces.get(i)).filter(on));
    }
    let Some(first) = legs.into_iter().max_by(|a, b| a.area.total_cmp(&b.area)) else {
        let closed = is_loop(brep, &rolls);
        return if closed { Skin::Closed } else { Skin::Curved };
    };
    let Some(origin) = first.origin else {
        return Skin::Unclear;
    };
    let n = unit(first.normal);
    let edge = if n[0].abs() < 0.9 {
        [1.0, 0.0, 0.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    let a = unit(cross(n, edge));
    let start = Laid {
        p: origin,
        a,
        d: cross(n, a),
        f: [0.0, 0.0],
        a2: [1.0, 0.0],
        d2: [0.0, 1.0],
        round: None,
    };
    let mut done = vec![(start, wall_pieces(brep, first))];
    let mut points: Vec<(f64, f64)> = Vec::new();
    let (mut area, mut at) = (0.0, 0);
    while let Some((from, faces)) = done.get(at).cloned() {
        at += 1;
        for f in faces.iter().filter_map(|&i| brep.faces.get(i)) {
            area += f.area;
            let flat = f.vertices.iter().map(|q| from.flat(*q));
            points.extend(flat.map(|q| (q[0], q[1])));
        }
        for g in neighbours(brep, &faces) {
            let Some(g) = brep.faces.get(g) else {
                continue;
            };
            let (next, pieces) = if bent(g) {
                let pieces = round_pieces(brep, g);
                (to_roll(brep, sh, k, &from, g, &pieces), pieces)
            } else if g.kind == "plane" {
                (to_plane(&from, g), wall_pieces(brep, g))
            } else {
                continue;
            };
            let Some(next) = next else {
                continue;
            };
            let Some((old, _)) = done.iter().find(|(_, p)| p.contains(&g.id)) else {
                done.push((next, pieces));
                continue;
            };
            // Reached a second time: round a window in the sheet the face lies where it lay, and
            // round a ring it lies one turn further on.
            let moved = |q: &V| {
                let (x, y) = (old.flat(*q), next.flat(*q));
                (x[0] - y[0]).hypot(x[1] - y[1])
            };
            if g.vertices.iter().map(moved).fold(0.0, f64::max) > sh.thickness {
                return Skin::Closed;
            }
        }
    }
    let total: f64 = brep.faces.iter().map(|f| f.area).sum();
    match rect_sides(&hull(&points)) {
        Some([w, l]) if area >= SKIN * total => Skin::Flat([sh.thickness, w, l]),
        _ => Skin::Unclear,
    }
}
