//! The outer walls that a hole can be square to and so be square to the part itself, whatever the
//! frame of the part follows (CamCraftLabs#1255, #1367).
//! Provenance: our own geometry on the B-rep faces; see docs/decisions/1367-odd-angle-sides.md.

use super::{SIDE_ALIGN, STOCK_TOL, Side, between, is_middle, long, side};
use crate::brep::{Brep, Face};
use crate::drafts::MAX_DEG;
use crate::geom::{V, dot};
use crate::settings::default_grip;
use std::f64::consts::FRAC_PI_2;

/// The two walls of a block direction that face each other are as good as those of the frame when
/// they share at least this part of the area. The short sides of a plate with large corner cuts
/// have 0.94 of it, the cuts of a plate with clear sides less than half (CamCraftLabs#1255).
const PAIR_SHARE: f64 = 0.75;
/// Where no vise closes on the frame either, the walls together must have at least this part of the
/// area of those along the frame (CamCraftLabs#1255).
const LEG_SHARE: f64 = 0.7;
/// Two walls square to each other are the legs of a gusset only while the corner of the frame
/// ([`Block::corner`]) has less than this part of the area of theirs: a gusset has no such corner,
/// or a small one where its tips are cut off. A plate with a point has its side walls there
/// (CamCraftLabs#1367).
const TIP_SHARE: f64 = 0.25;

/// All the walls on one side of the part, as the box round them: a hole or an open slot in a side
/// takes nothing away. They lie in one plane, because each bounds the part.
#[derive(Clone, Copy)]
struct Wall {
    along: [f64; 2],
    up: [f64; 2],
}

impl Wall {
    fn round(faces: &[&Face], along: V) -> Option<Wall> {
        let points = || faces.iter().flat_map(|f| f.vertices.iter());
        let range = |d: V| {
            points().fold([f64::MAX, f64::MIN], |[lo, hi], v| {
                [lo.min(dot(*v, d)), hi.max(dot(*v, d))]
            })
        };
        points().next().map(|_| Wall {
            along: range(along),
            up: range([0.0, 0.0, 1.0]),
        })
    }

    fn area(&self) -> f64 {
        long(self.along) * long(self.up)
    }

    /// The area that two walls have opposite each other, 0 when it is shorter than the default
    /// least grip, or lower than it and than both walls: the walls of a thin plate are all low, and
    /// still compare by their length.
    fn opposite(&self, other: &Wall) -> f64 {
        let both = |a: [f64; 2], b: [f64; 2]| [a[0].max(b[0]), a[1].min(b[1])];
        let shared = Wall {
            along: both(self.along, other.along),
            up: both(self.up, other.up),
        };
        let least = default_grip().min(long(self.up)).min(long(other.up));
        let grips = long(shared.along) >= default_grip() - STOCK_TOL
            && long(shared.up) >= least - STOCK_TOL;
        if grips { shared.area() } else { 0.0 }
    }
}

/// The outer walls along the four sides of a block in one direction.
struct Block {
    /// How many of the four sides have a wall.
    sides: usize,
    /// All the walls together, however small.
    total: f64,
    /// The most that two sides have opposite each other, long enough for a vise.
    pair: f64,
    /// The smaller of the largest wall one way and the largest wall square to it: how much of a
    /// square corner the block has. 0 when all its walls are parallel.
    corner: f64,
    /// Two sides face apart, each long enough for a vise, but lie past each other, as the corner
    /// cuts of a long plate do.
    past: bool,
}

impl Block {
    fn along(outer: &[&Face], phi: f64) -> Block {
        let window = SIDE_ALIGN.acos();
        let walls: [Option<Wall>; 4] = [0, 1, 2, 3].map(|k| {
            let there = |f: &&&Face| between(side(f).0, phi + k as f64 * FRAC_PI_2) <= window;
            let faces: Vec<&Face> = outer.iter().filter(there).copied().collect();
            // Opposite walls have the same direction along them.
            let (s, c) = (phi + (k % 2) as f64 * FRAC_PI_2).sin_cos();
            Wall::round(&faces, [-s, c, 0.0])
        });
        let area = |k: usize| walls[k].map_or(0.0, |w| w.area());
        let opposite = |a: usize, b: usize| match (walls[a], walls[b]) {
            (Some(a), Some(b)) => a.opposite(&b),
            _ => 0.0,
        };
        let grips = |k: usize| opposite(k, k) > 0.0;
        let pairs = [opposite(0, 2), opposite(1, 3)];
        Block {
            sides: walls.iter().flatten().count(),
            total: (0..4).map(area).sum(),
            pair: pairs[0].max(pairs[1]),
            corner: area(0).max(area(2)).min(area(1).max(area(3))),
            past: (0..2).any(|k| pairs[k] <= 0.0 && grips(k) && grips(k + 2)),
        }
    }

    /// A hole square to a wall of this block is as square to the part as one along `held`.
    fn as_good_as(&self, held: &Block) -> bool {
        if self.sides < 2 || self.past && self.pair <= 0.0 {
            false
        } else if self.pair > 0.0 {
            self.pair >= PAIR_SHARE * held.pair
        } else if held.pair > 0.0 {
            // The legs of a gusset: longer than the cut that the vise closes on.
            self.corner >= held.pair && held.corner < TIP_SHARE * self.corner
        } else {
            self.total >= LEG_SHARE * held.total
        }
    }
}

/// The walls lie the same on both sides of the wall in direction `phi` as they do round the frame,
/// in direction `held`, and it is as large: the flats of a regular polygon with an odd number of
/// sides, where no wall lies opposite or square to another (CamCraftLabs#1367).
fn is_equal_flat(sides: &[Side], (phi, wall): (f64, &Block), (held, frame): (f64, &Block)) -> bool {
    wall.sides == 1
        && frame.sides == 1
        && wall.total >= PAIR_SHARE * frame.total
        && is_middle(sides, held)
        && is_middle(sides, phi)
}

impl Brep {
    /// The outward normals, in the directions of the file, of the upright outer walls that a hole
    /// can be square to and so be square to the part itself (CamCraftLabs#1255): the walls of a
    /// block direction as good as the one of [`Brep::frame`], such as the legs of a gusset that is
    /// held on its long side, or another flat of a regular polygon. A corner cut is not one, and
    /// neither is a side of a point on a plate with side walls: a hole square to it needs the part
    /// tilted.
    pub fn square_walls(&self) -> Vec<V> {
        let Some([c, s, _]) = self.frame() else {
            return Vec::new();
        };
        let leaning = |f: &Face, most: f64| f.normal[2].abs() <= most;
        let wall = |f: &&Face| f.kind == "plane" && leaning(f, MAX_DEG.to_radians().sin());
        let outer = self.faces.iter().filter(wall).filter(|f| self.bounds(f));
        let outer: Vec<&Face> = outer.collect();
        let sides: Vec<Side> = outer.iter().copied().map(side).collect();
        let theta = s.atan2(c);
        let held = Block::along(&outer, theta);
        let upright = SIDE_ALIGN.acos().sin();
        let square = |f: &&&Face| {
            let phi = side(f).0;
            let block = Block::along(&outer, phi);
            block.as_good_as(&held) || is_equal_flat(&sides, (phi, &block), (theta, &held))
        };
        outer
            .iter()
            .filter(|f| leaning(f, upright))
            .filter(square)
            .map(|f| f.normal)
            .collect()
    }
}
