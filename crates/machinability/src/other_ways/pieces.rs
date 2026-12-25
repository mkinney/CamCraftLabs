//! Simple pieces in one block (CamCraftLabs#1296): two bodies joined by a thin neck, or pieces that
//! meet in an inside corner so that most of the block becomes chips. The part is laid on a grid
//! whose lines are its own flat faces, and cut along the planes of those faces: the pieces are good
//! when each nearly fills a small block of its own.
//! Provenance: our own geometry; the limits are our own.

use super::{CHIPS, OtherWay};
use crate::brep::Brep;
use crate::geom::{Mesh, V, add, cross, dot, scale, sub, unit};
use crate::text::{f1, faces, t, tr};

/// A neck is at most this share of the section of the body on each of its sides.
const NECK: f64 = 0.25;
/// The blocks of the pieces together are smaller than the one block by at least this share: at a
/// neck, and at an inside corner.
const SAVED_NECK: f64 = 0.25;
const SAVED_CORNER: f64 = 0.5;
/// The pieces fill at least this share of their own blocks: they are simple.
const FILLED: f64 = 0.6;
/// More pieces than this are no simple assembly.
const MOST: usize = 4;
/// The least share of the part's volume in a piece.
const LEAST: f64 = 0.03;
/// A piece thinner than this, in mm, has no room for a screw or a pin in its edge.
const THINNEST: f64 = 3.0;
/// Each body beside a neck is at least this many times as thick as the neck.
const BODY: f64 = 2.0;
/// Cells along each side at least, and the most lines of one side.
const CELLS: f64 = 16.0;
const LINES: usize = 90;

/// The part on a grid: `lines[k]` are the cell borders along `axes[k]`.
struct Grid {
    axes: [V; 3],
    lines: [Vec<f64>; 3],
    solid: Vec<bool>,
}

/// One piece: its volume and the corners of its block along the axes of the grid.
struct Piece {
    volume: f64,
    lo: V,
    hi: V,
}

impl Piece {
    fn size(&self) -> V {
        sub(self.hi, self.lo)
    }
    fn thin(&self) -> f64 {
        self.size().into_iter().fold(f64::MAX, f64::min)
    }
    fn block(&self) -> f64 {
        self.size().iter().product()
    }
}

/// A plane to cut along: the axis, and the line of the grid.
type Cut = (usize, usize);

impl Grid {
    fn new(brep: &Brep, mesh: &Mesh) -> Option<Grid> {
        let mut planes: Vec<_> = brep.faces.iter().filter(|f| f.kind == "plane").collect();
        planes.sort_by(|a, b| b.area.total_cmp(&a.area));
        let x = unit(planes.first()?.normal);
        let square = |n: V| dot(unit(n), x).abs() < 1e-3;
        let y = unit(planes.iter().find(|f| square(f.normal))?.normal);
        let axes = [x, y, unit(cross(x, y))];
        let mut lines: [Vec<f64>; 3] = Default::default();
        for (axis, lines) in axes.iter().zip(&mut lines) {
            let points = brep.faces.iter().flat_map(|f| f.vertices.iter());
            let (lo, hi) = points
                .map(|q| dot(*q, *axis))
                .fold((f64::MAX, f64::MIN), |(a, b), t| (a.min(t), b.max(t)));
            let level = planes
                .iter()
                .filter(|f| dot(unit(f.normal), *axis).abs() > 0.9999)
                .filter_map(|f| f.vertices.first())
                .map(|q| dot(*q, *axis));
            let mut at: Vec<f64> = level.chain([lo, hi]).collect();
            at.sort_by(f64::total_cmp);
            at.dedup_by(|a, b| *a - *b < 1e-3);
            let step = (hi - lo) / CELLS;
            for w in at.windows(2) {
                let n = ((w[1] - w[0]) / step).ceil().max(1.0);
                lines.extend((0..n as usize).map(|i| w[0] + (w[1] - w[0]) * i as f64 / n));
            }
            lines.push(hi);
            if lines.len() > LINES {
                return None;
            }
        }
        let mut grid = Grid {
            axes,
            lines,
            solid: Vec::new(),
        };
        grid.fill(mesh);
        Some(grid)
    }

    fn cells(&self) -> [usize; 3] {
        [0, 1, 2].map(|k| self.lines[k].len().saturating_sub(1))
    }

    fn index(&self, c: [usize; 3]) -> usize {
        let n = self.cells();
        (c[0] * n[1] + c[1]) * n[2] + c[2]
    }

    fn width(&self, k: usize, i: usize) -> f64 {
        self.lines[k][i + 1] - self.lines[k][i]
    }

    /// Marks the cells whose middle is inside the part, with one ray through each row of cells.
    fn fill(&mut self, mesh: &Mesh) {
        let n = self.cells();
        let mut solid = vec![false; n[0] * n[1] * n[2]];
        // Not quite the middle, so that a ray does not run along the seam of two triangles.
        let mid = |k: usize, i: usize| self.lines[k][i] + 0.4871 * self.width(k, i);
        let (from, ray) = (self.lines[2][0] - 1.0, self.axes[2]);
        for i in 0..n[0] {
            for j in 0..n[1] {
                let side = add(
                    scale(self.axes[0], mid(0, i)),
                    scale(self.axes[1], mid(1, j)),
                );
                let mut at = from;
                let mut walls = Vec::new();
                while let Some((t, _)) = mesh.hit(add(side, scale(ray, at)), ray) {
                    at += t;
                    walls.push(at);
                    at += 1e-5;
                }
                for k in 0..n[2] {
                    let before = walls.iter().filter(|w| **w < mid(2, k)).count();
                    solid[(i * n[1] + j) * n[2] + k] = before % 2 == 1;
                }
            }
        }
        self.solid = solid;
    }

    /// Every cell with its volume, when it is solid.
    fn each(&self) -> impl Iterator<Item = ([usize; 3], f64)> + '_ {
        let n = self.cells();
        let all = (0..n[0])
            .flat_map(move |i| (0..n[1]).flat_map(move |j| (0..n[2]).map(move |k| [i, j, k])));
        all.filter(|c| self.solid[self.index(*c)])
            .map(|c| (c, (0..3).map(|k| self.width(k, c[k])).product()))
    }

    /// The solid area of each layer of cells along `axis`.
    fn sections(&self, axis: usize) -> Vec<f64> {
        let mut out = vec![0.0; self.cells()[axis]];
        for (c, v) in self.each() {
            out[c[axis]] += v / self.width(axis, c[axis]);
        }
        out
    }

    /// The area that is solid on both sides of a cut, and its least size across.
    fn contact(&self, (axis, line): Cut) -> (f64, f64) {
        let (mut area, mut lo, mut hi) = (0.0, [f64::MAX; 3], [f64::MIN; 3]);
        for (c, v) in self.each().filter(|(c, _)| c[axis] == line) {
            let mut below = c;
            below[axis] -= 1;
            if self.solid[self.index(below)] {
                area += v / self.width(axis, line);
                for k in 0..3 {
                    lo[k] = lo[k].min(self.lines[k][c[k]]);
                    hi[k] = hi[k].max(self.lines[k][c[k] + 1]);
                }
            }
        }
        let across = (0..3).filter(|k| *k != axis).map(|k| hi[k] - lo[k]);
        (area, across.fold(f64::MAX, f64::min))
    }

    /// The pieces that the cuts leave.
    fn pieces(&self, cuts: &[Cut]) -> Vec<Piece> {
        let n = self.cells();
        let mut seen = vec![false; self.solid.len()];
        let mut out = Vec::new();
        for (start, _) in self.each() {
            if std::mem::replace(&mut seen[self.index(start)], true) {
                continue;
            }
            let mut piece = Piece {
                volume: 0.0,
                lo: [f64::MAX; 3],
                hi: [f64::MIN; 3],
            };
            let mut open = vec![start];
            while let Some(c) = open.pop() {
                piece.volume += (0..3).map(|k| self.width(k, c[k])).product::<f64>();
                for k in 0..3 {
                    piece.lo[k] = piece.lo[k].min(self.lines[k][c[k]]);
                    piece.hi[k] = piece.hi[k].max(self.lines[k][c[k] + 1]);
                    // the neighbour above and below, unless a cut runs between
                    let mut steps = Vec::new();
                    if c[k] + 1 < n[k] && !cuts.contains(&(k, c[k] + 1)) {
                        steps.push(c[k] + 1);
                    }
                    if c[k] > 0 && !cuts.contains(&(k, c[k])) {
                        steps.push(c[k] - 1);
                    }
                    for to in steps {
                        let mut d = c;
                        d[k] = to;
                        let i = self.index(d);
                        if self.solid[i] && !std::mem::replace(&mut seen[i], true) {
                            open.push(d);
                        }
                    }
                }
            }
            out.push(piece);
        }
        out
    }

    /// The flat faces in the plane of a cut.
    fn faces_at(&self, brep: &Brep, (axis, line): Cut) -> Vec<usize> {
        let (a, at) = (self.axes[axis], self.lines[axis][line]);
        brep.faces
            .iter()
            .filter(|f| f.kind == "plane" && dot(unit(f.normal), a).abs() > 0.9999)
            .filter(|f| {
                f.vertices
                    .first()
                    .is_some_and(|q| (dot(*q, a) - at).abs() < 2e-3)
            })
            .map(|f| f.id)
            .collect()
    }
}

/// The share of the block that the pieces of `cuts` save, when they are simple pieces.
fn saved(grid: &Grid, cuts: &[Cut], block: f64, volume: f64) -> Option<(f64, Vec<Piece>)> {
    let pieces = grid.pieces(cuts);
    let blocks: f64 = pieces.iter().map(Piece::block).sum();
    let good = (2..=MOST).contains(&pieces.len())
        && pieces
            .iter()
            .all(|p| p.volume >= LEAST * volume && p.thin() >= THINNEST - 1e-3)
        && volume >= FILLED * blocks;
    good.then_some((1.0 - blocks / block, pieces))
}

/// The split that saves the most; `chips` is the share of the block that milling takes away.
pub fn find(brep: &Brep, mesh: &Mesh, chips: f64) -> Option<OtherWay> {
    let grid = Grid::new(brep, mesh)?;
    let volume: f64 = grid.each().map(|(_, v)| v).sum();
    let whole = [0, 1, 2].map(|k| grid.lines[k].last().map_or(0.0, |hi| hi - grid.lines[k][0]));
    let block: f64 = whole.iter().product();
    if volume <= 0.0 || block <= 0.0 {
        return None;
    }
    let mut best: Option<(f64, Vec<Cut>, Vec<Piece>)> = None;
    // `neck`: its thickness, when the cuts are at a neck: two bodies are left, and the neck itself.
    let mut take = |cuts: Vec<Cut>, least: f64, neck: Option<f64>| {
        let bodies = |pieces: &[Piece]| {
            let thick = |t: f64| pieces.iter().filter(|p| p.thin() >= BODY * t).count();
            neck.is_none_or(|t| thick(t) == 2 && pieces.len() == 1 + cuts.len())
        };
        if let Some((s, pieces)) = saved(&grid, &cuts, block, volume)
            && s >= least
            && bodies(&pieces)
            && best.as_ref().is_none_or(|b| s > b.0 + 1e-6)
        {
            best = Some((s, cuts, pieces));
        }
    };
    for axis in 0..3 {
        let sections = grid.sections(axis);
        let inside = 1..grid.cells()[axis];
        let cuts: Vec<Cut> = inside
            .map(|line| (axis, line))
            .filter(|c| !grid.faces_at(brep, *c).is_empty())
            .collect();
        let most = |s: &[f64]| s.iter().copied().fold(0.0, f64::max);
        let touch: Vec<(f64, f64)> = cuts.iter().map(|c| grid.contact(*c)).collect();
        for (i, a) in cuts.iter().enumerate() {
            // An inside corner is a reason only when most of the block becomes chips.
            if chips >= CHIPS {
                take(vec![*a], SAVED_CORNER, None);
            }
            let left = most(&sections[..a.1]);
            if touch[i].0 > NECK * left {
                continue;
            }
            for (j, b) in cuts.iter().enumerate().skip(i) {
                if touch[j].0 <= NECK * most(&sections[b.1..]) {
                    let mut both = vec![*a, *b];
                    both.dedup();
                    take(both, SAVED_NECK, Some(touch[i].1.min(touch[j].1)));
                }
            }
        }
    }
    let (_, cuts, pieces) = best?;
    let mut at: Vec<usize> = cuts.iter().flat_map(|c| grid.faces_at(brep, *c)).collect();
    at.sort_unstable();
    at.dedup();
    let sizes: Vec<String> = pieces
        .iter()
        .map(|p| {
            let mut s = p.size();
            s.sort_by(|a, b| b.total_cmp(a));
            tr!("way.pieces.size", a = f1(s[0]), b = f1(s[1]), c = f1(s[2]))
        })
        .collect();
    let names: Vec<String> = at.iter().map(usize::to_string).collect();
    let detail = [
        tr!("way.pieces.split", faces = faces(&names)),
        tr!("way.pieces.sizes", sizes = sizes.join("; ")),
    ];
    let (what, cost) = (t("way.pieces.what"), t("way.pieces.cost"));
    let mut way = OtherWay::new(
        "pieces",
        what.into(),
        &detail,
        cost.into(),
        &["mill", "saw"],
    );
    way.faces = at;
    Some(way)
}
