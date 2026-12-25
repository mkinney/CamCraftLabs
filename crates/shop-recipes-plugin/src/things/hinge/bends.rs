//! The strip as a line that is bent: its outline at any moment of the work, and how tight each
//! material may be bent. The outline is used for the check of the movement and for the pictures, so
//! that they show the same shape.
//! Provenance: our own geometry; the radii are from the pages named beside them (sources.json).

use super::sizes::{Sizes, Way};
use crate::svg::Point;
use std::f64::consts::PI;

/// A material and its smallest inner bend radius, as rows of (up to this thickness in mm, times the
/// thickness). A thicker sheet has no value.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Material {
    pub id: &'static str,
    /// The catalog key of its name.
    pub text: &'static str,
    pub radius: &'static [(f64, f64)],
    /// The id of the source of the radius.
    pub source: &'static str,
}

/// The factors of `durma` are for one bend of 90° on a press brake: the page says so and asks for a
/// trial. Where that page gives a span, the larger value is taken. Those of `en485` are for 180°.
pub const MATERIALS: [Material; 5] = [
    Material {
        id: "mild-steel",
        text: "hinge.material.mild_steel",
        radius: &[(6.0, 1.0)],
        source: "durma",
    },
    Material {
        id: "stainless",
        text: "hinge.material.stainless",
        radius: &[(6.0, 1.5)],
        source: "durma",
    },
    Material {
        id: "aluminium-5754",
        text: "hinge.material.aluminium",
        // Up to but not at 1.5 mm the page gives half the thickness; at 1.5 mm the larger holds.
        radius: &[(1.499, 0.5), (6.0, 1.0)],
        source: "en485",
    },
    Material {
        id: "brass",
        text: "hinge.material.brass",
        radius: &[(6.0, 1.5)],
        source: "durma",
    },
    Material {
        id: "copper",
        text: "hinge.material.copper",
        radius: &[(6.0, 1.0)],
        source: "durma",
    },
];

pub fn material(id: &str) -> Option<&'static Material> {
    MATERIALS.iter().find(|m| m.id == id)
}

impl Material {
    /// The smallest inner radius for a sheet of `t` mm, when the source has one.
    pub fn least_radius(&self, t: f64) -> Option<f64> {
        self.radius
            .iter()
            .find(|(up_to, _)| t <= up_to + 1e-9)
            .map(|(_, times)| times * t)
    }
}

/// A piece of the strip's centre line.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Piece {
    Straight(f64),
    /// A bend by this angle in rad (to the left when positive) with this radius.
    Bend(f64, f64),
}

/// How finely a bend is broken into straight steps, rad.
const STEP: f64 = PI / 90.0;

/// The outline of a strip of thickness `t` whose centre line starts at `start`, runs along +x and
/// then follows `pieces`.
pub fn outline(start: Point, t: f64, pieces: &[Piece]) -> Vec<Point> {
    let (mut p, mut a) = (start, 0.0_f64);
    let (mut left, mut right) = (Vec::new(), Vec::new());
    let mut put = |p: Point, a: f64| {
        let (nx, ny) = (-a.sin() * t / 2.0, a.cos() * t / 2.0);
        left.push((p.0 + nx, p.1 + ny));
        right.push((p.0 - nx, p.1 - ny));
    };
    put(p, a);
    for piece in pieces {
        match *piece {
            Piece::Straight(l) => {
                p = (p.0 + l * a.cos(), p.1 + l * a.sin());
                put(p, a);
            }
            Piece::Bend(turn, radius) => {
                let r = radius * turn.signum();
                let centre = (p.0 - r * a.sin(), p.1 + r * a.cos());
                let steps = (turn.abs() / STEP).ceil().max(1.0) as u32;
                let from = a;
                for k in 1..=steps {
                    a = from + turn * f64::from(k) / f64::from(steps);
                    p = (centre.0 + r * a.sin(), centre.1 - r * a.cos());
                    put(p, a);
                }
            }
        }
    }
    right.reverse();
    left.extend(right);
    left
}

/// The strip of one finger when its first bend has been turned by `done` rad of the whole turn. The
/// rest is still straight. The axis of the pin is the origin, the leaf lies on the left under it.
pub fn part_bent(s: &Sizes, done: f64) -> Vec<Point> {
    let rest = s.finger() - s.notch() - done * s.mid();
    let pieces = [
        Piece::Straight(s.width.mm),
        Piece::Bend(done, s.mid()),
        Piece::Straight(rest),
    ];
    outline((-s.width.mm, -s.mid()), s.t(), &pieces)
}

/// The section of a finished finger with its leaf: the outline, and for the milled one its bore is
/// left out.
pub fn section(s: &Sizes) -> Vec<Point> {
    let mut pieces = vec![Piece::Straight(s.width.mm), Piece::Bend(s.eye_turn(), s.mid())];
    if s.way == Way::Milled {
        let (o, r, w) = (s.eye_o(), s.r(), s.width.mm);
        let steps = (s.eye_turn() / STEP).ceil();
        let mut out = vec![(-w, -r), (-w, -o)];
        out.extend((0..=steps as u32).map(|k| {
            let a = s.eye_turn() * f64::from(k) / steps;
            (o * a.sin(), -o * a.cos())
        }));
        return out;
    }
    if s.way.folded() {
        pieces.extend([
            Piece::Bend(-s.back(), s.mid()),
            Piece::Straight(s.tab),
        ]);
    }
    outline((-s.width.mm, -s.mid()), s.t(), &pieces)
}

/// The leaf without its fingers, as the other leaf's eye passes it.
pub fn bare_leaf(s: &Sizes) -> Vec<Point> {
    let (w, n) = (s.width.mm, s.notch());
    vec![(-w, -s.eye_o()), (-n, -s.eye_o()), (-n, -s.r()), (-w, -s.r())]
}

/// `outline` of leaf A as leaf B has it when the hinge is open by `opening` degrees: mirrored, and
/// turned about the pin.
pub fn as_leaf_b(outline: &[Point], opening: f64) -> Vec<Point> {
    let a = (180.0 - opening).to_radians();
    let (sin, cos) = a.sin_cos();
    outline
        .iter()
        .map(|(x, y)| (-x * cos - y * sin, -x * sin + y * cos))
        .collect()
}
