//! The 2D lathe check: the insert shape is moved along each posted move and
//! compared with the turned profile of the part. Two findings:
//!
//! - gouge: the insert goes into the profile (deeper than the tolerance);
//!   a rapid move that does it is a rapid gouge;
//! - leftover: a point of the profile inside the operation's window that no
//!   feed move of the operation comes within the stock to leave plus the
//!   tolerance of. It is reported at the feed move that comes nearest.
//!
//! Source: our own design (docs/clcheck-lathe.md). The profile is sampled
//! (`pitch`) and each move is sampled (`step`); the depth of the profile
//! point in the insert is a lower bound of the true overcut, equal on a flat
//! surface.

use serde::Deserialize;

use super::nc::{Kind as MoveKind, Op};
use super::profile::Profile;
use super::tool::{Insert, P2};

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Tolerances {
    /// Depth into the profile that is a finding, mm (also the limit of a
    /// rapid move).
    pub gouge: f64,
    /// Longest step of the tip between samples, mm.
    pub step: f64,
    /// Longest gap between profile samples, mm.
    pub pitch: f64,
}

impl Default for Tolerances {
    fn default() -> Self {
        Tolerances {
            gouge: 0.01,
            step: 0.05,
            pitch: 0.05,
        }
    }
}

impl Tolerances {
    pub fn validate(&self) -> Result<(), String> {
        for (n, x) in [
            ("gouge", self.gouge),
            ("step", self.step),
            ("pitch", self.pitch),
        ] {
            if !x.is_finite() || x <= 0.0 {
                return Err(format!(
                    "tolerance {n} must be finite and greater than 0, not {x}"
                ));
            }
        }
        Ok(())
    }
}

/// `deny_unknown_fields` does not work with `flatten`; the insert's own
/// fields are checked by `Insert`.
#[derive(Debug, Clone, Deserialize)]
pub struct ToolSpec {
    pub name: String,
    /// The T word of the program for this tool (T0101 is 101), if checked.
    pub tcode: Option<u32>,
    #[serde(flatten)]
    pub insert: Insert,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OpSpec {
    /// The operation name of the program's `(OPERATION: ...)` comment.
    pub name: String,
    /// The name of a tool of the case (not needed when `skip` is set).
    #[serde(default)]
    pub tool: String,
    /// Why the operation is not checked (its insert has no shape in this
    /// check, such as a thread insert). The report says so.
    pub skip: Option<String>,
    /// The operation's own path tolerance, mm: a dip this deep is allowed,
    /// and a leftover below it is not reported.
    #[serde(default = "default_tolerance")]
    pub tolerance: f64,
    /// Radial stock the operation leaves, mm.
    #[serde(default)]
    pub leave: f64,
    /// The part of the profile the operation is meant to cut: Z range and
    /// radius range, both optional (the whole profile otherwise).
    pub z: Option<[f64; 2]>,
    pub r: Option<[f64; 2]>,
}

fn default_tolerance() -> f64 {
    0.05
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Kind {
    Gouge,
    RapidGouge,
    Leftover,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Finding {
    pub kind: Kind,
    pub op: String,
    pub line: usize,
    /// Gouge: the tip of the insert (r, z). Leftover: the profile point.
    pub at: P2,
    /// Gouge: mm into the profile. Leftover: mm beyond stock to leave.
    pub depth: f64,
    pub count: usize,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Stats {
    pub ops: usize,
    pub moves: usize,
    pub samples: usize,
    pub profile_points: usize,
    /// Profile points in a window that the insert cannot reach (not findings).
    pub unreachable: usize,
    /// Smallest distance from a feed sample to the profile, mm (negative: into it).
    pub min_margin: f64,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Output {
    pub findings: Vec<Finding>,
    /// Operations or moves that were not checked, and why.
    pub notes: Vec<String>,
    /// An operation or a move was left out: see `notes`.
    pub incomplete: bool,
    /// Why the reader refused a line, if it did: only the moves before it count.
    pub refused: Option<String>,
    pub stats: Stats,
}

/// Most sample-by-profile-point distance evaluations of one run.
const BUDGET: f64 = 4.0e9;

pub fn run(
    ops: &[Op],
    specs: &[OpSpec],
    tools: &[ToolSpec],
    profile: &Profile,
    tol: &Tolerances,
) -> Result<Output, String> {
    tol.validate()?;
    if profile.length() / tol.pitch > 1.0e7 {
        return Err("profile pitch is too small: too many profile points".into());
    }
    let pts = profile.sample(tol.pitch);
    let mut out = Output {
        stats: Stats {
            min_margin: f64::INFINITY,
            profile_points: pts.len(),
            ..Stats::default()
        },
        ..Output::default()
    };
    for s in specs {
        if !ops.iter().any(|o| o.name == s.name) {
            return Err(format!("case operation {:?} is not in the program", s.name));
        }
    }
    for op in ops {
        let spec = specs
            .iter()
            .find(|s| s.name == op.name)
            .ok_or_else(|| format!("program operation {:?} has no case data", op.name))?;
        if let Some(why) = &spec.skip {
            out.incomplete = true;
            out.notes
                .push(format!("operation {:?} not checked: {why}", op.name));
            continue;
        }
        let tool = tools.iter().find(|t| t.name == spec.tool).ok_or_else(|| {
            format!(
                "operation {:?}: no tool {:?} in the case",
                op.name, spec.tool
            )
        })?;
        tool.insert.validate()?;
        if !spec.tolerance.is_finite() || spec.tolerance < 0.0 || !spec.leave.is_finite() {
            return Err(format!(
                "operation {:?}: tolerance and leave must be finite, tolerance 0 or more",
                op.name
            ));
        }
        if let (Some(want), Some(got)) = (tool.tcode, op.tool)
            && want != got
        {
            return Err(format!(
                "operation {:?} calls T{got:04}, the case expects T{want:04} ({})",
                op.name, tool.name
            ));
        }
        if op.threaded {
            out.incomplete = true;
            out.notes.push(format!(
                "operation {:?}: threading (G32) moves are not checked",
                op.name
            ));
        }
        check_op(op, spec, &tool.insert, (profile, &pts), tol, &mut out)?;
    }
    out.findings.sort_by_key(|f| (f.kind, f.line));
    if out.stats.min_margin.is_infinite() {
        out.stats.min_margin = 0.0;
    }
    Ok(out)
}

/// The points of a move to test: its end only when the start is unknown,
/// otherwise points at most `step` apart after the start.
fn samples(op: &Op, step: f64) -> Vec<(P2, usize)> {
    let mut v = Vec::new();
    for (i, m) in op.moves.iter().enumerate() {
        match m.from {
            None => v.push((m.to, i)),
            Some(a) => {
                let len = (m.to[0] - a[0]).hypot(m.to[1] - a[1]);
                let n = (len / step).ceil().max(1.0) as usize;
                for k in 1..=n {
                    let t = k as f64 / n as f64;
                    v.push((
                        [a[0] + (m.to[0] - a[0]) * t, a[1] + (m.to[1] - a[1]) * t],
                        i,
                    ));
                }
            }
        }
    }
    v
}

fn in_window(p: P2, spec: &OpSpec) -> bool {
    let within =
        |v: f64, w: Option<[f64; 2]>| w.is_none_or(|[lo, hi]| v >= lo - 1e-9 && v <= hi + 1e-9);
    within(p[1], spec.z) && within(p[0], spec.r)
}

fn check_op(
    op: &Op,
    spec: &OpSpec,
    insert: &Insert,
    (profile, pts): (&Profile, &[P2]),
    tol: &Tolerances,
    out: &mut Output,
) -> Result<(), String> {
    let path_len: f64 = op
        .moves
        .iter()
        .filter_map(|m| m.from.map(|a| (m.to[0] - a[0]).hypot(m.to[1] - a[1])))
        .sum();
    let est = path_len / tol.step + op.moves.len() as f64;
    if est * (pts.len() as f64) > BUDGET {
        return Err(format!(
            "operation {:?}: about {est:.0} samples by {} profile points is too many; raise tolerance step or pitch",
            op.name,
            pts.len()
        ));
    }
    let smp = samples(op, tol.step);
    out.stats.ops += 1;
    out.stats.moves += op.moves.len();
    out.stats.samples += smp.len();
    // Nearest approach of a feed sample to each profile point, and the move.
    let mut near: Vec<(f64, usize)> = vec![(f64::INFINITY, usize::MAX); pts.len()];
    let mut gouge: Vec<Option<Finding>> = vec![None; op.moves.len()];
    for &(tip, mi) in &smp {
        let mv = &op.moves[mi];
        let feed = mv.kind == MoveKind::Feed;
        let mut worst = f64::INFINITY;
        for (j, p) in pts.iter().enumerate() {
            let d = insert.sdf([p[0] - tip[0], p[1] - tip[1]]);
            if d < worst {
                worst = d;
            }
            if feed && d < near[j].0 {
                near[j] = (d, mi);
            }
        }
        if feed {
            out.stats.min_margin = out.stats.min_margin.min(worst);
        }
        let depth = -worst;
        let limit = if feed {
            tol.gouge.max(spec.tolerance)
        } else {
            tol.gouge
        };
        if depth > limit {
            let f = gouge[mi].get_or_insert(Finding {
                kind: if feed { Kind::Gouge } else { Kind::RapidGouge },
                op: op.name.clone(),
                line: mv.line,
                at: tip,
                depth,
                count: 0,
            });
            f.count += 1;
            if depth > f.depth {
                f.depth = depth;
                f.at = tip;
            }
        }
    }
    out.findings.extend(gouge.into_iter().flatten());
    if !op.moves.iter().any(|m| m.kind == MoveKind::Feed) {
        out.incomplete = true;
        out.notes.push(format!(
            "operation {:?} has no feed move: leftover not checked",
            op.name
        ));
        return Ok(());
    }
    let mut left: Vec<Option<Finding>> = vec![None; op.moves.len()];
    let outline = insert.outline(360);
    let mut unreachable: Vec<P2> = Vec::new();
    for (p, &(d, mi)) in pts.iter().zip(&near) {
        if !in_window(*p, spec) || d <= spec.leave + spec.tolerance {
            continue;
        }
        // Material that no gouge-free position of this insert can touch (an
        // inside corner smaller than the nose radius) is not a leftover.
        if !reachable(*p, insert, &outline, pts, profile, tol.gouge) {
            unreachable.push(*p);
            continue;
        }
        let depth = d - spec.leave;
        let f = left[mi].get_or_insert(Finding {
            kind: Kind::Leftover,
            op: op.name.clone(),
            line: op.moves[mi].line,
            at: *p,
            depth,
            count: 0,
        });
        f.count += 1;
        if depth > f.depth {
            f.depth = depth;
            f.at = *p;
        }
    }
    out.findings.extend(left.into_iter().flatten());
    if let Some(p) = unreachable.first() {
        out.stats.unreachable += unreachable.len();
        out.notes.push(format!(
            "operation {:?}: {} profile points (first at r {:.3} z {:.3}) are inside corners that the insert cannot reach; not a leftover",
            op.name,
            unreachable.len(),
            p[0],
            p[1]
        ));
    }
    Ok(())
}

/// Whether some position of the insert that does not go into the profile (by
/// more than `slack`) has its outline on `p`. The positions tried put each
/// outline point on `p`.
fn reachable(
    p: P2,
    insert: &Insert,
    outline: &[P2],
    pts: &[P2],
    profile: &Profile,
    slack: f64,
) -> bool {
    // The mean of the outline is a point of the insert (it is convex), so
    // an insert that touches no profile point and has it outside the
    // material is wholly in free space.
    let n = outline.len() as f64;
    let mean = [
        outline.iter().map(|b| b[0]).sum::<f64>() / n,
        outline.iter().map(|b| b[1]).sum::<f64>() / n,
    ];
    outline.iter().any(|b| {
        let t = [p[0] - b[0], p[1] - b[1]];
        pts.iter()
            .all(|q| insert.sdf([q[0] - t[0], q[1] - t[1]]) >= -slack)
            && !profile.contains([mean[0] + t[0], mean[1] + t[1]])
    })
}

#[cfg(test)]
#[path = "check_tests.rs"]
mod tests;
