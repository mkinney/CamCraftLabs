//! Turns oracle output into findings with the tolerances of the case file:
//! sampled tool tips against drop-cutter Z (gouge, stock to leave), and cut
//! stock vertices against the part (signed distance) and the reachable
//! envelope (leftover). Nearby findings are merged into one region.
//! Source: our own design for this pilot (docs/clcheck-report.md).

use std::collections::HashMap;

use serde::Serialize;

use crate::case::{Case, Tolerances};
use crate::sample::Sample;
use crate::{Move, MoveKind};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// The tool tip is below the part surface (drop-cutter).
    Gouge,
    /// A rapid move goes below the part surface: a collision at rapid feed.
    RapidGouge,
    /// The tool tip is inside the operation's stock-to-leave offset.
    StockToLeave,
    /// The simulated cut stock is inside the part.
    SimGouge,
    /// The simulated cut stock is above the part by more than expected, where
    /// the tools could have reached.
    Leftover,
    /// A posted index angle gives a tool axis that differs from the CL axis
    /// of the same operation.
    AxisMismatch,
}

#[derive(Debug, Clone, Serialize)]
pub struct Finding {
    pub kind: Kind,
    pub op: String,
    /// NC line (1-based) or CL move index; none for simulation findings.
    pub line: Option<usize>,
    /// Where the depth is largest.
    pub at: [f64; 3],
    /// How far past the surface (mm), or, for an axis mismatch, the angle
    /// between the posted and CL tool axes (degrees).
    pub depth: f64,
    /// Samples or vertices in this finding.
    pub count: usize,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct PathStats {
    pub feed_moves: usize,
    pub samples: usize,
    /// Smallest tip Z minus drop-cutter Z over the feed samples (negative: below).
    pub min_margin: f64,
    /// Samples on rapid moves, and their smallest margin.
    pub rapid_samples: usize,
    pub min_rapid_margin: f64,
    /// Samples below the drop-cutter Z at all; below it by more than the
    /// gouge tolerance; and of those, the ones within their operation's own
    /// path tolerance (not findings).
    pub below: usize,
    pub below_tol: usize,
    pub within_op_tolerance: usize,
    /// Feed moves that turn the tool axis while they cut (a part-turning
    /// 4th axis, CamCraftLabs#129): not sampled by the drop-cutter check.
    pub simultaneous_moves: usize,
}

impl PathStats {
    /// Adds the stats of another group of moves (another tool axis).
    pub fn merge(&mut self, o: &PathStats) {
        self.feed_moves += o.feed_moves;
        self.samples += o.samples;
        self.min_margin = self.min_margin.min(o.min_margin);
        self.rapid_samples += o.rapid_samples;
        self.min_rapid_margin = self.min_rapid_margin.min(o.min_rapid_margin);
        self.below += o.below;
        self.below_tol += o.below_tol;
        self.within_op_tolerance += o.within_op_tolerance;
    }
}

/// The grow amounts of an operation's drop-cutter queries: 0 (the tool
/// itself) and, with a stock to leave, `levels` equal steps up to it.
pub fn grow_levels(stock_to_leave: f64, levels: u32) -> Vec<f64> {
    if stock_to_leave <= 0.0 || levels == 0 {
        return vec![0.0];
    }
    (0..=levels)
        .map(|k| stock_to_leave * f64::from(k) / f64::from(levels))
        .collect()
}

/// The grow levels queried for one sample: none beyond the tool itself on
/// a rapid move (a rapid has no stock to leave; any contact is a finding).
pub fn sample_levels(case: &Case, moves: &[Move], s: &Sample, levels: u32) -> Vec<f64> {
    let m = &moves[s.mv];
    if m.kind == MoveKind::Rapid {
        return vec![0.0];
    }
    grow_levels(case.op[m.op].stock_to_leave, levels)
}

/// Path check. `drops[i][k]` is the drop-cutter Z of sample `i` for its
/// operation's tool grown by `grow_levels(..)[k]`. The stock kept at a
/// sample is the largest grow level whose grown tool the tip stays on (the
/// true value is up to one level step more); a gouge is a tip below the
/// tool's own drop-cutter Z by more than the larger of the gouge tolerance
/// and the operation's path tolerance.
pub fn path(
    case: &Case,
    moves: &[Move],
    samples: &[Sample],
    drops: &[Vec<f64>],
    tol: &Tolerances,
) -> Result<(Vec<Finding>, PathStats), String> {
    if drops.len() != samples.len() {
        return Err(format!(
            "oracle returned {} values for {} samples",
            drops.len(),
            samples.len()
        ));
    }
    let mut st = PathStats {
        min_margin: f64::INFINITY,
        min_rapid_margin: f64::INFINITY,
        ..Default::default()
    };
    st.samples = samples.len();
    st.feed_moves = moves.iter().filter(|m| m.kind == MoveKind::Feed).count();
    let mut worst: HashMap<(Kind, usize), Finding> = HashMap::new();
    for (i, s) in samples.iter().enumerate() {
        let m = &moves[s.mv];
        let op = &case.op[m.op];
        let grow = sample_levels(case, moves, s, tol.stock_to_leave_levels);
        let d = &drops[i];
        if d.len() != grow.len() {
            return Err(format!(
                "sample {i}: {} drop values, expected {}",
                d.len(),
                grow.len()
            ));
        }
        let margin = s.p[2] - d[0];
        if m.kind == MoveKind::Rapid {
            st.rapid_samples += 1;
            st.min_rapid_margin = st.min_rapid_margin.min(margin);
            if -margin > tol.gouge {
                let f = worst.entry((Kind::RapidGouge, s.mv)).or_insert(Finding {
                    kind: Kind::RapidGouge,
                    op: op.name.clone(),
                    line: Some(m.line),
                    at: s.p,
                    depth: -margin,
                    count: 0,
                });
                f.count += 1;
                if -margin > f.depth {
                    f.depth = -margin;
                    f.at = s.p;
                }
            }
            continue;
        }
        st.min_margin = st.min_margin.min(margin);
        if margin < 0.0 {
            st.below += 1;
        }
        let mut kept = 0.0;
        for (g, z) in grow.iter().zip(d).skip(1) {
            if s.p[2] < z + g - tol.gouge {
                break;
            }
            kept = *g;
        }
        let hit = if -margin > tol.gouge {
            st.below_tol += 1;
            if -margin > op.tolerance {
                Some((Kind::Gouge, -margin))
            } else {
                st.within_op_tolerance += 1;
                // The dip is allowed, but it removed the whole stock to leave
                // and more: that fault is still reported.
                if op.stock_to_leave > tol.stock_to_leave + 1e-9 {
                    Some((Kind::StockToLeave, op.stock_to_leave - margin))
                } else {
                    None
                }
            }
        } else if op.stock_to_leave - kept > tol.stock_to_leave + 1e-9 {
            Some((Kind::StockToLeave, op.stock_to_leave - kept))
        } else {
            None
        };
        if let Some((kind, depth)) = hit {
            let f = worst.entry((kind, s.mv)).or_insert(Finding {
                kind,
                op: op.name.clone(),
                line: Some(m.line),
                at: s.p,
                depth,
                count: 0,
            });
            f.count += 1;
            if depth > f.depth {
                f.depth = depth;
                f.at = s.p;
            }
        }
    }
    let mut out: Vec<Finding> = worst.into_values().collect();
    out.sort_by_key(|f| (f.kind, f.line));
    Ok((out, st))
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct StockStats {
    pub vertices: usize,
    /// Deepest vertex inside the part, and farthest outside (mm).
    pub max_inside: f64,
    pub max_outside: f64,
    pub gouge_vertices: usize,
    pub leftover_vertices: usize,
    /// Outside by more than stock to leave + tolerance, but below the
    /// reachable envelope: material that the tools cannot reach (expected).
    pub unreachable_vertices: usize,
}

/// One row of the stock oracle: vertex x, y, z, signed distance (> 0 inside
/// the part) and the reachable envelope Z at x, y.
pub fn parse_rows(text: &str) -> Result<Vec<[f64; 5]>, String> {
    let mut out = Vec::new();
    for (i, l) in text.lines().enumerate() {
        if l.trim().is_empty() {
            continue;
        }
        let v: Vec<f64> = l
            .split_whitespace()
            .map(str::parse)
            .collect::<Result<_, _>>()
            .map_err(|e| format!("stock row {}: {e}", i + 1))?;
        let row: [f64; 5] = v
            .try_into()
            .map_err(|_| format!("stock row {}: need 5 values", i + 1))?;
        out.push(row);
    }
    Ok(out)
}

/// Stock check over the cut-stock vertices.
pub fn stock(case: &Case, rows: &[[f64; 5]], tol: &Tolerances) -> (Vec<Finding>, StockStats) {
    let mut st = StockStats {
        vertices: rows.len(),
        ..Default::default()
    };
    let mut hits: Vec<(Kind, [f64; 3], f64)> = Vec::new();
    for r in rows {
        let (p, sd, env) = ([r[0], r[1], r[2]], r[3], r[4]);
        st.max_inside = st.max_inside.max(sd);
        st.max_outside = st.max_outside.max(-sd);
        if sd > tol.sim_gouge {
            st.gouge_vertices += 1;
            hits.push((Kind::SimGouge, p, sd));
        } else if -sd > case.stock_to_leave + tol.leftover {
            if p[2] > env + tol.leftover {
                st.leftover_vertices += 1;
                hits.push((Kind::Leftover, p, -sd - case.stock_to_leave));
            } else {
                st.unreachable_vertices += 1;
            }
        }
    }
    (cluster(hits, tol.cluster), st)
}

/// Merges hits of one kind whose XY cells (of size `cell`) touch.
fn cluster(hits: Vec<(Kind, [f64; 3], f64)>, cell: f64) -> Vec<Finding> {
    let key = |p: [f64; 3]| ((p[0] / cell).floor() as i64, (p[1] / cell).floor() as i64);
    let mut cells: HashMap<(Kind, i64, i64), usize> = HashMap::new();
    let mut parent: Vec<usize> = Vec::new();
    let mut of_hit = Vec::with_capacity(hits.len());
    for (k, p, _) in &hits {
        let (cx, cy) = key(*p);
        let n = cells.len();
        let id = *cells.entry((*k, cx, cy)).or_insert(n);
        if id == parent.len() {
            parent.push(id);
        }
        of_hit.push(id);
    }
    let cell_list: Vec<((Kind, i64, i64), usize)> = cells.iter().map(|(k, v)| (*k, *v)).collect();
    for ((k, cx, cy), id) in cell_list {
        for dx in -1..=1 {
            for dy in -1..=1 {
                if let Some(&other) = cells.get(&(k, cx + dx, cy + dy)) {
                    union(&mut parent, id, other);
                }
            }
        }
    }
    let mut groups: HashMap<usize, Finding> = HashMap::new();
    for (h, (kind, p, depth)) in hits.into_iter().enumerate() {
        let root = find(&mut parent, of_hit[h]);
        let f = groups.entry(root).or_insert(Finding {
            kind,
            op: String::new(),
            line: None,
            at: p,
            depth,
            count: 0,
        });
        f.count += 1;
        if depth > f.depth {
            f.depth = depth;
            f.at = p;
        }
    }
    let mut out: Vec<Finding> = groups.into_values().collect();
    out.sort_by(|a, b| a.kind.cmp(&b.kind).then(b.depth.total_cmp(&a.depth)));
    out
}

fn find(parent: &mut [usize], mut i: usize) -> usize {
    while parent[i] != i {
        parent[i] = parent[parent[i]];
        i = parent[i];
    }
    i
}

fn union(parent: &mut [usize], a: usize, b: usize) {
    let (ra, rb) = (find(parent, a), find(parent, b));
    if ra != rb {
        parent[ra.max(rb)] = ra.min(rb);
    }
}

#[cfg(test)]
#[path = "findings_tests.rs"]
mod tests;
