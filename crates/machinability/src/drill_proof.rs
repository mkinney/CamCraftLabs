//! The proof that the way of a drill is free (CamCraftLabs#1617, drill_room.rs). Each face that comes
//! to the circle of the drill is looked at once: its kind must be one of which the true shadow is
//! known, and each of its edges there must be known too and lie outside the circle. What is not
//! proven is named with its level, and the hole is then "not judged". Nothing else is silent.
//! The shadow of a face ends at its edges and where the surface turns away from the look. So where
//! neither lies in the circle, the face covers all of the circle or nothing of it, and one look at
//! the axis tells which.
//! Provenance: our own code on school geometry (the shadows of planes, cylinders and balls).

use crate::disc::{self, Solid};
use crate::geom::V;
use crate::outlines::{GENTLE, Outline, Seen3, on_line};
use crate::rounds_over::{See, Shadows, Wall, Way};
use std::collections::BTreeMap;

/// How far a true surface or edge lies off its mesh at most, in mm: the deflection of the readers.
pub const OFF: f64 = 0.1;
/// Lengths below this are none, in mm.
const ON: f64 = 1e-4;

/// How far an arc of the radius `r` rises over one step of the mesh at most.
pub fn rise(r: f64) -> f64 {
    (r * GENTLE * GENTLE / 8.0).clamp(0.0, OFF)
}

/// What the code knows of the true surface of a face. The faces of which it knows that they are
/// outside the circle (the walls of the hole, cones, balls and rounds about its axis) are not asked.
pub enum Known {
    Plane,
    Cylinder(Wall),
    /// A ball: its middle and its radius.
    Ball(V, f64),
    /// Only the mesh, which is off by this much at most.
    Mesh(f64),
}

/// A hole as its drill sees it.
pub struct Look<'a> {
    /// The triangles that come near the circle, without the faces that are outside it for sure.
    pub near: &'a [Seen3<'a>],
    /// All their outlines. None is left out here, whatever was found for it elsewhere.
    pub ends: &'a [Outline],
    /// The lines of the mesh on the faces that are outside the circle for sure. An edge on one of
    /// them lies on such a face, so its true line is outside the circle too.
    pub sure: &'a [[Solid; 2]],
    /// The true shadows of cylinders. They are compared with the circle as metal.
    pub over: &'a Shadows,
    pub circle: f64,
    pub same: f64,
    /// A point and a direction in the axes of the look.
    pub seen: See<'a>,
    pub way: Way<'a>,
}

impl Look<'_> {
    /// The highest level of what comes to the circle and is not proven to leave it free; the least
    /// number when all is proven. `known` tells of a face what is known of it, and `straight` its
    /// straight edges.
    pub fn open(
        &self,
        known: &dyn Fn(usize) -> Known,
        straight: &dyn Fn(usize) -> Vec<[V; 2]>,
    ) -> f64 {
        let mut faces: BTreeMap<usize, Vec<&[Solid; 3]>> = BTreeMap::new();
        for (t, c) in self.near {
            faces.entry(t.face).or_default().push(c);
        }
        let mut ends: BTreeMap<usize, Vec<&Outline>> = BTreeMap::new();
        for o in self.ends {
            ends.entry(o.face).or_default().push(o);
        }
        let of = |(face, tris): (usize, Vec<&[Solid; 3]>)| {
            let known = known(face);
            let surface = self.surface(&known, &tris);
            let ends = ends.get(&face).into_iter().flatten();
            let close: Vec<&&Outline> = ends.filter(|o| self.close(o)).collect();
            if surface > f64::MIN || close.is_empty() {
                return surface;
            }
            let lines = straight(face).into_iter();
            let lines: Vec<[Solid; 2]> = lines.map(|l| l.map(self.seen)).collect();
            let open = close.iter().filter(|o| !self.proven(o, &known, &lines));
            open.map(|o| self.level(o)).fold(surface, f64::max)
        };
        faces.into_iter().map(of).fold(f64::MIN, f64::max)
    }

    /// The highest level of a face near the circle when its surface may turn away from the look
    /// there, other than at an edge. [`Look::proven`] does this for a cylinder.
    fn surface(&self, known: &Known, tris: &[&[Solid; 3]]) -> f64 {
        // A ball turns away half way up, on a circle of its own radius.
        let (off, half) = match *known {
            Known::Plane | Known::Cylinder(_) => return f64::MIN,
            Known::Mesh(off) => (off, None),
            Known::Ball(middle, r) => {
                let middle = (self.seen)(middle);
                let far = middle.at[0].hypot(middle.at[1]);
                if far >= r + self.circle || far + self.circle <= r {
                    return f64::MIN;
                }
                (rise(r), Some((middle.level, GENTLE * r)))
            }
        };
        let turns = |c: &&&[Solid; 3]| {
            half.is_none_or(|(half, step)| c.iter().any(|p| (p.level - half).abs() <= step))
        };
        let levels = tris.iter().filter(turns);
        let levels = levels.filter_map(|c| disc::level_in(c, self.circle + off));
        levels.fold(f64::MIN, f64::max)
    }

    /// True when the true line for `o` may come into the circle.
    fn close(&self, o: &Outline) -> bool {
        disc::gap(o.ends[0].at, o.ends[1].at) < self.circle + OFF
    }

    /// True when `o`, an outline next to the circle, is none of the true surface, or its true line
    /// is known and was compared with the circle.
    fn proven(&self, o: &Outline, known: &Known, lines: &[[Solid; 2]]) -> bool {
        let [a, b] = o.ends;
        let gap = disc::gap(a.at, b.at);
        let on = |l: &[Solid; 2]| o.ends.iter().all(|p| on_line(*p, *l, self.same));
        let wall = match known {
            Known::Cylinder(wall) => Some(wall),
            _ => None,
        };
        let upright = wall.and_then(|w| w.leaves(self.circle, self.seen, self.way));
        if upright == Some(true) {
            return true;
        }
        // The lines where a cylinder turns away that lie less than a step of the mesh from `o`: how
        // far, and how near the axis of the hole.
        let side = wall.filter(|_| upright.is_none());
        let turns = o.ends.iter().filter_map(|p| {
            let (rest, near) = side?.turn(*p, self.seen, self.way);
            (rest < GENTLE * GENTLE / 2.0 * side?.radius()).then_some((rest, near))
        });
        let mut turns = turns.filter(|(_, near)| *near < self.circle);
        if o.fold {
            // All that is seen of a plane lies between its edges, also when it is seen edge-on. A
            // ball and a face of which only the mesh is known were looked at as a whole.
            return match upright {
                Some(_) => self.over.knows(o),
                None => turns.next().is_none() || self.over.knows(o),
            };
        }
        // A straight edge is its own line in the mesh.
        let exact = lines.iter().any(on);
        if exact && gap < self.circle {
            return false;
        }
        if !exact && self.sure.iter().any(on) {
            return true;
        }
        // Next to where it turns away, a cylinder may reach further in than this edge of it.
        if turns.any(|(rest, _)| rest > ON) {
            return false;
        }
        // The chord of a level arc on an upright cylinder: the true arc is known.
        let level = (a.level - b.level).abs() < self.same;
        let arc = level && self.over.hold(o, self.same);
        // The rise of an arc over its chord, for the steps of the readers.
        let long = (b.at[0] - a.at[0]).hypot(b.at[1] - a.at[1]);
        let more = (long.hypot(b.level - a.level) * GENTLE / 8.0).min(OFF);
        exact || arc || gap >= self.circle + more
    }

    /// The level of `o` in the circle, or that of its higher end when only its true line may come in.
    fn level(&self, o: &Outline) -> f64 {
        let [a, b] = o.ends;
        disc::level_on(a, b, self.circle).unwrap_or(a.level.max(b.level))
    }
}
