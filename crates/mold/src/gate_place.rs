//! Where `mold make` puts the edge gate (CamCraftLabs#578): candidates on the parting line at the
//! four sides of the part, scored by the wall the melt enters (gate into the thickest section),
//! the flow length over the wall against the material's flow ratio, the part's long axis (fill
//! one way along the length) and the longest flow path; a face the user marks cosmetic takes no
//! gate, and the user can name the side or the point. Provenance: our own code on the rules of
//! Menges (How to Make Injection Molds, 3rd ed., 5.7.1 pp. 156-157), Jones (The Mould Design
//! Guide, pp. 355-364), Rees and Catoen (Selecting Injection Molds, pp. 46-47) and Dangel
//! (Injection Molds for Beginners, pp. 92-100), in our own words; the weights are our own.

use crate::gate_side::{Line, Side, first_hit, line, mid};
use crate::make_checks::inside;
use crate::mesh::Tri;
use machinability::brep::Brep;
use machinability::geom::V;
use serde::Serialize;

pub use crate::gate_side::SIDES;

/// The user's gate: a side (its best candidate) or a point on the parting line.
#[derive(Debug, Clone, PartialEq)]
pub enum GateChoice {
    Side(Side),
    Near([f64; 2]),
}

impl GateChoice {
    /// Reads `-x`, `+x`, `-y`, `+y` or `X,Y` (mm, in the part's frame).
    pub fn parse(text: &str) -> Result<GateChoice, String> {
        if let Some(s) = Side::parse(text) {
            return Ok(GateChoice::Side(s));
        }
        let n: Vec<f64> = text
            .split(',')
            .map(|x| x.trim().parse::<f64>())
            .collect::<Result<_, _>>()
            .map_err(|_| format!("--gate-at '{text}': use -x, +x, -y, +y or X,Y in mm"))?;
        match n.as_slice() {
            [x, y] if x.is_finite() && y.is_finite() => Ok(GateChoice::Near([*x, *y])),
            _ => Err(format!(
                "--gate-at '{text}': use -x, +x, -y, +y or X,Y in mm"
            )),
        }
    }
}

/// One place the gate can go, with what was measured there.
#[derive(Debug, Clone, Serialize)]
pub struct Candidate {
    pub side: Side,
    /// On the parting line, in the part's frame (before shrinkage), mm.
    pub at: V,
    /// The face the gate opens into.
    pub face: Option<usize>,
    /// The wall the melt enters: the thinner of the part's height and depth at the gate, mm.
    pub thickness_mm: f64,
    /// Straight from the gate to the farthest point of the part, mm (as MOLD-FLOW).
    pub flow_mm: f64,
    /// `flow_mm` over the nominal wall.
    pub flow_ratio: f64,
    pub cosmetic: bool,
}

/// Flow fronts that meet behind a hole: a weld-line risk (an estimate, not a fill simulation).
#[derive(Debug, Clone, Serialize)]
pub struct WeldLine {
    /// The middle of the hole and its size across, on the flow plane, mm.
    pub hole: [f64; 2],
    pub hole_mm: f64,
    /// Where the fronts meet first, and where the line leaves the part.
    pub from: [f64; 2],
    pub to: [f64; 2],
}

/// The chosen gate, why, the next best places and the weld-line risks.
#[derive(Debug, Clone, Serialize)]
pub struct GatePlace {
    pub chosen: Candidate,
    pub by_user: bool,
    /// The material's flow ratio at production pressure, when a source gives one.
    pub flow_limit: Option<f64>,
    pub reason: String,
    /// Up to two more candidates, best first, with their numbers.
    pub others: Vec<Candidate>,
    pub weld_lines: Vec<WeldLine>,
}

/// What the choice reads.
pub struct Input<'a> {
    pub brep: &'a Brep,
    pub tris: &'a [Tri],
    pub parting: f64,
    /// The gate depth, mm: candidates are part points from the parting plane to this above it.
    pub depth: f64,
    /// The nominal wall, mm (the flow ratio's wall, as MOLD-FLOW).
    pub wall: f64,
    pub flow_limit: Option<f64>,
    pub cosmetic: &'a [usize],
    pub choice: Option<&'a GateChoice>,
}

/// The longest straight flow path from `at` to a point of the part.
fn flow_mm(tris: &[Tri], at: V) -> f64 {
    tris.iter()
        .flatten()
        .map(|q| machinability::geom::len(machinability::geom::sub(*q, at)))
        .fold(0.0, f64::max)
}

/// A candidate at `at` (world) on the line of `side`, or None when no wall is behind it.
fn candidate(i: &Input, l: &Line, at: V) -> Option<Candidate> {
    let s = l.side;
    let q = s.local(at);
    let probe = s.world([q[0] + 0.2, q[1], l.z]);
    if !inside(i.tris, probe) {
        return None;
    }
    let up = first_hit(i.brep, probe, [0.0, 0.0, 1.0])?.0;
    let down = first_hit(i.brep, probe, [0.0, 0.0, -1.0])?.0;
    let into = first_hit(i.brep, probe, s.world([1.0, 0.0, 0.0]))?.0;
    let (out, face) = first_hit(i.brep, probe, s.world([-1.0, 0.0, 0.0]))?;
    let t = (up + down).min(into + out);
    if !(t.is_finite() && t > 1e-6) {
        return None;
    }
    let flow = flow_mm(i.tris, at);
    Some(Candidate {
        side: s,
        at,
        face: Some(face),
        thickness_mm: t,
        flow_mm: flow,
        flow_ratio: flow / i.wall,
        cosmetic: i.cosmetic.contains(&face),
    })
}

/// The candidates of one side: the middle of its extreme edge (where the gate went before
/// CamCraftLabs#578), then points at a sixth of the edge apart on a side longer than 6 mm.
fn side_candidates(i: &Input, l: &Line) -> Vec<Candidate> {
    let mut out: Vec<Candidate> = candidate(i, l, mid(l, i.tris)).into_iter().collect();
    if l.y1 - l.y0 > 6.0 {
        for k in [1.0, 2.0, 4.0, 5.0] {
            let y = l.y0 + (l.y1 - l.y0) * k / 6.0;
            out.extend(candidate(i, l, l.side.world([l.first[0], y, i.parting])));
        }
    }
    out
}

fn lines(i: &Input) -> Vec<Line> {
    let top = i.parting + i.depth;
    SIDES
        .iter()
        .filter_map(|s| line(i.brep, i.parting, top, *s))
        .collect()
}

/// The cavity vent's point: the middle of the extreme edge of `side` (the side across from the
/// gate), as the gate's middle candidate is found.
pub fn vent(brep: &Brep, tris: &[Tri], p: f64, top: f64, side: Side) -> Option<V> {
    line(brep, p, top, side).map(|l| mid(&l, tris))
}

/// The user's point: on the side line nearest to it, within 1 mm of that side's outermost edge.
fn near(i: &Input, ls: &[Line], xy: [f64; 2]) -> Result<Candidate, String> {
    let mut best: Option<(f64, &Line, f64)> = None;
    for l in ls {
        let q = l.side.local([xy[0], xy[1], i.parting]);
        let off_end = (l.y0 - q[1]).max(q[1] - l.y1).max(0.0);
        let d = (q[0] - l.first[0]).hypot(off_end);
        if best.is_none_or(|b| d < b.0) {
            best = Some((d, l, q[1].clamp(l.y0, l.y1)));
        }
    }
    let (d, l, y) = best.ok_or("mold make: the part has no side at the parting plane")?;
    if d > 1.0 {
        return Err(format!(
            "--gate-at {:.3},{:.3}: the point is {d:.2} mm off the outermost edge of a side at the parting plane; give a point on that edge, or a side (-x, +x, -y, +y)",
            xy[0], xy[1]
        ));
    }
    candidate(i, l, l.side.world([l.first[0], y, i.parting])).ok_or(format!(
        "--gate-at {:.3},{:.3}: there is no wall of the part behind that point",
        xy[0], xy[1]
    ))
}

/// The ranking key: within the flow limit, thick (within 5 % of the thickest), on an end of the
/// long axis, short flow path (0.1 mm steps), then the order of the candidates.
fn key(
    c: &Candidate,
    lim: Option<f64>,
    tmax: f64,
    long: Option<bool>,
) -> (bool, bool, i64, bool, i64) {
    let over = lim.is_some_and(|l| c.flow_ratio > l);
    let thin = c.thickness_mm < tmax - (0.05 * tmax).max(0.01);
    let t = if thin {
        -(c.thickness_mm * 100.0).round() as i64
    } else {
        0
    };
    let off_axis = long.is_some_and(|x_long| x_long != c.side.along_x());
    (over, thin, t, off_axis, (c.flow_mm * 10.0).round() as i64)
}

/// Chooses the gate.
pub fn choose(i: &Input) -> Result<GatePlace, String> {
    if i.tris.is_empty() {
        return Err("mold make: the part has no triangles, so no gate can be placed".into());
    }
    if !(i.wall.is_finite() && i.wall > 0.0) {
        return Err(
            "mold make: the part's wall is not above zero, so no gate can be placed".into(),
        );
    }
    for f in i.cosmetic {
        if !i.brep.faces.iter().any(|x| x.id == *f) {
            return Err(format!("--cosmetic F{f}: the part has no face {f}"));
        }
    }
    let ls = lines(i);
    let all: Vec<Candidate> = ls.iter().flat_map(|l| side_candidates(i, l)).collect();
    let (lo, hi) = i.brep.bbox();
    let (ex, ey) = (hi[0] - lo[0], hi[1] - lo[1]);
    let long = (ex > 1.05 * ey)
        .then_some(true)
        .or((ey > 1.05 * ex).then_some(false));
    let rank = |pool: Vec<Candidate>| {
        let any_ok = pool
            .iter()
            .any(|c| !i.flow_limit.is_some_and(|l| c.flow_ratio > l));
        let tmax = pool
            .iter()
            .filter(|c| !any_ok || !i.flow_limit.is_some_and(|l| c.flow_ratio > l))
            .map(|c| c.thickness_mm)
            .fold(0.0, f64::max);
        let mut v: Vec<(usize, Candidate)> = pool.into_iter().enumerate().collect();
        v.sort_by_key(|(n, c)| (key(c, i.flow_limit, tmax, long), *n));
        v.into_iter().map(|(_, c)| c).collect::<Vec<_>>()
    };
    let (ranked, by_user) = match i.choice {
        None => {
            let open: Vec<Candidate> = all.iter().filter(|c| !c.cosmetic).cloned().collect();
            if open.is_empty() {
                return Err(if all.is_empty() {
                    "mold make: no side of the part at the parting plane has a wall to gate into"
                } else {
                    "mold make: every gate candidate is on a face marked cosmetic; unmark one or give --gate-at"
                }
                .into());
            }
            (rank(open), false)
        }
        Some(GateChoice::Side(s)) => {
            let on: Vec<Candidate> = all.iter().filter(|c| c.side == *s).cloned().collect();
            if on.is_empty() {
                return Err(format!(
                    "--gate-at {}: the part has no wall to gate into on that side",
                    s.label()
                ));
            }
            (rank(on), true)
        }
        Some(GateChoice::Near(xy)) => (vec![near(i, &ls, *xy)?], true),
    };
    let mut ranked = ranked.into_iter();
    let chosen = ranked.next().ok_or("mold make: no gate candidate")?;
    let others: Vec<Candidate> = ranked.take(2).collect();
    let mut reason = crate::gate_weld::reason(i, &chosen, &all, by_user, long);
    let weld_lines =
        crate::gate_weld::weld_lines(i.tris, i.parting + i.wall / 2.0, chosen.at, i.wall);
    if !weld_lines.is_empty() {
        reason.push_str(&format!(
            "; the flow splits round {} hole(s): weld-line risk behind each",
            weld_lines.len()
        ));
    }
    Ok(GatePlace {
        chosen,
        by_user,
        flow_limit: i.flow_limit,
        reason,
        others,
        weld_lines,
    })
}
