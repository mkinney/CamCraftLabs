//! The piece that comes free (CamCraftLabs#1291): when only the outline of a wide opening is cut, a
//! solid piece is left in its middle, and the tool can throw it when the last cut frees it. The
//! same happens to the part itself when one setup cuts its whole outline out of a plate.
//! Provenance: our own geometry: a grid of rays along the tool shows where one sees through the
//! part. The advice is general shop practice and gives no size for tabs.

use crate::brep::Brep;
use crate::cyl::{self, CylGroup};
use crate::geom::{Mesh, V, add, cross, dot, scale, sub, unit};
use crate::hole_cross::MAX_DRILL;
use crate::plan::Setup;
use crate::raygrid::RayGrid;
use crate::settings::Settings;
use crate::sizes::{across, extent, square_to};

/// An opening at least this many tool diameters wide leaves a piece at least as wide as the tool
/// when only its outline is cut. Our own number.
const WIDE: f64 = 3.0;
/// Cells of the grid across the tool, and the most of them along a side of the part.
const FINE: f64 = 6.0;
const MOST: f64 = 200.0;
/// Empty cells round the part.
const PAD: usize = 2;
/// Axes within about 1 degree count as the same direction (as in holdgeo.rs).
const ALIGN: f64 = 0.9998;
/// A wall leans no more than this (sine) from the tool.
const UPRIGHT: f64 = 0.1;

/// What comes free at the end of a setup.
#[derive(Debug, Default, PartialEq)]
pub struct Loose {
    /// The walls of the openings whose middle comes free.
    pub windows: Vec<usize>,
    /// The part itself: the setup cuts its whole outline.
    pub part: bool,
}

/// What comes free in the setup `p`, which comes before the setups `after`. An opening that a later
/// setup along the same line still cuts is not through yet.
pub fn find(brep: &Brep, mesh: &Mesh, p: &Setup, after: &[Setup], s: &Settings) -> Loose {
    let d = p.direction;
    if p.faces.is_empty() {
        return Loose::default();
    }
    let along = after.iter().filter(|q| dot(q.direction, d).abs() > ALIGN);
    let later: Vec<usize> = along.flat_map(|q| q.faces.clone()).collect();
    let last = |walls: &[usize]| !walls.iter().any(|f| later.contains(f));
    let tool = 2.0 * s.tool_min_radius;
    let Some(view) = View::new(brep, mesh, d, tool) else {
        return Loose::default();
    };
    let drilled: Vec<usize> = cyl::groups(brep)
        .iter()
        .filter(|g: &&CylGroup| g.is_hole() && 2.0 * g.radius <= MAX_DRILL)
        .flat_map(|g| g.faces.clone())
        .collect();
    let mut windows: Vec<usize> = view
        .wide(WIDE * tool / 2.0)
        .into_iter()
        .map(|area| view.walls(mesh, area))
        .filter(|w| !w.iter().all(|f| drilled.contains(f)))
        .filter(|w| w.iter().any(|f| p.faces.contains(f)) && last(w))
        .flatten()
        .collect();
    windows.sort_unstable();
    windows.dedup();
    let outline = view.walls(mesh, OUTSIDE);
    let (u, v) = square_to(d);
    let part = !outline.is_empty()
        && outline.iter().all(|f| p.faces.contains(f))
        && last(&outline)
        && extent(brep, d) < across(brep, u, v);
    Loose { windows, part }
}

/// The areas of a [`View`]: the material, the air round the part, and from 2 the openings.
const SOLID: usize = 0;
const OUTSIDE: usize = 1;

/// The part seen along the tool, in square cells.
struct View {
    u: V,
    v: V,
    d: V,
    low: [f64; 2],
    cell: f64,
    n: [usize; 2],
    /// The area of each cell.
    area: Vec<usize>,
    /// The number of areas.
    areas: usize,
}

impl View {
    fn new(brep: &Brep, mesh: &Mesh, d: V, tool: f64) -> Option<View> {
        // The cells lie along the part's own sides, so that they turn with it.
        let own = brep.frame().filter(|f| dot(*f, d).abs() < UPRIGHT);
        let own = own.map(|f| unit(sub(f, scale(d, dot(f, d)))));
        let u = own.unwrap_or_else(|| square_to(d).0);
        let v = cross(d, u);
        let range = |a: V| {
            let all = mesh.tris.iter().flat_map(|t| [t.a, t.b, t.c]);
            let all = all.map(|p| dot(p, a));
            all.fold((f64::MAX, f64::MIN), |(lo, hi), t| (lo.min(t), hi.max(t)))
        };
        let (x, y, z) = (range(u), range(v), range(d));
        let long = (x.1 - x.0).max(y.1 - y.0);
        let cell = (tool / FINE).max(long / MOST);
        if !(cell > 0.0 && cell.is_finite() && long > 0.0) {
            return None;
        }
        let pad = PAD as f64 * cell;
        let count = |(lo, hi): (f64, f64)| ((hi - lo) / cell).ceil() as usize + 2 * PAD;
        let n = [count(x), count(y)];
        let mut view = View {
            u,
            v,
            d,
            low: [x.0 - pad, y.0 - pad],
            cell,
            n,
            area: Vec::new(),
            areas: 0,
        };
        let grid = RayGrid::new(mesh, d);
        let below = scale(d, z.0 - 1.0);
        let open: Vec<bool> = (0..n[0] * n[1])
            .map(|c| !grid.blocked(add(view.middle(c), below)))
            .collect();
        view.name(&open);
        Some(view)
    }

    /// The middle of the cell `c`, on the plane through the origin square to the tool.
    fn middle(&self, c: usize) -> V {
        let at = |i: usize, k: usize| self.low[k] + (i as f64 + 0.5) * self.cell;
        let (x, y) = (at(c / self.n[1], 0), at(c % self.n[1], 1));
        add(scale(self.u, x), scale(self.v, y))
    }

    /// The area at the point `q`; the air round the part when it lies off the grid.
    fn at(&self, q: V) -> usize {
        let index = |a: V, k: usize| {
            let i = ((dot(q, a) - self.low[k]) / self.cell).floor();
            (i >= 0.0 && i < self.n[k] as f64).then_some(i as usize)
        };
        let cell = index(self.u, 0).zip(index(self.v, 1));
        let area = cell.and_then(|(i, j)| self.area.get(i * self.n[1] + j));
        area.copied().unwrap_or(OUTSIDE)
    }

    /// Gives each cell its area. The first cell lies in the padding, so the air round the part is
    /// the first area that is found.
    fn name(&mut self, open: &[bool]) {
        let [rows, columns] = self.n;
        self.area = vec![SOLID; open.len()];
        self.areas = OUTSIDE;
        for first in 0..open.len() {
            if !open[first] || self.area[first] != SOLID {
                continue;
            }
            let mut next = vec![first];
            self.area[first] = self.areas;
            while let Some(c) = next.pop() {
                let (i, j) = (c / columns, c % columns);
                let beside = [
                    (i > 0).then(|| c - columns),
                    (i + 1 < rows).then(|| c + columns),
                    (j > 0).then(|| c - 1),
                    (j + 1 < columns).then(|| c + 1),
                ];
                for c in beside.into_iter().flatten() {
                    if open[c] && self.area[c] == SOLID {
                        self.area[c] = self.areas;
                        next.push(c);
                    }
                }
            }
            self.areas += 1;
        }
    }

    /// The openings that a circle of this radius fits in, to within a cell.
    fn wide(&self, radius: f64) -> Vec<usize> {
        let reach = (radius / self.cell - 1.0).max(0.0);
        let k = reach.floor() as i64;
        let round: Vec<(i64, i64)> = (-k..=k)
            .flat_map(|i| (-k..=k).map(move |j| (i, j)))
            .filter(|(i, j)| ((i * i + j * j) as f64).sqrt() <= reach)
            .collect();
        let [rows, columns] = self.n.map(|n| n as i64);
        let fits = |c: usize, area: usize| {
            let (i, j) = (c as i64 / columns, c as i64 % columns);
            round.iter().all(|(a, b)| {
                let (i, j) = (i + a, j + b);
                let on = (0..rows).contains(&i) && (0..columns).contains(&j);
                on && self.area[(i * columns + j) as usize] == area
            })
        };
        let mut found = vec![false; self.areas];
        for (c, &area) in self.area.iter().enumerate() {
            if area > OUTSIDE && !found[area] && fits(c, area) {
                found[area] = true;
            }
        }
        (0..self.areas).filter(|a| found[*a]).collect()
    }

    /// The faces that stand along the tool and look into `area`.
    fn walls(&self, mesh: &Mesh, area: usize) -> Vec<usize> {
        let mut out: Vec<usize> = mesh
            .tris
            .iter()
            .filter(|t| dot(t.n, self.d).abs() <= UPRIGHT)
            .filter(|t| {
                let middle = scale(add(t.a, add(t.b, t.c)), 1.0 / 3.0);
                self.at(add(middle, scale(t.n, self.cell))) == area
            })
            .map(|t| t.face)
            .collect();
        out.sort_unstable();
        out.dedup();
        out
    }
}
