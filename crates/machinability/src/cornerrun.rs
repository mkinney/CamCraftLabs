//! What a round tool leaves at an inside corner when the walls beside it are short: bends that follow
//! each other with only small flats between them are one corner for the tool (review of
//! CamCraftLabs#1635). From the bend the walls are followed both ways. In a run of inside corners the
//! room for the middle of the tool is convex, and the place in it that is nearest to the bend touches
//! at most two walls. So what is left there is the most that any two walls of the run make it leave.
//! Provenance: our own plane geometry, as in cornergeo.rs.

use crate::brep::{Brep, Edge, edge_dir};
use crate::cornergeo::{self, Wall};
use crate::cornerpath::{P, Path, TINY, both, dot2, plus};
use crate::geom::{V, cross, dot, sub};

/// The most that two walls may turn from one to the other and still hold the tool off one corner, in
/// degrees; the walls of a slot do not close it.
const HELD: f64 = 170.0;
/// From this turn on, that of a corner of 60 degrees, what is left counts as at this turn: it is
/// divided by what a corner of the wider turn leaves more. So a round that the tool fits into is no
/// corner when it is drawn in flats: with bends of t the flats lie up to R (1 - cos(t/2)) inside the
/// round, and two walls at 120 degrees leave just that, less than the R (1/cos(t/2) - 1) of one bend
/// alone. Our own number (docs/decisions/1635-corners.md).
const WIDE: f64 = 120.0;
/// Two edges run the same way from this cosine on (as in corners.rs).
const ALONG: f64 = 0.9999;
/// A bend to the outside of more than this ends the run, in radians.
const OUTSIDE: f64 = 1e-3;

/// What the tool leaves at a bend, together with the walls that follow.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Left {
    /// The distance in mm from the bend to the tool, for walls that turn by more than [`WIDE`] as if
    /// they turned by that.
    pub most: f64,
    /// The faces of the two walls that hold the tool off the furthest.
    pub faces: [usize; 2],
    /// The turn between them, in degrees.
    pub turn: f64,
    /// The share of what the tool would leave between them with no flats: 1 when there are none,
    /// about 0 for a round that the tool fits into.
    pub share: f64,
}

/// A wall that the tool may touch, and between which turns of its normal it may, in radians from the
/// wall beside the bend.
#[derive(Debug, Clone, Copy)]
struct Touch {
    face: usize,
    path: Path,
    from: f64,
    to: f64,
}

impl Touch {
    /// How far the walls turn up to this one, which the tool touches at `turn`.
    fn run(&self, turn: f64) -> f64 {
        match self.path {
            Path::Circle { way, .. } if way > 0.0 => self.to,
            _ => turn,
        }
    }
}

/// The walls on one side of the bend.
struct Side {
    /// The normal of the wall beside the bend, and the way along it from the bend.
    normal: P,
    along: P,
    touches: Vec<Touch>,
    /// Where the run ends at an outside corner or at a wall that stands out; no flat wall before it
    /// goes further.
    end: Option<P>,
}

/// The plane across an edge at its middle.
struct Plane {
    origin: V,
    dir: V,
    x: V,
    y: V,
}

impl Plane {
    fn way(&self, v: V) -> P {
        [dot(v, self.x), dot(v, self.y)]
    }

    /// Where the edge goes through the plane, when it stands on it.
    fn meets(&self, e: &Edge) -> Option<P> {
        let (a, b) = (sub(e.a, self.origin), sub(e.b, self.origin));
        let (low, high) = (dot(a, self.dir), dot(b, self.dir));
        let through = low.min(high) <= TINY && low.max(high) >= -TINY;
        (through && dot(edge_dir(e), self.dir).abs() > ALONG).then(|| self.way(a))
    }
}

/// The straight edges of each face.
pub struct Runs<'a> {
    brep: &'a Brep,
    edges: Vec<Vec<usize>>,
}

impl<'a> Runs<'a> {
    pub fn new(brep: &'a Brep) -> Runs<'a> {
        let mut edges = vec![Vec::new(); brep.faces.len()];
        for (i, e) in brep.edges.iter().enumerate() {
            if let ([a, b], true) = (e.faces.as_slice(), e.line) {
                for f in [a, b] {
                    if let Some(list) = edges.get_mut(*f) {
                        list.push(i);
                    }
                }
            }
        }
        Runs { brep, edges }
    }

    /// What a tool of radius `r` leaves at the inside corner `edge` between `walls`.
    pub fn left(&self, edge: usize, walls: &[Wall; 2], r: f64) -> Option<Left> {
        let e = self.brep.edges.get(edge)?;
        let dir = edge_dir(e);
        let x = walls[0].normal;
        let plane = Plane {
            origin: e.mid,
            dir,
            x,
            y: cross(dir, x),
        };
        let normals = walls.map(|w| plane.way(w.normal));
        let bend = cornergeo::turn(walls);
        let a = self.side(edge, 0, &plane, (normals, walls[0].bend), r)?;
        let b = self.side(
            edge,
            1,
            &plane,
            ([normals[1], normals[0]], walls[1].bend),
            r,
        )?;
        let (mut out, mut furthest) = (Left::default(), 0.0);
        let wide = whole(WIDE.to_radians());
        for i in &a.touches {
            for j in &b.touches {
                let Some((most, turn)) = held((&a, i), (&b, j), bend, r) else {
                    continue;
                };
                if most > furthest {
                    (furthest, out.faces) = (most, [i.face, j.face]);
                }
                let all = whole(turn);
                let most = most * (wide / all).min(1.0);
                if most > out.most {
                    (out.most, out.turn) = (most, turn.to_degrees());
                    out.share = most / (r * all.min(wide));
                }
            }
        }
        Some(out)
    }

    /// The walls from the bend at `edge` on, over its face number `k`, as far as a tool that is held
    /// off the bend can touch them. `normals`: that of this wall first; `curve`: how it bends.
    fn side(
        &self,
        mut edge: usize,
        mut k: usize,
        plane: &Plane,
        ([mut normal, other], mut curve): ([P; 2], f64),
        r: f64,
    ) -> Option<Side> {
        // The other wall rises in front of this one, so it looks back along it.
        let way = dot2([-normal[1], normal[0]], other).signum();
        let ahead = |n: P| [-way * n[1], way * n[0]];
        let (mut p, mut turn) = ([0.0; 2], 0.0);
        let mut out = Side {
            normal,
            along: ahead(normal),
            touches: Vec::new(),
            end: None,
        };
        let line = |face: usize, n: P, p: P, turn: f64| Touch {
            face,
            path: Path::Line {
                normal: n,
                at: dot2(n, p) + r,
                along: ahead(n),
            },
            from: turn,
            to: turn,
        };
        let most = HELD.to_radians();
        // No wall comes twice.
        for _ in 0..self.brep.faces.len() {
            let face = *self.brep.edges.get(edge)?.faces.get(k)?;
            let next = self.next(plane, (edge, face), (p, normal, ahead(normal)), curve);
            if curve < 0.0 {
                // It stands out: the tool goes round it, and what follows is behind it.
                let centre = plus(p, 1.0 / curve, normal);
                out.touches.push(Touch {
                    face,
                    path: Path::Circle {
                        centre,
                        radius: r - 1.0 / curve,
                        way: 1.0,
                    },
                    from: -most,
                    to: turn,
                });
                out.end = Some(p);
                return Some(out);
            }
            out.touches.push(line(face, normal, p, turn));
            if curve > 0.0 {
                let to = next.map_or(turn + most, |n| turn + n.swept);
                let radius = 1.0 / curve - r;
                if radius > 0.0 {
                    out.touches.push(Touch {
                        face,
                        path: Path::Circle {
                            centre: plus(p, 1.0 / curve, normal),
                            radius,
                            way: -1.0,
                        },
                        from: turn,
                        to,
                    });
                }
            }
            let Some(n) = next else {
                return Some(out);
            };
            turn += n.swept;
            if n.swept > 0.0 {
                out.touches.push(line(face, n.normal, n.at, turn));
            }
            // Over the corner to the next wall.
            let e = self.brep.edges.get(n.edge)?;
            let over = usize::from(e.faces.first() == Some(&face));
            let Some(wall) = cornergeo::wall(self.brep, e, over) else {
                return Some(out);
            };
            let to = plane.way(wall.normal);
            let step = (-dot2(to, ahead(n.normal))).atan2(dot2(to, n.normal));
            if step < -OUTSIDE {
                // The wall ends here, and the tool may touch the end itself.
                out.touches.push(Touch {
                    face,
                    path: Path::Circle {
                        centre: n.at,
                        radius: r,
                        way: 1.0,
                    },
                    from: -most,
                    to: turn,
                });
                out.end = Some(n.at);
                return Some(out);
            }
            turn += step.max(0.0);
            // A tool that touches a wall on each side of the bend touches them within its width.
            if turn > most || dot2(n.at, n.at).sqrt() > 2.0 * r {
                return Some(out);
            }
            (edge, k, p, normal, curve) = (n.edge, over, n.at, to, wall.bend);
        }
        Some(out)
    }

    /// The next upright edge of the wall `face` from the one at `p` on.
    fn next(
        &self,
        plane: &Plane,
        (edge, face): (usize, usize),
        (p, normal, ahead): (P, P, P),
        curve: f64,
    ) -> Option<Next> {
        let mut best: Option<(f64, Next)> = None;
        for &g in self.edges.get(face)? {
            let Some(at) = self.brep.edges.get(g).and_then(|e| plane.meets(e)) else {
                continue;
            };
            let (far, normal, swept) = if curve == 0.0 {
                (dot2(plus(at, -1.0, p), ahead), normal, 0.0)
            } else {
                let to = plus(plus(p, 1.0 / curve, normal), -1.0, at);
                let to = [to[0] * curve, to[1] * curve];
                let turn = (-dot2(to, ahead)).atan2(dot2(to, normal));
                let turn = turn.rem_euclid(std::f64::consts::TAU);
                (turn / curve.abs(), to, turn)
            };
            if g != edge && far > TINY && best.is_none_or(|(b, _)| far < b) {
                let edge = g;
                best = Some((
                    far,
                    Next {
                        edge,
                        at,
                        normal,
                        swept,
                    },
                ));
            }
        }
        best.map(|(_, n)| n)
    }
}

/// The far edge of a wall.
#[derive(Clone, Copy)]
struct Next {
    edge: usize,
    at: P,
    /// The normal of the wall there, and how far it turned on the way.
    normal: P,
    swept: f64,
}

/// What a tool of radius 1 leaves in a corner of two flat walls with this turn between them.
fn whole(turn: f64) -> f64 {
    1.0 / (turn / 2.0).cos() - 1.0
}

/// How far the tool that touches both walls stays away from the bend, and the turn between the walls
/// where it touches them; none when no such tool is held off by both. `bend`: the turn at the bend.
fn held((a, i): (&Side, &Touch), (b, j): (&Side, &Touch), bend: f64, r: f64) -> Option<(f64, f64)> {
    let mut best: Option<(f64, f64)> = None;
    for c in both(&i.path, &j.path).into_iter().flatten() {
        let (Some((m, s)), Some((n, t))) = (touched(a, i, c, r), touched(b, j, c, r)) else {
            continue;
        };
        // An end is as far round as the wall that it ends: the mouth of a slot closes no corner.
        let run = i.run(s) + j.run(t) + bend;
        let turn = s + t + bend;
        if run > HELD.to_radians() || turn < 1e-6 {
            continue;
        }
        // The bend lies between the two places: its way from the middle is a mix of both.
        let d = m[0] * n[1] - m[1] * n[0];
        let (x, y) = (
            (c[0] * n[1] - c[1] * n[0]) / d,
            (m[0] * c[1] - m[1] * c[0]) / d,
        );
        let left = dot2(c, c).sqrt() - r;
        let between = x.is_finite() && y.is_finite() && x >= -TINY && y >= -TINY;
        if between && best.is_none_or(|(l, _)| left < l) {
            best = Some((left, turn));
        }
    }
    best
}

/// The normal of the wall where a tool with its middle at `c` touches it, and its turn from the wall
/// beside the bend; none when the wall does not reach that place.
fn touched(side: &Side, t: &Touch, c: P, r: f64) -> Option<(P, f64)> {
    const NEAR: f64 = 1e-9;
    match t.path {
        Path::Line { normal, along, .. } => {
            let beyond = |end: P| dot2(plus(plus(c, -r, normal), -1.0, end), along) > TINY;
            (!side.end.is_some_and(beyond)).then_some((normal, t.from))
        }
        Path::Circle {
            centre,
            radius,
            way,
        } => {
            let out = plus(c, -1.0, centre);
            let n = [way * out[0] / radius, way * out[1] / radius];
            let turn = (-dot2(n, side.along)).atan2(dot2(n, side.normal));
            (turn >= t.from - NEAR && turn <= t.to + NEAR).then_some((n, turn))
        }
    }
}
