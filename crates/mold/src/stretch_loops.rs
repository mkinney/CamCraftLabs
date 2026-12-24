//! The loops of silicone round a part for the demolding stretch (stretch.rs, CamCraftLabs#961).
//! The cuts are swept from the far end of the mold to its opening. The pieces of a cut that hang
//! together behind it are one branch of the part: a loop round a branch must let that branch pass,
//! and no other one. Provenance: our own geometry.

use crate::stretch::{LEAST_DEPTH_MM, Neck};
use crate::stretch_section::{
    BESIDE_MM, P, Piece, Sets, WAYS, around, cut, heights, hull, reach, ways,
};
use machinability::geom::V;
use std::collections::BTreeMap;
use std::rc::Rc;

/// The part of one branch in one cut.
struct Step {
    /// The cut, by number and by height.
    k: usize,
    h: f64,
    /// The hull round all pieces of the branch there, its length and how far it reaches.
    ring: Vec<P>,
    hull: f64,
    reach: Vec<f64>,
    /// The shortest loop there that the whole branch must pass: round the pieces that join before
    /// the opening. They must run on to it, or the loop could slip off their end.
    tight: f64,
}

impl Step {
    fn new(k: usize, h: f64, points: Vec<P>, ways: &[P]) -> Step {
        let ring = hull(points);
        let long = around(&ring);
        Step {
            k,
            h,
            reach: reach(&ring, ways),
            ring,
            hull: long,
            tight: long,
        }
    }
}

/// What hangs together behind a cut, from its first cut to the last one before it joins another.
struct Branch {
    steps: Vec<Rc<Step>>,
    /// The first cut at which this is one branch: below it, it is the branches that joined.
    from: usize,
    joined: Option<usize>,
}

/// A neck and the branch that it goes round.
pub(crate) struct Loop {
    pub neck: Neck,
    branch: usize,
    first: usize,
    last: usize,
    /// How far the sections that must pass reach.
    passing: Vec<f64>,
}

/// The cuts of the part, its branches and the necks of their loops.
pub(crate) struct Loops {
    cuts: Vec<(f64, Vec<Piece>)>,
    /// The branch of each piece of each cut.
    of: Vec<Vec<usize>>,
    branches: Vec<Branch>,
    pub necks: Vec<Loop>,
    ways: Vec<P>,
}

/// The pieces of each cut that touch a piece of the cut before: (before, here).
fn links(cuts: &[(f64, Vec<Piece>)], tris: usize) -> Vec<Vec<(usize, usize)>> {
    // The cut and the piece in which each triangle was last seen.
    let mut seen = vec![(usize::MAX, 0); tris];
    let mut out = Vec::with_capacity(cuts.len());
    for (k, (_, pieces)) in cuts.iter().enumerate() {
        let mut found = Vec::new();
        let before = k.checked_sub(1).and_then(|b| cuts.get(b));
        for (j, piece) in pieces.iter().enumerate() {
            for s in piece.outlines.iter().flatten() {
                let (cut, i) = seen[s.tri];
                if cut.wrapping_add(1) == k && cut != usize::MAX && !found.contains(&(i, j)) {
                    found.push((i, j));
                }
            }
            for (i, old) in before.iter().flat_map(|b| b.1.iter().enumerate()) {
                if !found.contains(&(i, j)) && old.meets(piece) {
                    found.push((i, j));
                }
            }
        }
        for (j, piece) in pieces.iter().enumerate() {
            for s in piece.outlines.iter().flatten() {
                seen[s.tri] = (k, j);
            }
        }
        out.push(found);
    }
    out
}

/// What hangs together before each cut, on the way to the opening: a number for each piece that
/// runs on to the opening, the same one for pieces that join there. A loop round one of those that
/// join goes through a closed hole and never comes off.
fn open(cuts: &[(f64, Vec<Piece>)], links: &[Vec<(usize, usize)>]) -> Vec<Vec<Option<usize>>> {
    let mut out: Vec<Vec<Option<usize>>> = cuts.iter().map(|c| vec![None; c.1.len()]).collect();
    if let Some(last) = out.last_mut() {
        *last = (0..last.len()).map(Some).collect();
    }
    for k in (1..cuts.len()).rev() {
        let (here, next) = (cuts[k - 1].1.len(), cuts[k].1.len());
        let mut sets = Sets::new(next + here);
        for j in 0..next {
            if let Some(same) = (0..j).find(|i| out[k][j].is_some() && out[k][*i] == out[k][j]) {
                sets.join(same, j);
            }
        }
        for &(i, j) in &links[k] {
            if out[k][j].is_some() {
                sets.join(j, next + i);
            }
        }
        for (i, o) in out[k - 1].iter_mut().enumerate() {
            // A root is the lowest number of its set: a piece of the next cut, or `i` alone.
            *o = Some(sets.root(next + i)).filter(|r| *r < next);
        }
    }
    out
}

/// The steps of branches that join, as one: where only one of them was cut, its own step.
fn together(branches: &[Branch], parts: &[usize], ways: &[P]) -> Vec<Rc<Step>> {
    let mut at: BTreeMap<usize, Vec<&Rc<Step>>> = BTreeMap::new();
    for s in parts.iter().flat_map(|&b| &branches[b].steps) {
        at.entry(s.k).or_default().push(s);
    }
    let one = |same: Vec<&Rc<Step>>| match same[..] {
        [only] => Rc::clone(only),
        _ => {
            let points = same.iter().flat_map(|s| s.ring.iter().copied()).collect();
            Rc::new(Step::new(same[0].k, same[0].h, points, ways))
        }
    };
    at.into_values().map(one).collect()
}

/// The necks of a branch: runs of cuts that a section behind them stands out over. The part
/// leaves towards greater heights, so the sections behind a cut are the ones below it.
fn necks(branch: usize, b: &Branch) -> Vec<Loop> {
    let mut out: Vec<Loop> = Vec::new();
    let mut open = false;
    let (mut widest, mut reach) = (0.0f64, vec![f64::MIN; WAYS]);
    for c in &b.steps {
        let over = reach.iter().zip(&c.reach).map(|(r, own)| r - own);
        let depth = over.fold(0.0, f64::max);
        // Before the branches joined, a loop round one of them must pass that one only.
        let length = if c.k < b.from { c.hull } else { c.tight };
        // A section that only stands to one side can pass a loop that shifts: 0 at least.
        let pct = ((widest / length - 1.0) * 100.0).max(0.0);
        let deep = depth > LEAST_DEPTH_MM;
        if deep && !open {
            out.push(Loop {
                neck: Neck {
                    stretch_pct: pct,
                    depth_mm: depth,
                    loop_mm: length,
                    passes_mm: widest,
                    from_mm: c.h,
                    to_mm: c.h,
                    faces: Vec::new(),
                    at: [0.0; 3],
                },
                branch,
                first: c.k,
                last: c.k,
                passing: Vec::new(),
            });
        }
        for (r, own) in reach.iter_mut().zip(&c.reach) {
            *r = r.max(*own);
        }
        if let Some(l) = out.last_mut().filter(|_| deep) {
            let n = &mut l.neck;
            n.to_mm = c.h;
            n.depth_mm = n.depth_mm.max(depth);
            if pct > n.stretch_pct {
                (n.stretch_pct, n.loop_mm, n.passes_mm) = (pct, length, widest);
            }
            l.last = c.k;
            l.passing.clone_from(&reach);
        }
        open = deep;
        widest = widest.max(c.hull);
    }
    out
}

impl Loops {
    /// Cuts the triangles, given in the frame of the way out.
    pub fn new(tris: &[[V; 3]]) -> Loops {
        let end = |i: usize, pick: fn(f64, f64) -> f64| tris[i].iter().map(|p| p[2]).reduce(pick);
        let mut low: Vec<(f64, usize)> = (0..tris.len())
            .filter_map(|i| Some((end(i, f64::min)?, i)))
            .collect();
        low.sort_by(|a, b| a.0.total_cmp(&b.0));
        // The triangles that the cut can meet: those that began behind it and go on past it.
        let (mut begun, mut at) = (0, Vec::new());
        let mut cuts = Vec::new();
        for h in heights(tris) {
            let more = low[begun..].iter().take_while(|l| l.0 < h);
            at.extend(more.map(|l| l.1));
            begun = low.partition_point(|l| l.0 < h);
            at.retain(|i| end(*i, f64::max).is_some_and(|top| top >= h));
            let pieces = cut(tris, &at, h);
            if !pieces.is_empty() {
                cuts.push((h, pieces));
            }
        }
        let links = links(&cuts, tris.len());
        let open = open(&cuts, &links);
        let mut l = Loops {
            of: Vec::with_capacity(cuts.len()),
            branches: Vec::new(),
            necks: Vec::new(),
            ways: ways(),
            cuts,
        };
        for k in 0..l.cuts.len() {
            l.sweep(k, &links[k], &open[k]);
        }
        let all = l.branches.iter().enumerate();
        let found = all.flat_map(|(i, b)| necks(i, b)).collect();
        l.necks = l.told_once(found);
        l
    }

    /// Adds cut `k`: its pieces go on with the branches they touch, join them, or start one.
    fn sweep(&mut self, k: usize, links: &[(usize, usize)], open: &[Option<usize>]) {
        let (h, pieces) = &self.cuts[k];
        // Pieces first, then the branches that they touch.
        let mut touched: Vec<usize> = Vec::new();
        let mut pairs = Vec::new();
        for &(i, j) in links {
            let b = self.of[k - 1][i];
            let slot = touched.iter().position(|t| *t == b).unwrap_or_else(|| {
                touched.push(b);
                touched.len() - 1
            });
            pairs.push((j, pieces.len() + slot));
        }
        let mut sets = Sets::new(pieces.len() + touched.len());
        for (a, b) in pairs {
            sets.join(a, b);
        }
        let mut of = vec![0; pieces.len()];
        for g in sets.groups() {
            let (own, old): (Vec<usize>, Vec<usize>) = g.iter().partition(|m| **m < pieces.len());
            let old: Vec<usize> = old.iter().map(|m| touched[m - pieces.len()]).collect();
            let branch = match old[..] {
                [one] => one,
                _ => {
                    let id = self.branches.len();
                    let steps = together(&self.branches, &old, &self.ways);
                    for &b in &old {
                        self.branches[b].joined = Some(id);
                    }
                    self.branches.push(Branch {
                        steps,
                        from: k,
                        joined: None,
                    });
                    id
                }
            };
            let points = own.iter().flat_map(|&j| pieces[j].hull.iter().copied());
            let mut step = Step::new(k, *h, points.collect(), &self.ways);
            let mut run_on: BTreeMap<usize, Vec<P>> = BTreeMap::new();
            for &j in own.iter().filter(|_| own.len() > 1) {
                if let Some(o) = open[j] {
                    run_on.entry(o).or_default().extend(&pieces[j].hull);
                }
            }
            let round = run_on.into_values().map(|p| around(&hull(p)));
            step.tight = round.fold(step.hull, f64::min);
            self.branches[branch].steps.push(Rc::new(step));
            for j in own {
                of[j] = branch;
            }
        }
        self.of.push(of);
    }

    /// True when one of the branches is the other, or a part of it.
    fn related(&self, a: usize, b: usize) -> bool {
        let part_of = |mut a: usize, b: usize| {
            while a < b
                && let Some(up) = self.branches[a].joined
            {
                a = up;
            }
            a == b
        };
        part_of(a.min(b), a.max(b))
    }

    /// Branches that join are looked at alone and together, and the same groove is found twice:
    /// the greater stretch stays, and of equal ones the longer. The order is that of the heights.
    fn told_once(&self, mut found: Vec<Loop>) -> Vec<Loop> {
        let long = |l: &Loop| l.last - l.first;
        // Equal to six decimals is equal: the digits after that are only rounding.
        let pct = |l: &Loop| (l.neck.stretch_pct * 1e6).round();
        found.sort_by(|a, b| pct(b).total_cmp(&pct(a)).then(long(b).cmp(&long(a))));
        let mut out: Vec<Loop> = Vec::new();
        for l in found {
            let told = out.iter().any(|m| {
                let within = m.first <= l.first && l.last <= m.last;
                // Behind the join, each cut that is too narrow for all is so for one of them.
                let before = l.last < self.branches[l.branch].from;
                let over = m.first <= l.last && l.first <= m.last;
                self.related(m.branch, l.branch) && (within || before && over)
            });
            if !told {
                out.push(l);
            }
        }
        out.sort_by(|a, b| a.neck.from_mm.total_cmp(&b.neck.from_mm));
        out
    }

    /// The cut nearest to height `h`.
    fn nearest(&self, h: f64) -> Option<usize> {
        let up = self.cuts.partition_point(|c| c.0 < h);
        let off = |k: &usize| self.cuts.get(*k).map_or(f64::MAX, |c| (c.0 - h).abs());
        let near = [up.saturating_sub(1), up].into_iter();
        near.min_by(|a, b| off(a).total_cmp(&off(b)))
            .filter(|k| *k < self.cuts.len())
    }

    /// The height of the first cut that lies wholly past a face that ends at `h`.
    pub fn past(&self, h: f64) -> f64 {
        let k = self.cuts.partition_point(|c| c.0 < h + BESIDE_MM / 2.0);
        self.cuts.get(k).map_or(h, |c| c.0)
    }

    /// The height of the last cut that lies wholly before a face that begins at `h`.
    pub fn before(&self, h: f64) -> f64 {
        let k = self.cuts.partition_point(|c| c.0 < h - BESIDE_MM / 2.0);
        k.checked_sub(1).map_or(h, |k| self.cuts[k].0)
    }

    /// The branch whose material is at `p`, height `h`.
    pub fn branch_at(&self, p: P, h: f64) -> Option<usize> {
        let k = self.nearest(h)?;
        if let [only] = self.of[k][..] {
            return Some(only);
        }
        let far = self.cuts[k].1.iter().map(|piece| piece.distance(p));
        let near = far.enumerate().min_by(|a, b| a.1.total_cmp(&b.1))?;
        self.of[k].get(near.0).copied()
    }

    /// The necks that hold at height `h`.
    pub fn necks_at(&self, h: f64) -> Vec<usize> {
        let near = 2.0 * BESIDE_MM;
        let there = |n: &Neck| h >= n.from_mm - near && h <= n.to_mm + near;
        let all = 0..self.necks.len();
        all.filter(|i| there(&self.necks[*i].neck)).collect()
    }

    /// The hull of the section that neck `n` goes round at height `h`, for a point `p` of the
    /// surface that belongs to `branch`. None when that neck does not hold the point.
    pub fn ring_at(&self, n: usize, branch: usize, p: P, h: f64) -> Option<&[P]> {
        let l = &self.necks[n];
        let passes = || {
            let mut ways = l.passing.iter().zip(&self.ways);
            ways.all(|(r, w)| p[0] * w[0] + p[1] * w[1] <= r + 2.0 * LEAST_DEPTH_MM)
        };
        if !self.related(branch, l.branch) || !passes() {
            return None;
        }
        self.ring_in(l.branch, self.nearest(h)?.clamp(l.first, l.last))
    }

    /// The hull of the section of `branch`, or of what it has joined, at height `h`.
    pub fn ring_of(&self, branch: usize, h: f64) -> Option<&[P]> {
        self.ring_in(branch, self.nearest(h)?)
    }

    fn ring_in(&self, mut branch: usize, k: usize) -> Option<&[P]> {
        loop {
            let b = self.branches.get(branch)?;
            if let Ok(at) = b.steps.binary_search_by_key(&k, |s| s.k) {
                return Some(&b.steps[at].ring);
            }
            branch = b.joined?;
        }
    }
}
