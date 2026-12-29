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
use crate::mesh::frame;
use crate::voxels::{Grid, Item, offsets};
use machinability::geom::{Mesh, V, add, len, scale, sub};
use std::cmp::Ordering;
use std::collections::BinaryHeap;
use std::f64::consts::TAU;

/// Voxels in the thinnest wall that is asked for, when the part is not too large for it.
const PER_WALL: f64 = 4.0;
/// Metal under this many times the walls beside it is the place where they meet, such as the root
/// of a rib, and no thicker section (our own choice). The largest circle in a T of equal walls is
/// 1.25 times the wall, and 1.75 times with fillets as large as the wall.
const MEET: f64 = 2.0;
/// The directions square to the way in which the walls beside it are looked for.
const SIDES: usize = 16;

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
    /// The thinnest wall that is asked for.
    thinnest: f64,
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
            thinnest,
        })
    }

    /// The thinnest metal from the voxel `id` to `to`, the next one on its way. The place where
    /// walls meet reads as the thickest of these walls.
    fn thick(&mut self, id: usize, to: usize) -> Option<f64> {
        if let Some(known) = self.thick[id] {
            return known;
        }
        let section = self.feeders[self.steps[id]?.feeder].section;
        let (p, q) = (self.grid.centre(id), self.grid.centre(to));
        let measured = if parted(&self.mesh, p, q) {
            None
        } else {
            narrowest(&self.mesh, p, q).map(|(_, t)| {
                let thick = t.min(along_axes(&self.mesh, p));
                // On a rib that is its height, so the voxels tell how large a circle fits. They
                // read one voxel more than there is.
                let fits = thick.min(self.grid.thickness(id) - self.grid.h);
                // Thinner metal is no thicker section for any wall that is asked for, and where
                // the feeder's own section fits, the metal is the feeder's.
                if thick < self.thinnest / NARROW || fits >= NARROW * section {
                    return thick;
                }
                match self.beside(id, fits) {
                    Some(wall) if fits < MEET * wall => thick.min(wall),
                    _ => thick,
                }
            })
        };
        self.thick[id] = Some(measured);
        measured
    }

    /// The thickest metal at `aside` mm from the voxel `id`, square to its way. Along a rib on a
    /// plate that is the plate or the rib, not the root of the rib. None when there is metal on one
    /// side only, such as in a block at the end of a plate: no walls meet there.
    fn beside(&self, id: usize, aside: f64) -> Option<f64> {
        let p = self.grid.centre(id);
        let mut ahead = id;
        while let Some(step) = self.steps[ahead].filter(|s| s.to != ahead) {
            ahead = step.to;
            if len(sub(self.grid.centre(ahead), p)) >= aside {
                break;
            }
        }
        let (u, v, _) = frame(sub(self.grid.centre(ahead), p)).ok()?;
        let mut sides = Vec::new();
        for k in 0..SIDES {
            let (s, c) = (TAU * k as f64 / SIDES as f64).sin_cos();
            let q = add(p, scale(add(scale(u, c), scale(v, s)), aside));
            if self.grid.at(q).is_some()
                && let Some((_, t)) = narrowest(&self.mesh, q, q)
            {
                sides.push((k, t.min(along_axes(&self.mesh, q))));
            }
        }
        // Two sides at a right angle or more.
        let apart = |a: usize, b: usize| a.abs_diff(b).min(SIDES - a.abs_diff(b)) >= SIDES / 4;
        let meet = sides
            .iter()
            .any(|(a, _)| sides.iter().any(|(b, _)| apart(*a, *b)));
        let thickest = sides.iter().map(|(_, t)| *t).max_by(f64::total_cmp);
        thickest.filter(|_| meet)
    }

    /// The way from the voxel `id` in a wall of `wall` mm to the thick metal that its feeder stands
    /// on, as the length of each step and the thinnest metal of it, and the feeder's section. Thick
    /// metal with a thinner place between it and the feeder is still on the way. None when no way
    /// is found or the surface lies across it.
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

    /// The voxel where the way from `middle`, in the middle of a wall of `wall` mm, starts: the
    /// nearest one within two voxels whose metal is not clearly thinner than the wall. The voxel of
    /// a place beside a step can have its centre in the thinner step, and that of a place at the
    /// side of a plate can have it outside. When all of them are thinner, the nearest one.
    fn start(&mut self, middle: V, wall: f64) -> Option<usize> {
        let h = self.grid.h;
        let mut near = Vec::new();
        for k in 0..125_i32 {
            let o = [k / 25 - 2, k / 5 % 5 - 2, k % 5 - 2].map(|x| f64::from(x) * h);
            if let Some(id) = self.grid.at(add(middle, o)) {
                let c = self.grid.centre(id);
                let far = len(sub(c, middle));
                if far <= 2.0 * h && !parted(&self.mesh, middle, c) {
                    near.push((far, id));
                }
            }
        }
        near.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        let whole = near.iter().map(|(_, id)| *id).find(|&id| {
            let to = self.steps[id].map(|s| s.to);
            to.and_then(|to| self.thick(id, to))
                .is_some_and(|t| t >= NARROW * wall)
        });
        whole.or(near.first().map(|(_, id)| *id))
    }

    /// True when the feed metal reaches the wall of `wall` mm at `p` (outward normal `n`): the way
    /// from the thick metal under its feeder is no longer than `reach` times the feeder's section,
    /// or the metal gets thicker on it early enough and gets clearly thinner nowhere. False, too,
    /// when no way is found.
    pub fn feeds(&mut self, (p, n, wall): (V, V, f64), reach: f64) -> bool {
        let middle = self.square.turn(sub(p, scale(n, wall / 2.0)));
        let start = self.start(middle, wall);
        let Some((way, section)) = start.and_then(|id| self.way_to_thick(id, wall)) else {
            return false;
        };
        let long: f64 = way.iter().map(|(l, _)| l).sum();
        long <= reach * section || thickens(&way, wall, reach * wall, reach * section)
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

/// True when the metal of `way` gets thicker than `wall` early enough and gets clearly thinner
/// nowhere on it. Early enough: the thin run is no longer than the thicker metal after it and the
/// reach `near` of the feeder together, so a short step at the end of a long plate changes nothing.
/// Metal that is only a little thicker counts in part, so that an even taper is judged evenly. A
/// thickness counts when it lasts for `lasting` mm or up to the end of the way, where the thick
/// metal follows: the place where a rib crosses a plate is no thicker section.
fn thickens(way: &[(f64, f64)], wall: f64, lasting: f64, near: f64) -> bool {
    let (mut most, mut thin, mut thicker) = (wall, 0.0, 0.0);
    for (i, (step, thick)) in way.iter().enumerate() {
        if *thick < NARROW * most {
            return false;
        }
        let (mut long, mut least) = (0.0, f64::INFINITY);
        for (l, t) in &way[i..] {
            (long, least) = (long + l, least.min(*t));
            if long >= lasting {
                break;
            }
        }
        most = most.max(least);
        // From 0 at the wall itself to 1 where the metal is clearly thicker.
        let share = ((most / wall - 1.0) / (1.0 / NARROW - 1.0)).min(1.0);
        thicker += share * step;
        thin += (1.0 - share) * step;
    }
    thin <= thicker + near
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
