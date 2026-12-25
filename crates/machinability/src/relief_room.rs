//! Whether a corner relief has room (CamCraftLabs#1285), measured with rays in the body before
//! anything is cut: from the centre of the round to all sides, over it to the tool and under it to
//! the floor. What stands beside it at every height is in relief_wall.rs. A relief that would open
//! the pocket, leave a wall below the thin-wall limits or touch the wall across the pocket is
//! refused with its reason.
//! Provenance: our own geometry; the limits are those of MACH-THIN-WALL (walls.rs, settings).

use super::{Left, Relief, chord};
use crate::brep::{Brep, Edge, edge_dir};
use crate::cornerwall::{self, PLACES};
use crate::geom::{Mesh, Tri, V, add, cross, dot, len, scale, sub, unit};
use crate::holefix::OVERSHOOT;
use crate::settings::Settings;
use crate::text::{f2, tr};
use std::f64::consts::TAU;

#[path = "relief_wall.rs"]
mod wall;

/// A wall behind a relief that is thinner than this is no wall: the relief opens the pocket, mm.
const LAND: f64 = 0.01;
/// How far a ray starts from a face, mm.
const NUDGE: f64 = 1e-3;
/// Rays round the circle; the directions square to the two walls are among them besides.
const RAYS: usize = 72;

/// How much of a cut wall must stay beside a relief, or between two: the thinnest wall, so that no
/// thin tongue is left there.
pub fn land(s: &Settings) -> f64 {
    s.min_wall.max(LAND)
}

/// The refusal of a wall that is too narrow, with the largest radius that fits it.
pub fn narrow(n: usize, face: usize, width: f64, r: f64, need: f64, land: f64) -> String {
    let most = (width - land).max(0.0) * r / need;
    tr!(
        "fix.relief.narrow",
        n = n,
        face = face,
        width = f2(width),
        r = f2(r),
        need = f2(need),
        land = land,
        max = f2((most * 100.0).floor() / 100.0)
    )
}

fn thin(n: usize, r: f64, left: f64, s: &Settings) -> String {
    tr!(
        "fix.relief.thin",
        n = n,
        r = f2(r),
        left = f2(left),
        wall = s.min_wall,
        ratio = s.max_wall_ratio
    )
}

/// True when a wall `left` mm thick and `height` mm high is below the thin-wall limits.
fn too_thin(left: f64, height: f64, s: &Settings) -> bool {
    left < s.min_wall - 1e-6 || height > s.max_wall_ratio * left + 1e-6
}

/// A corner and the circle of its relief.
pub struct Corner<'a> {
    pub number: usize,
    pub edge: &'a Edge,
    /// The outward normals of the two walls: into the pocket.
    pub normals: [V; 2],
    /// From the corner point to the centre.
    pub off: V,
    pub radius: f64,
    pub depth: f64,
}

/// The height of the cylinder: the corner point at its lower end, its direction and length.
pub struct Span {
    pub base: V,
    pub axis: V,
    pub height: f64,
}

impl Corner<'_> {
    /// How far a point lies inside the pocket's corner: less than 0 in one of the walls.
    fn inside(&self, corner: V, p: V) -> f64 {
        let x = sub(p, corner);
        dot(x, self.normals[0]).min(dot(x, self.normals[1]))
    }

    /// Unit directions round the circle.
    fn round(&self, axis: V) -> Vec<V> {
        let u = self.normals[0];
        let v = cross(axis, u);
        let mut out: Vec<V> = (0..RAYS)
            .map(|k| {
                let a = TAU * (k as f64 + 0.5) / RAYS as f64;
                add(scale(u, a.cos()), scale(v, a.sin()))
            })
            .collect();
        out.extend(self.normals.map(|n| scale(n, -1.0)));
        out
    }

    /// The triangles of the body near the round, over it and under it. A rating asks for the room
    /// of two reliefs at each sharp corner, with about a thousand rays each: on a part with
    /// hundreds of corners the rays must not search the whole body.
    fn near(&self, mesh: &Mesh, s: &Settings) -> Mesh {
        // Past this the wall behind the relief is thick enough ([`too_thin`]).
        let reach = self.radius + s.min_wall.max(self.depth / s.max_wall_ratio) + 1.0;
        let centre = add(self.edge.mid, self.off);
        let close = |t: &&Tri| {
            self.normals.iter().all(|n| {
                let d = [t.a, t.b, t.c].map(|p| dot(sub(p, centre), *n));
                d.iter().any(|x| *x <= reach) && d.iter().any(|x| *x >= -reach)
            })
        };
        Mesh {
            tris: mesh.tris.iter().filter(close).copied().collect(),
            lo: mesh.lo,
            hi: mesh.hi,
            index: Default::default(),
        }
    }

    /// The cylinder's height when the relief has room, else the reason that it has none.
    pub fn room(&self, mesh: &Mesh, s: &Settings) -> Result<Span, String> {
        let (n, e) = (self.number, self.edge);
        // A point in the pocket beside the corner sees out to the tool.
        let beside = add(
            e.mid,
            scale(unit(add(self.normals[0], self.normals[1])), 0.05),
        );
        let along = edge_dir(e);
        let axis = s
            .directions
            .iter()
            .filter(|d| dot(**d, along).abs() > 0.9999)
            .map(|d| scale(along, dot(*d, along).signum()))
            .find(|d| !mesh.blocked(beside, *d))
            .ok_or_else(|| tr!("fix.relief.above", n = n))?;
        let mesh = &self.near(mesh, s);
        let up = dot(along, axis) > 0.0;
        let (low, high) = if up { (e.a, e.b) } else { (e.b, e.a) };
        let round = self.round(axis);
        // Nothing may stand over the round: the tool comes from there, and would cut it.
        for w in &round {
            for k in [0.5, 1.0] {
                let p = add(add(high, self.off), scale(*w, k * (self.radius - NUDGE)));
                if mesh.blocked(add(p, scale(axis, NUDGE)), axis) {
                    return Err(tr!("fix.relief.above", n = n));
                }
            }
        }
        // The rays also see where a wall is missing; the faces are measured at every height.
        let least = self
            .sides(mesh, low, high, &round)?
            .min(self.beside(mesh, s, low, high, axis)?);
        if too_thin(least, self.depth, s) {
            return Err(thin(n, self.radius, least, s));
        }
        let under = self.under(mesh, s, beside, low, axis, &round)?;
        Ok(Span {
            base: sub(low, scale(axis, under)),
            axis,
            height: under + self.depth + OVERSHOOT,
        })
    }

    /// The least material round the circle at a few heights, mm; an error where the pocket's other
    /// walls lie inside it, or where there is no wall.
    fn sides(&self, mesh: &Mesh, low: V, high: V, round: &[V]) -> Result<f64, String> {
        let (n, r) = (self.number, self.radius);
        let inward = scale(unit(add(self.normals[0], self.normals[1])), NUDGE);
        let mut least = f64::MAX;
        for place in PLACES {
            let corner = add(low, scale(sub(high, low), place));
            // To one side the centre lies in the plane of a wall: the ray starts just before it.
            let centre = add(add(corner, self.off), inward);
            for w in round {
                let end = self.inside(corner, add(centre, scale(*w, r)));
                let first = mesh.hit(centre, *w).map(|(t, _)| t);
                if end > NUDGE {
                    if first.is_some_and(|t| t < r - 2.0 * NUDGE) {
                        return Err(tr!("fix.relief.opposite", n = n, r = f2(r)));
                    }
                    continue;
                }
                if end > -2.0 * NUDGE {
                    continue;
                }
                let opens = || tr!("fix.relief.opens", n = n, r = f2(r));
                let wall = first.filter(|t| *t < r).ok_or_else(opens)?;
                let start = add(centre, scale(*w, wall + NUDGE));
                // No far side near the round: the wall is thicker than any limit asks.
                let left = mesh
                    .hit(start, *w)
                    .map_or(f64::MAX, |(t, _)| wall + NUDGE + t - r);
                if left < LAND {
                    return Err(opens());
                }
                least = least.min(left);
            }
        }
        Ok(least)
    }

    /// How far the cylinder goes below the corner: 0 on a floor, which must go on under the
    /// walls, and a little into the air below a window.
    fn under(
        &self,
        mesh: &Mesh,
        s: &Settings,
        beside: V,
        low: V,
        axis: V,
        round: &[V],
    ) -> Result<f64, String> {
        let (n, down) = (self.number, scale(axis, -1.0));
        let gap = mesh.hit(beside, down).map(|(t, tri)| {
            let flat = mesh.tris.get(tri).is_some_and(|t| dot(t.n, axis) > 0.99999);
            (t - self.depth / 2.0, flat)
        });
        let floor = match gap {
            Some((g, flat)) if g.abs() < 2.0 * NUDGE => {
                if !flat {
                    return Err(tr!("fix.relief.floor", n = n));
                }
                true
            }
            _ => false,
        };
        let mut free = OVERSHOOT;
        for w in round {
            for k in [0.5, 1.0] {
                let p = add(add(low, self.off), scale(*w, k * self.radius));
                if self.inside(low, p) > -NUDGE {
                    continue;
                }
                // From inside the wall, just over the floor; from just below a window's edge.
                let start = add(p, scale(axis, if floor { NUDGE } else { -NUDGE }));
                match mesh.hit(start, down) {
                    // Out of the material: what is left under the relief, or a wall that goes on
                    // below a corner that ends in the air.
                    Some((t, tri)) if leaves(mesh, tri, down) => {
                        if !floor {
                            return Err(tr!("fix.relief.floor", n = n));
                        }
                        let left = t - NUDGE;
                        if left < s.min_wall - 1e-6 {
                            return Err(thin(n, self.radius, left, s));
                        }
                    }
                    Some(_) if floor => {
                        return Err(tr!("fix.relief.opens", n = n, r = f2(self.radius)));
                    }
                    Some((t, _)) => free = free.min(t / 2.0),
                    None if floor => {
                        return Err(tr!("fix.relief.opens", n = n, r = f2(self.radius)));
                    }
                    None => {}
                }
            }
        }
        Ok(if floor { 0.0 } else { free })
    }
}

/// True when a ray along `d` leaves the material through triangle `tri`.
fn leaves(mesh: &Mesh, tri: usize, d: V) -> bool {
    mesh.tris.get(tri).is_some_and(|t| dot(t.n, d) > 0.0)
}

/// The reliefs that do not go together: two on one wall that leave too little of it between them,
/// and two of neighbouring pockets that leave too thin a wall.
pub fn together(brep: &Brep, reliefs: &[Relief], s: &Settings) -> Vec<Left> {
    let mut out: Vec<Left> = Vec::new();
    let mut block = |r: &Relief, why: String| {
        if !out.iter().any(|l| l.number == r.number) {
            out.push(Left {
                number: r.number,
                at: r.at,
                why,
            });
        }
    };
    for (i, a) in reliefs.iter().enumerate() {
        for b in reliefs.iter().skip(i + 1).filter(|b| b.body == a.body) {
            if let Some((face, width)) = shared(brep, a, b) {
                let angle = std::f64::consts::FRAC_PI_2;
                let need = chord(a.shape, a.radius, angle) + chord(b.shape, b.radius, angle);
                if need > width - land(s) + 1e-6 {
                    for r in [a, b] {
                        block(r, narrow(r.number, face, width, r.radius, need, land(s)));
                    }
                }
            } else if let Some(left) = between(brep, a, b)
                && too_thin(left, a.depth.min(b.depth), s)
            {
                for r in [a, b] {
                    block(r, thin(r.number, r.radius, left.max(0.0), s));
                }
            }
        }
    }
    out
}

/// The wall that both reliefs cut, and its width between the two corners.
fn shared(brep: &Brep, a: &Relief, b: &Relief) -> Option<(usize, f64)> {
    let cuts = |r: &Relief| match r.shape {
        super::Shape::Diagonal => r.walls.to_vec(),
        super::Shape::Side => vec![r.walls[0]],
    };
    let of_b = cuts(b);
    cuts(a)
        .into_iter()
        .filter(|f| of_b.contains(f))
        .find_map(|f| {
            let (i, j) = (
                cornerwall::edge_at(brep, &a.walls, a.at)?,
                cornerwall::edge_at(brep, &b.walls, b.at)?,
            );
            let wall = cornerwall::across(brep, brep.edges.get(i)?, f)?;
            // The two corners are the ends of this stretch of the wall.
            wall.far.filter(|(_, k)| *k == j).map(|_| (f, wall.width))
        })
}

/// The material between the rounds of two pockets whose corners look away from each other at
/// overlapping heights, mm; `None` when they do not stand like that.
fn between(brep: &Brep, a: &Relief, b: &Relief) -> Option<f64> {
    if dot(a.axis, b.axis).abs() < 0.9999 {
        return None;
    }
    let d = sub(b.base, a.base);
    let flat = sub(d, scale(a.axis, dot(d, a.axis)));
    let apart = len(flat);
    let height = dot(sub(b.at, a.at), a.axis).abs();
    if apart < 1e-9 || height > (a.depth + b.depth) / 2.0 {
        return None;
    }
    let w = scale(flat, 1.0 / apart);
    // Both ends of the straight line between the rounds lie in the walls, not in a pocket.
    let in_wall = |r: &Relief, w: V| {
        let edge = cornerwall::edge_at(brep, &r.walls, r.at).and_then(|i| brep.edges.get(i));
        edge.is_some_and(|e| {
            let end = add(r.base, scale(w, r.radius));
            r.walls.iter().any(|f| {
                brep.faces
                    .get(*f)
                    .is_some_and(|x| dot(sub(end, e.mid), x.normal) < -1e-6)
            })
        })
    };
    (in_wall(a, w) && in_wall(b, scale(w, -1.0))).then_some(apart - a.radius - b.radius)
}
