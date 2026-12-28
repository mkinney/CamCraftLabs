//! The way of the feed to a thin section (CamCraftLabs#1537): from the places where a feeder can
//! stand, the widest way through the metal to every voxel, and from it whether the metal gets
//! thicker from a thin section towards its feeder. Such a section freezes in the right order. As in
//! `cast_path`, the voxels only find the way; its thickness is measured on the mesh.
//! Provenance: our own geometry (a widest-path search on the voxels of `voxels`); that a casting
//! has to freeze towards its feeder is in Wikipedia, Riser (casting), Theory
//! (https://en.wikipedia.org/wiki/Riser_(casting)).

use crate::cast::Feeder;
use crate::cast_path::{NARROW, narrowest, parted, voxel};
use crate::cast_square::Square;
use crate::voxels::{Grid, Item, offsets};
use machinability::geom::{Mesh, V, len, scale, sub};
use std::cmp::Ordering;
use std::collections::BinaryHeap;

/// Voxels in the thinnest wall that is asked for, when the part is not too large for it.
const PER_WALL: f64 = 4.0;

/// A voxel to visit: the widest way first, then the one that keeps to the thickest metal.
#[derive(PartialEq)]
struct Next {
    wide: f64,
    cost: Item,
}
impl Eq for Next {}
impl PartialOrd for Next {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}
impl Ord for Next {
    fn cmp(&self, o: &Self) -> Ordering {
        self.wide
            .total_cmp(&o.wide)
            .then_with(|| self.cost.cmp(&o.cost))
    }
}

/// How the widest way reaches a voxel.
#[derive(Clone, Copy)]
struct Step {
    /// The voxel reading at the narrowest place of the way.
    wide: f64,
    cost: f64,
    /// The next voxel towards the feeder; the voxel itself where the feeder stands.
    to: usize,
    feeder: usize,
}

/// The ways from the feeders through the whole part.
pub struct Ways {
    square: Square,
    mesh: Mesh,
    grid: Grid,
    feeders: Vec<Feeder>,
    steps: Vec<Option<Step>>,
    /// The thinnest metal from a voxel to the next one on its way, once it was measured; the inner
    /// None when the surface lies between them.
    thick: Vec<Option<Option<f64>>>,
}

impl Ways {
    /// The ways for walls of `thinnest` mm and more; None for a pull of no length.
    pub fn new(mesh: &Mesh, feeders: &[Feeder], thinnest: f64, pull: V) -> Option<Ways> {
        let square = Square::of(mesh, pull)?;
        let mesh = square.mesh(mesh);
        let grid = Grid::build(&mesh, Grid::size_for(&mesh, thinnest / PER_WALL));
        let turned = |f: &Feeder| Feeder {
            at: square.turn(f.at),
            ..f.clone()
        };
        let feeders: Vec<Feeder> = feeders.iter().map(turned).collect();
        Some(Ways {
            steps: spread(&grid, &feeders),
            thick: vec![None; grid.len()],
            square,
            mesh,
            grid,
            feeders,
        })
    }

    /// The thinnest metal from the voxel `id` to `to`, the next one on its way.
    fn thick(&mut self, id: usize, to: usize) -> Option<f64> {
        if let Some(known) = self.thick[id] {
            return known;
        }
        let (p, q) = (self.grid.centre(id), self.grid.centre(to));
        let measured = if parted(&self.mesh, p, q) {
            None
        } else {
            narrowest(&self.mesh, p, q).map(|(_, t)| t.min(along_axes(&self.mesh, p)))
        };
        self.thick[id] = Some(measured);
        measured
    }

    /// The way from the voxel `id` in a wall of `wall` mm to the thick metal that its feeder stands
    /// on, as the length of each step and the thinnest metal of it, and the feeder's section. None
    /// when no way is found or the surface lies across it.
    fn way_to_thick(&mut self, mut id: usize, wall: f64) -> Option<(Vec<(f64, f64)>, f64)> {
        let section = self.feeders[self.steps[id]?.feeder].section;
        let thick_from = (NARROW * section).max(wall / NARROW);
        // The way, and how much of it is outside the thick metal.
        let (mut way, mut outside) = (Vec::new(), 0);
        while let Some(step) = self.steps[id].filter(|s| s.to != id) {
            // Where a rib meets a plate, straight across is the height of the rib, and the voxels read
            // about the wall. At the edge of a plate they read less than the wall.
            let across = self.thick(id, step.to)?;
            let thick = across.min(self.grid.thickness(id).max(wall));
            if thick >= thick_from {
                break;
            }
            let long = len(sub(self.grid.centre(id), self.grid.centre(step.to)));
            way.push((long, thick));
            // Just inside the thick metal the voxels still read thin, but it is no part of the way.
            if across < thick_from {
                outside = way.len();
            }
            id = step.to;
        }
        way.truncate(outside);
        Some((way, section))
    }

    /// True when the feed metal reaches the wall of `wall` mm at `p` (outward normal `n`): the way
    /// from the thick metal under its feeder is no longer than `reach` times the feeder's section,
    /// or the metal gets thicker on it and gets clearly thinner nowhere. False, too, when no way is
    /// found.
    pub fn feeds(&mut self, (p, n, wall): (V, V, f64), reach: f64) -> bool {
        let inside = |share: f64| self.square.turn(sub(p, scale(n, share * wall)));
        let start = [0.5, 0.25, 0.75]
            .into_iter()
            .find_map(|s| self.grid.at(inside(s)));
        let Some((way, section)) = start.and_then(|id| self.way_to_thick(id, wall)) else {
            return false;
        };
        let long: f64 = way.iter().map(|(l, _)| l).sum();
        long <= reach * section || thickens(&way, wall, reach * wall)
    }
}

/// The least thickness of the metal at `p` along the three axes: near the edge of a plate, straight
/// across from the nearest surface is the width of the plate.
fn along_axes(mesh: &Mesh, p: V) -> f64 {
    let far = |d: V| mesh.hit(p, d).map_or(f64::INFINITY, |(t, _)| t);
    [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]
        .into_iter()
        .map(|d| far(d) + far(scale(d, -1.0)))
        .fold(f64::INFINITY, f64::min)
}

/// True when the metal of `way` gets clearly thicker than `wall` before the way ends, and gets
/// clearly thinner nowhere on it. Only a thickness that lasts for `lasting` mm counts: the fillet
/// at the foot of a boss is no thicker section, and neither is the place where a rib meets a plate.
fn thickens(way: &[(f64, f64)], wall: f64, lasting: f64) -> bool {
    let mut most = wall;
    for (i, (_, thick)) in way.iter().enumerate() {
        if *thick < NARROW * most {
            return false;
        }
        let (mut long, mut least) = (0.0, f64::INFINITY);
        for (l, t) in &way[i..] {
            (long, least) = (long + l, least.min(*t));
            if long >= lasting {
                most = most.max(least);
                break;
            }
        }
    }
    wall <= NARROW * most
}

/// The widest way from one of `feeders` to each voxel, and of ways that are as wide the one that
/// keeps to the thickest metal. The pull is up.
fn spread(g: &Grid, feeders: &[Feeder]) -> Vec<Option<Step>> {
    let offs = offsets();
    let mut steps: Vec<Option<Step>> = vec![None; g.len()];
    let mut heap = BinaryHeap::new();
    for (feeder, f) in feeders.iter().enumerate() {
        // The middle of the section that the feeder stands on.
        let Some(id) = voxel(g, sub(f.at, [0.0, 0.0, f.section / 2.0])) else {
            continue;
        };
        let wide = g.thickness(id);
        steps[id] = Some(Step {
            wide,
            cost: 0.0,
            to: id,
            feeder,
        });
        heap.push(Next {
            wide,
            cost: Item(0.0, id),
        });
    }
    while let Some(Next { wide, cost }) = heap.pop() {
        let Item(cost, id) = cost;
        let Some(here) = steps[id].filter(|s| s.wide == wide && s.cost == cost) else {
            continue;
        };
        for (j, l) in g.neighbours(id, &offs) {
            let t = g.thickness(j);
            let next = Step {
                wide: wide.min(t),
                cost: cost + l / (t * t),
                to: id,
                feeder: here.feeder,
            };
            let better =
                |s: Step| next.wide > s.wide || (next.wide == s.wide && next.cost < s.cost);
            if t > 0.0 && steps[j].is_none_or(better) {
                steps[j] = Some(next);
                heap.push(Next {
                    wide: next.wide,
                    cost: Item(next.cost, j),
                });
            }
        }
    }
    steps
}
