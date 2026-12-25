//! The multi-axis checks: at each sampled tool pose, the cutting flutes
//! against the part (gouge), the shank and holder against the part and the
//! stock (holder touch), and the whole assembly against the fixtures
//! (fixture touch). Nearby samples of one block and obstacle are merged into
//! one finding at the NC line. Source: our own design (docs/clcheck-multiaxis.md).

use std::collections::BTreeMap;
use std::time::Instant;

use serde::Serialize;

use super::interp::{self, Limits};
use super::kin::Kinematics;
use super::program::Waypoint;
use super::shapes::{self, Assembly, Obstacle};
use crate::error::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// The flutes are inside the part by more than the gouge tolerance.
    Gouge,
    /// The shank or holder is within the clearance of the part.
    HolderPart,
    /// The shank or holder is within the clearance of the uncut stock.
    HolderStock,
    /// Any part of the tool assembly is within the clearance of a fixture.
    FixtureTouch,
}

/// The fixed solids of the setup, in the part frame.
pub struct Scene {
    pub part: Obstacle,
    /// The uncut stock: material that earlier cuts may have removed, so a
    /// holder touch on it is a warning to look at, not a proof.
    pub stock: Option<Obstacle>,
    pub fixtures: Vec<(String, Obstacle)>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tolerances {
    /// How deep the flutes may be inside the part, mm.
    pub gouge: f64,
    /// How close the holder, shank or tool may come to a fixture, the holder
    /// to the part or stock, mm.
    pub clearance: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Finding {
    pub kind: Kind,
    /// NC line (1-based) of the block.
    pub line: usize,
    pub op: String,
    /// The move is a rapid.
    pub rapid: bool,
    /// The obstacle: `part`, `stock` or the fixture's name.
    pub obstacle: String,
    /// The piece of the tool: `flutes`, `shank` or `holder`.
    pub piece: String,
    /// The worst depth, mm: inside the part for a gouge; the clearance minus
    /// the gap for the others.
    pub depth: f64,
    /// Tip and axis of the worst sample.
    pub tip: [f64; 3],
    pub axis: [f64; 3],
    pub samples: usize,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Stats {
    pub moves: usize,
    pub poses: usize,
    pub seconds: f64,
    /// The factor by which the sampling was coarsened to fit the budget.
    pub coarsened: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Output {
    pub findings: Vec<Finding>,
    pub stats: Stats,
    /// Why the reader refused a line of the program, if it did: the findings
    /// are of the moves before that line only.
    pub refused: Option<String>,
}

impl Output {
    /// The output of a program that was read to its end, or why it was not.
    pub fn whole(self) -> Result<Self, Error> {
        match self.refused {
            Some(why) => Err(Error::Program(why)),
            None => Ok(self),
        }
    }
}

/// Total pose samples for `lim`.
pub fn count(w: &[Waypoint], lim: &Limits) -> usize {
    w.iter()
        .map(|m| m.from.as_ref().map_or(1, |f| interp::steps(f, &m.to, lim)))
        .sum()
}

/// The limits to run with: `lim` as is when it fits `budget` poses, else
/// coarsened (tolerance and tip step grown together) until it fits. The
/// factor is returned so that a report never hides it. This is the bounded
/// check of a pre-merge lane.
pub fn plan(w: &[Waypoint], lim: Limits, budget: usize) -> Result<(Limits, Option<f64>), Error> {
    if count(w, &lim) <= budget {
        return Ok((lim, None));
    }
    let mut f = 1.0;
    for _ in 0..60 {
        f *= 1.25;
        let l = Limits {
            tolerance: lim.tolerance * f,
            max_step: lim.max_step * f,
            reach: lim.reach,
        };
        if count(w, &l) <= budget {
            return Ok((l, Some(f)));
        }
    }
    Err(Error::Check(format!(
        "the program needs more than {budget} poses even at {f:.0}x coarser sampling"
    )))
}

/// How far inside the clearance `c` is from `o` (clearance minus the gap),
/// or none when it is at least the clearance away.
fn within(
    c: &shapes::Component,
    at: &parry3d::math::Pose,
    o: &Obstacle,
    clearance: f64,
) -> Result<Option<f64>, Error> {
    Ok(c.gap(at, o, clearance)?
        .filter(|g| *g < clearance)
        .map(|g| clearance - g))
}

type Key = (Kind, usize, String, String);

pub fn run(
    w: &[Waypoint],
    kin: &Kinematics,
    tool: &Assembly,
    scene: &Scene,
    tol: &Tolerances,
    lim: &Limits,
) -> Result<Output, Error> {
    let t0 = Instant::now();
    let mut found: BTreeMap<Key, Finding> = BTreeMap::new();
    let mut poses = 0;
    for m in w {
        for s in interp::samples(m, kin, lim) {
            poses += 1;
            let at = shapes::world(&s.pose);
            let mut hit = |kind, obstacle: &str, piece: &str, depth: f64| {
                let key = (kind, s.line, obstacle.to_string(), piece.to_string());
                let f = found.entry(key).or_insert_with(|| Finding {
                    kind,
                    line: s.line,
                    op: m.op.clone(),
                    rapid: s.rapid,
                    obstacle: obstacle.into(),
                    piece: piece.into(),
                    depth: f64::MIN,
                    tip: s.pose.tip,
                    axis: s.pose.axis,
                    samples: 0,
                });
                f.samples += 1;
                if depth > f.depth {
                    f.depth = depth;
                    f.tip = s.pose.tip;
                    f.axis = s.pose.axis;
                }
            };
            for c in &tool.parts {
                if c.cutting {
                    let g = c.gap(&at, &scene.part, 0.0)?.map_or(0.0, |g| (-g).max(0.0));
                    let depth = g.max(c.sunk(&at, &scene.part));
                    if depth > tol.gouge {
                        hit(Kind::Gouge, "part", c.name, depth);
                    }
                } else {
                    let solids = [
                        ("part", Some(&scene.part), Kind::HolderPart),
                        ("stock", scene.stock.as_ref(), Kind::HolderStock),
                    ];
                    for (name, o, kind) in solids {
                        let Some(o) = o else { continue };
                        if let Some(d) = within(c, &at, o, tol.clearance)? {
                            hit(kind, name, c.name, d);
                        }
                    }
                }
                for (name, o) in &scene.fixtures {
                    if let Some(d) = within(c, &at, o, tol.clearance)? {
                        hit(Kind::FixtureTouch, name, c.name, d);
                    }
                }
            }
        }
    }
    let mut findings: Vec<Finding> = found.into_values().collect();
    findings.sort_by_key(|f| (f.line, f.kind));
    Ok(Output {
        findings,
        stats: Stats {
            moves: w.len(),
            poses,
            seconds: t0.elapsed().as_secs_f64(),
            coarsened: None,
        },
        refused: None,
    })
}

#[cfg(test)]
#[path = "check_tests.rs"]
mod tests;
