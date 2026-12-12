//! Cycle time of a run: the path through the planner of `trajectory`, plus dwells,
//! tool changes and spindle starts. Every value comes from the machine file (with its
//! basis and source) or from a fact; when one is missing the time is "not simulated"
//! with the reason. Provenance: our own model (docs/decisions/121-nc-sim-motion.md).

use crate::issue::{Blend, EventKind, MoveKind, Outcome, Run};
use crate::machine::{Basis, Machine, Param};
use crate::rules::Cite;
use crate::trajectory::{self, Geo, STRAIGHT, Seg};

/// One value that the estimate used, and where it comes from.
#[derive(Debug, Clone, PartialEq)]
pub struct ParamUse {
    pub name: String,
    pub value: Option<f64>,
    pub unit: String,
    /// `manual` (a fact or a manual page) or `calibration`.
    pub basis: &'static str,
    pub source: String,
    pub page: Option<u32>,
    pub ncfact: Option<String>,
}

/// The cycle time of one run.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CycleTime {
    /// The estimate in seconds; `None` when it is not simulated.
    pub seconds: Option<f64>,
    /// Why the estimate is not simulated (empty when it is).
    pub not_simulated: Vec<String>,
    /// No run is faster: programmed feeds and rapid rates with no acceleration, plus the
    /// known dwells (no tool change or spindle time). `None` when a rapid rate is missing.
    pub lower_bound_s: Option<f64>,
    pub motion_s: Option<f64>,
    pub dwell_s: f64,
    pub tool_changes: usize,
    pub spindle_starts: usize,
    /// M0/M1: the time the operator takes is not part of the cycle time.
    pub operator_stops: usize,
    /// Seconds of the moves that start or end at an assumed position (program start,
    /// G28/G30 stored positions).
    pub assumed_position_s: Option<f64>,
    /// Seconds of each move of `run.moves` (all `None` when not simulated).
    pub move_s: Vec<Option<f64>>,
    pub params: Vec<ParamUse>,
}

struct Ctx<'a> {
    machine: &'a Machine,
    reasons: Vec<String>,
    params: Vec<ParamUse>,
}

impl Ctx<'_> {
    fn why(&mut self, r: String) {
        if !self.reasons.contains(&r) {
            self.reasons.push(r);
        }
    }

    fn use_param(&mut self, name: &str, unit: String, p: &Param) {
        if self.params.iter().any(|u| u.name == name) {
            return;
        }
        self.params.push(ParamUse {
            name: name.to_string(),
            value: Some(p.value),
            unit,
            basis: p.basis.word(),
            source: p.source.clone(),
            page: p.page,
            ncfact: None,
        });
    }

    fn use_fact(&mut self, name: &str, c: &Cite) {
        if self
            .params
            .iter()
            .any(|u| u.name == name && u.ncfact.as_deref() == Some(&c.fact))
        {
            return;
        }
        self.params.push(ParamUse {
            name: name.to_string(),
            value: None,
            unit: String::new(),
            basis: Basis::Manual.word(),
            source: c.document.clone(),
            page: Some(c.page),
            ncfact: Some(c.fact.clone()),
        });
    }

    /// Smallest `limit[i] / share[i]` over the axes that move; `None` (and a reason) when
    /// an axis that moves has no value.
    fn axis_limit(&mut self, group: &str, share: [f64; 3], per_s: f64) -> Option<f64> {
        let unit = self.machine.units.clone();
        let mut best = f64::INFINITY;
        let mut ok = true;
        for (i, s) in share.iter().enumerate() {
            if *s < 1e-12 {
                continue;
            }
            let axis = ['x', 'y', 'z'][i];
            let params = if group == "rapid" {
                &self.machine.motion.rapid
            } else {
                &self.machine.motion.accel
            };
            match params.get(i).cloned() {
                Some(p) => {
                    let u = if group == "rapid" {
                        format!("{unit}/min")
                    } else {
                        format!("{unit}/s²")
                    };
                    self.use_param(&format!("{group}.{axis}"), u, &p);
                    best = best.min(p.value * per_s / s);
                }
                None => {
                    ok = false;
                    let what = if group == "rapid" {
                        "rapid rate"
                    } else {
                        "acceleration"
                    };
                    self.why(format!(
                        "no {what} for axis {} in the machine file (motion.{group}.{axis})",
                        axis.to_ascii_uppercase()
                    ));
                }
            }
        }
        ok.then_some(best)
    }

    /// The speed `v` of a feed move, held by the feed limit of each axis that the machine
    /// file gives. An arc points along each axis of its plane only for a moment, so the
    /// estimate takes the full limit there, and the lower bound (`bound`) none.
    fn axis_feed(&mut self, v: f64, geo: &Geo, bound: bool) -> f64 {
        let machine = self.machine;
        let mut best = v;
        for (i, s) in geo.share.iter().enumerate() {
            let in_plane = geo.radius.is_some() && (i == geo.plane_axes.0 || i == geo.plane_axes.1);
            let Some(limit) = machine.feed.axis(i) else {
                continue;
            };
            if *s < 1e-12 || (bound && in_plane) || limit / 60.0 / s >= v {
                continue;
            }
            best = best.min(limit / 60.0 / s);
            let name = format!("feed.{}", ['x', 'y', 'z'][i]);
            let source = machine.sources.get(&name).unwrap_or(&machine.source);
            let p = Param {
                value: limit,
                basis: Basis::Calibration,
                source: source.clone(),
                page: None,
            };
            self.use_param(&name, format!("{}/min", machine.units), &p);
        }
        best
    }
}

/// A move that the planner runs.
struct Planned {
    idx: usize,
    geo: Geo,
    vmax: f64,
    accel: f64,
}

/// Estimates the cycle time of `run` on `machine`.
pub fn cycle_time(run: &Run, machine: &Machine) -> CycleTime {
    let n = run.moves.len();
    let mut ct = CycleTime {
        move_s: vec![None; n],
        ..CycleTime::default()
    };
    let stopped = match (run.outcome, &run.not_simulated) {
        (Outcome::Refused, _) => Some("the control refuses the program".to_string()),
        (_, Some((line, _))) => Some(format!("the program is not simulated from line {line}")),
        (Outcome::NotSimulated, None) => Some("the program is not simulated".to_string()),
        (Outcome::Accepted, None) => None,
    };
    if let Some(r) = stopped {
        ct.not_simulated.push(r);
        return ct;
    }
    let mut cx = Ctx {
        machine,
        reasons: Vec::new(),
        params: Vec::new(),
    };
    let (segs, bound) = moves(run, &mut cx);
    let limit = corners(run, &segs, &mut cx);
    events(run, &mut cx, &mut ct);
    ct.lower_bound_s = bound.map(|b| b + ct.dwell_s);
    let extra = [
        (
            ct.tool_changes,
            &machine.motion.tool_change_s,
            "tool_change_s",
            "tool changes (M6)",
        ),
        (
            ct.spindle_starts,
            &machine.motion.spindle_start_s,
            "spindle_start_s",
            "spindle starts (M3/M4)",
        ),
    ];
    let mut extra_s = 0.0;
    for (count, param, name, what) in extra {
        if count == 0 {
            continue;
        }
        match param {
            Some(p) => {
                cx.use_param(name, "s".to_string(), p);
                extra_s += count as f64 * p.value;
            }
            None => cx.why(format!(
                "{count} {what}: no motion.{name} in the machine file"
            )),
        }
    }
    if cx.reasons.is_empty() {
        let plan_segs: Vec<Seg> = segs
            .iter()
            .map(|p| Seg {
                len: p.geo.len,
                vmax: p.vmax,
                accel: p.accel,
            })
            .collect();
        for t in ct.move_s.iter_mut() {
            *t = Some(0.0); // zero-length moves; the planned ones are set below
        }
        for (p, t) in segs.iter().zip(trajectory::plan(&plan_segs, &limit)) {
            ct.move_s[p.idx] = Some(t);
        }
        let motion: f64 = ct.move_s.iter().flatten().sum();
        let assumed = (0..n)
            .filter(|&i| i == 0 || run.moves[i].home || run.moves[i - 1].home)
            .filter_map(|i| ct.move_s[i])
            .sum();
        ct.motion_s = Some(motion);
        ct.assumed_position_s = Some(assumed);
        ct.seconds = Some(motion + ct.dwell_s + extra_s);
    }
    ct.params = cx.params;
    ct.not_simulated = cx.reasons;
    ct
}

/// The moves that the planner runs, and the lower bound of their time (`None` when a
/// rapid rate is missing).
fn moves(run: &Run, cx: &mut Ctx) -> (Vec<Planned>, Option<f64>) {
    let machine = cx.machine;
    let max_feed = machine.feed.max_per_min / 60.0;
    let mut segs = Vec::new();
    let mut bound = Some(0.0);
    let mut fed = false;
    for (idx, m) in run.moves.iter().enumerate() {
        let geo = match trajectory::of_move(m, machine) {
            Ok(g) => g,
            Err(r) => {
                cx.why(r);
                continue;
            }
        };
        if geo.len < 1e-12 {
            continue;
        }
        let k = machine.to_program(m.inch);
        // Speed of the estimate, and a speed that the move cannot be above (for the bound).
        let mut most = None;
        let free = match m.kind {
            MoveKind::Traverse => cx.axis_limit("rapid", geo.share, 1.0 / 60.0),
            _ if m.inverse_time && m.feed <= 0.0 => {
                cx.why(format!("line {}: inverse-time move with F0", m.line));
                None
            }
            _ => {
                fed = true;
                let v = if m.inverse_time {
                    geo.len * m.feed / 60.0 // F is 1/minutes for the move
                } else {
                    m.feed / k / 60.0
                };
                let v = v.min(max_feed);
                most = Some(cx.axis_feed(v, &geo, true));
                Some(cx.axis_feed(v, &geo, false))
            }
        };
        match (most.or(free), bound.as_mut()) {
            (Some(v), Some(b)) if v > 0.0 => *b += geo.len / v,
            (None, _) if m.kind == MoveKind::Traverse => bound = None,
            _ => {}
        }
        let accel = cx.axis_limit("accel", geo.share, 1.0);
        let (Some(free), Some(accel)) = (free, accel) else {
            continue;
        };
        // On an arc the speed is also limited by the acceleration towards the centre.
        let vmax = geo.radius.map_or(free, |r| free.min((accel * r).sqrt()));
        segs.push(Planned {
            idx,
            geo,
            vmax,
            accel,
        });
    }
    if fed {
        let p = Param {
            value: machine.feed.max_per_min,
            basis: Basis::Calibration,
            source: machine.source.clone(),
            page: None,
        };
        cx.use_param("feed.max_per_min", format!("{}/min", machine.units), &p);
    }
    (segs, bound)
}

/// The highest speed at each junction of `segs` (zero at the start, the end, and where
/// something happens between two moves).
fn corners(run: &Run, segs: &[Planned], cx: &mut Ctx) -> Vec<f64> {
    let mut limit = vec![0.0; segs.len() + 1];
    for j in 1..segs.len() {
        let (a, b) = (&segs[j - 1], &segs[j]);
        if run
            .events
            .iter()
            .any(|e| e.after_move > a.idx && e.after_move <= b.idx)
        {
            continue;
        }
        let turn = trajectory::turn_angle(a.geo.dir_out, b.geo.dir_in);
        limit[j] = if turn < STRAIGHT {
            f64::INFINITY // every path mode goes on along a straight line
        } else {
            match &run.moves[a.idx].blend {
                Blend::Exact(c) => {
                    cx.use_fact("path mode: exact stop at corners", c);
                    0.0
                }
                Blend::Tolerance { value, cites } => {
                    for c in cites {
                        cx.use_fact("path mode: G64 blend tolerance", c);
                    }
                    let room = a.geo.len.min(b.geo.len) / 2.0;
                    trajectory::blend_speed(turn, *value, a.accel.min(b.accel), room)
                }
                Blend::Unknown(r) => {
                    cx.why(r.clone());
                    0.0
                }
            }
        };
    }
    limit
}

fn events(run: &Run, cx: &mut Ctx, ct: &mut CycleTime) {
    for e in &run.events {
        match &e.kind {
            EventKind::Dwell(Ok((s, c))) => {
                ct.dwell_s += s;
                cx.use_fact("dwell P in seconds", c);
            }
            EventKind::Dwell(Err(r)) => cx.why(r.clone()),
            EventKind::ToolChange => ct.tool_changes += 1,
            EventKind::SpindleStart => ct.spindle_starts += 1,
            EventKind::SpindleReverse => {
                cx.why("G84 tapping: the time of the spindle reversal is not modelled".to_string())
            }
            EventKind::OperatorStop => ct.operator_stops += 1,
        }
    }
}
