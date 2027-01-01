//! The true shadow of the round walls over a hole (CamCraftLabs#1617, drill_room.rs): a pin, a round
//! bar across, the rim of a plate. The mesh cuts its arcs short, so a bar that just reaches into the
//! hole does not do so in the mesh, and the rim of a hole beside it seems to.
//! Provenance: our own code on school geometry (the shadow of a cylinder).

use crate::brep::Face;
use crate::disc::{self, Solid};
use crate::geom::{V, dot, unit};
use crate::outlines::{Outline, on_line, place};
use std::f64::consts::{PI, TAU};

/// A line of the mesh becomes this many on the true arc: then they are off by a thousandth of what
/// it is off.
const PIECES: usize = 32;
/// A corner this near a surface lies on it, in mm.
const ON: f64 = 1e-4;

/// Gives a point in the axes of the look.
pub type See<'a> = &'a dyn Fn(V) -> Solid;
/// Gives a direction in the axes of the look.
pub type Way<'a> = &'a dyn Fn(V) -> V;

/// A cylinder of the part: a point of its axis, its axis, its radius, and whether metal is inside.
#[derive(Debug, Clone, Copy)]
pub struct Wall {
    o: V,
    axis: V,
    r: f64,
    solid: bool,
}

impl Wall {
    pub fn new(f: &Face) -> Option<Wall> {
        let (Some(o), Some(a), Some(r), "cylinder") = (f.origin, f.axis, f.radius, &*f.kind) else {
            return None;
        };
        let solid = f.concave == Some(false);
        let axis = unit(a);
        Some(Wall { o, axis, r, solid })
    }

    /// The true shadow for the outline `o` of this wall, with whether it stands for `o` itself, which
    /// is then no edge of the metal (the chord of an arc); None when the mesh is all that is known.
    /// `seen` gives a point and `way` a direction in the axes of the look.
    fn shadow(
        &self,
        o: &Outline,
        seen: &dyn Fn(V) -> Solid,
        way: &dyn Fn(V) -> V,
    ) -> Option<(Vec<Outline>, bool)> {
        let c = seen(self.o).at;
        let [a, b] = o.ends;
        let out = |p: Solid| [p.at[0] - c[0], p.at[1] - c[1]];
        let [x, y, along] = way(self.axis);
        let (pa, pb) = (out(a), out(b));
        if along.abs() > 1.0 - 1e-8 {
            // Seen as a circle.
            let on = |p: [f64; 2]| (p[0].hypot(p[1]) - self.r).abs() < ON;
            if !(on(pa) && on(pb)) {
                return None;
            }
            let from = pa[1].atan2(pa[0]);
            let turn = (pb[1].atan2(pb[0]) - from + PI).rem_euclid(TAU) - PI;
            let at = |i: usize| {
                let t = i as f64 / PIECES as f64;
                let (sin, cos) = (from + turn * t).sin_cos();
                Solid {
                    at: [c[0] + self.r * cos, c[1] + self.r * sin],
                    level: a.level + (b.level - a.level) * t,
                }
            };
            let piece = |i: usize| Outline {
                ends: [at(i), at(i + 1)],
                ..*o
            };
            return Some(((0..PIECES).map(piece).collect(), true));
        }
        if !o.fold {
            return None;
        }
        // Seen from the side: its shadow ends as far from its axis as its radius. Metal ends there
        // when it is a rod, and begins there when it is a bore: the mesh of a rod lies in its metal,
        // that of a bore does not, so there the true line stands for the one of the mesh.
        let long = x.hypot(y);
        let square = [-y / long, x / long];
        let off = |p: [f64; 2]| p[0] * square[0] + p[1] * square[1];
        let (sa, sb) = (off(pa), off(pb));
        if sa * sb <= 0.0 || sa.abs().min(sb.abs()) < 0.5 * self.r {
            return None;
        }
        let push = |p: Solid, s: f64| {
            let more = self.r * s.signum() - s;
            Solid {
                at: [p.at[0] + more * square[0], p.at[1] + more * square[1]],
                level: p.level,
            }
        };
        let ends = [push(a, sa), push(b, sb)];
        Some((vec![Outline { ends, ..*o }], !self.solid))
    }

    /// For a cylinder that is seen as a circle: whether this lies outside the circle `circle` of the
    /// drill, or all round it. None for one that is seen from the side.
    pub fn leaves(&self, circle: f64, seen: See, way: Way) -> Option<bool> {
        let [x, y] = seen(self.o).at;
        let far = x.hypot(y);
        let upright = way(self.axis)[2].abs() > 1.0 - 1e-8;
        upright.then_some(far >= self.r + circle || far + circle <= self.r)
    }

    /// For one that is seen from the side: how far the point `p` lies inside the line where the
    /// surface turns away from the look on the side of `p`, and how near the axis of the hole this
    /// line comes.
    pub fn turn(&self, p: Solid, seen: See, way: Way) -> (f64, f64) {
        let c = seen(self.o).at;
        let [x, y, _] = way(self.axis);
        let long = x.hypot(y);
        let off = |q: [f64; 2]| (q[1] * x - q[0] * y) / long;
        let s = off([p.at[0] - c[0], p.at[1] - c[1]]);
        (self.r - s.abs(), (off(c) + self.r.copysign(s)).abs())
    }

    pub fn radius(&self) -> f64 {
        self.r
    }
}

/// The true shadows of round walls.
#[derive(Default)]
pub struct Shadows {
    /// Outlines of metal.
    pub metal: Vec<Outline>,
    /// Lines of the mesh that the true ones stand for.
    pub chords: Vec<[Solid; 2]>,
    /// The outlines of which the true shadow is in `metal`, each with its face.
    known: Vec<(usize, [Solid; 2])>,
}

impl Shadows {
    /// Of the outlines `all`; `walls` holds the cylinders of the part by the number of their face.
    pub fn new(
        all: &[Outline],
        walls: &[Option<Wall>],
        seen: &dyn Fn(V) -> Solid,
        way: &dyn Fn(V) -> V,
    ) -> Shadows {
        let mut out = Shadows::default();
        for o in all {
            let Some(Some(wall)) = walls.get(o.face) else {
                continue;
            };
            if let Some((metal, chord)) = wall.shadow(o, seen, way) {
                out.metal.extend(metal);
                out.known.push((o.face, o.ends));
                if chord {
                    out.chords.push(o.ends);
                }
            }
        }
        out
    }

    /// True when the outline runs on a line of the mesh that a true one stands for.
    pub fn hold(&self, o: &Outline, same: f64) -> bool {
        let on = |l: &[Solid; 2]| o.ends.iter().all(|p| on_line(*p, *l, same));
        self.chords.iter().any(on)
    }

    /// True when `metal` holds the true shadow for the outline itself.
    pub fn knows(&self, o: &Outline) -> bool {
        let is = |l: &[Solid; 2]| l.map(place) == o.ends.map(place);
        self.known.iter().any(|(f, l)| *f == o.face && is(l))
    }

    /// How near the axis of the hole those lines come.
    pub fn deepest(&self) -> f64 {
        let gaps = self.chords.iter().map(|[a, b]| disc::gap(a.at, b.at));
        gaps.fold(f64::MAX, f64::min)
    }
}

/// The direction `v` in the axes `u`, `w` and `d`.
pub fn turned(v: V, [u, w, d]: [V; 3]) -> V {
    [dot(v, u), dot(v, w), dot(v, d)]
}
