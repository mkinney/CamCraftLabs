//! What the CLI prints for one program: the JSON of `--format json` (outcome, path,
//! cycle time, findings in the shared form) and the brief cycle-time line.
//! Provenance: our own format; the findings are the form of CamCraftLabs#34.

use findings::{Finding, Location, Report, Severity, Source, Why};
use serde_json::{Value, json};

use crate::collision::{self, Collision, Status};
use crate::issue::{MoveKind, Outcome, Run};
use crate::machine::Machine;
use crate::setup::Setup;
use crate::timing::{CycleTime, cycle_time};

/// Rule id of the cycle-time finding.
pub const CYCLE_RULE: &str = "NS-CYCLE-TIME";

fn outcome_word(o: Outcome) -> &'static str {
    match o {
        Outcome::Accepted => "accepted",
        Outcome::Refused => "refused",
        Outcome::NotSimulated => "not simulated",
    }
}

fn kind_word(k: MoveKind) -> &'static str {
    match k {
        MoveKind::Traverse => "traverse",
        MoveKind::Feed => "feed",
        MoveKind::Arc => "arc",
        MoveKind::Probe => "probe",
    }
}

/// `83.4 s` or `2 min 3.4 s`.
pub fn show_seconds(s: f64) -> String {
    if s < 60.0 {
        format!("{s:.1} s")
    } else {
        let m = (s / 60.0).floor();
        format!("{m:.0} min {:.1} s", s - m * 60.0)
    }
}

/// The cycle time as one line of text.
pub fn cycle_line(ct: &CycleTime) -> String {
    let bound = ct
        .lower_bound_s
        .map(|b| {
            format!(
                "; at least {} (feeds and rapid rates, no acceleration)",
                show_seconds(b)
            )
        })
        .unwrap_or_default();
    match ct.seconds {
        Some(s) => format!(
            "{} (motion {}, dwell {:.1} s, {} tool changes, {} spindle starts{}){bound}",
            show_seconds(s),
            show_seconds(ct.motion_s.unwrap_or(0.0)),
            ct.dwell_s,
            ct.tool_changes,
            ct.spindle_starts,
            if ct.operator_stops > 0 {
                format!(", not counting {} operator stops", ct.operator_stops)
            } else {
                String::new()
            }
        ),
        None => format!("not simulated: {}{bound}", ct.not_simulated.join("; ")),
    }
}

/// The collision check as one line of text.
pub fn collision_line(col: &Collision) -> String {
    let hits = (!col.issues.is_empty()).then(|| {
        let what: Vec<&str> = col.issues.iter().map(|i| i.what.as_str()).collect();
        format!(
            "{} collision finding(s): {}",
            col.issues.len(),
            what.join("; ")
        )
    });
    match col.status {
        Status::Checked => hits.unwrap_or("checked: no collision".to_string()),
        Status::NotSimulated => {
            let part = hits.or_else(|| {
                (!col.checked_against.is_empty()).then(|| {
                    format!(
                        "no hit found with the {}",
                        col.checked_against.join(", the ")
                    )
                })
            });
            let left = col.not_simulated.join("; ");
            match part {
                Some(p) => format!("{p}. The whole check is not simulated: {left}"),
                None => format!("not simulated: {left}"),
            }
        }
    }
}

/// The cycle time in the shared finding form: a note, never a problem.
pub fn cycle_finding(ct: &CycleTime, file: &str, machine: &Machine) -> Finding {
    let what = match ct.seconds {
        Some(s) => format!("estimated cycle time {}", show_seconds(s)),
        None => "cycle time not simulated".to_string(),
    };
    let calibrated = ct.params.iter().any(|p| p.basis == "calibration");
    let mut text = match ct.seconds {
        Some(_) => "trapezoid speed profile with the machine file's rapid rates and accelerations; corners by the path mode (G61 stops, G64 blends within its tolerance); dwells, tool changes and spindle starts added; operator stops (M0/M1) not counted".to_string(),
        None => format!("a value that the estimate needs is not known: {}", ct.not_simulated.join("; ")),
    };
    if calibrated {
        text.push_str(". Values marked calibration are not manual facts; the timed runs of CamCraftLabs#178 check them");
    }
    Finding {
        tool: "nc-sim".to_string(),
        rule_id: CYCLE_RULE.to_string(),
        severity: Severity::Note,
        what,
        location: Location {
            file: Some(file.to_string()),
            ..Location::default()
        },
        why: Why {
            text,
            measured: None,
            limit: None,
            source: Source {
                document: Some(format!(
                    "nc-sim motion model (docs/decisions/121-nc-sim-motion.md); machine file of {}",
                    machine.name
                )),
                ..Source::default()
            },
        },
        suggestions: Vec::new(),
        no_safe_suggestion: Some("an estimate, not a problem: there is nothing to fix".to_string()),
    }
}

/// The whole JSON report of one program (`nc-sim <program> --format json`).
pub fn json(run: &Run, file: &str, machine: &Machine) -> Result<Value, String> {
    json_setup(run, file, machine, &Setup::default())
}

/// The same report with the values of the job (`--work-offset`, `--start-position`,
/// `--tool-envelope`).
pub fn json_setup(
    run: &Run,
    file: &str,
    machine: &Machine,
    setup: &Setup,
) -> Result<Value, String> {
    let ct = cycle_time(run, machine);
    let col = collision::check_setup(run, machine, setup);
    let mut f: Vec<Finding> = run.issues.iter().map(|i| i.to_finding(file)).collect();
    f.extend(col.issues.iter().map(|i| i.to_finding(file)));
    if run.outcome == Outcome::Accepted {
        f.push(cycle_finding(&ct, file, machine));
    }
    let findings: Value =
        serde_json::from_str(&Report::new(f).to_json()?).map_err(|e| e.to_string())?;
    let path: Vec<Value> = run
        .moves
        .iter()
        .zip(&ct.move_s)
        .enumerate()
        .map(|(i, (m, t))| {
            json!({
                "line": m.line,
                "kind": kind_word(m.kind),
                "units": match (i < run.moves_without_units, m.inch) {
                    (true, _) => "not set",
                    (false, true) => "inch",
                    (false, false) => "mm",
                },
                "start": m.start,
                "end": m.end,
                "feed": m.feed,
                "inverse_time": m.inverse_time,
                "arc": m.arc.map(|(c, ccw)| json!({"centre": c, "ccw": ccw, "plane": format!("G{}", m.plane / 10)})),
                "seconds": t,
            })
        })
        .collect();
    let params: Vec<Value> = ct
        .params
        .iter()
        .map(|p| {
            json!({
                "name": p.name, "value": p.value, "unit": p.unit, "basis": p.basis,
                "source": p.source, "page": p.page, "ncfact": p.ncfact,
            })
        })
        .collect();
    Ok(json!({
        "outcome": outcome_word(run.outcome),
        "not_simulated": run.not_simulated.as_ref()
            .map(|(line, why)| json!({"line": line, "reason": why})),
        "not_checked": run.not_checked.iter()
            .map(|(line, why)| json!({"line": line, "reason": why}))
            .collect::<Vec<_>>(),
        "moves": run.moves.len(),
        "path": path,
        "cycle_time": {
            "seconds": ct.seconds,
            "not_simulated": ct.not_simulated,
            "lower_bound_seconds": ct.lower_bound_s,
            "motion_seconds": ct.motion_s,
            "dwell_seconds": ct.dwell_s,
            "tool_changes": ct.tool_changes,
            "spindle_starts": ct.spindle_starts,
            "operator_stops_not_counted": ct.operator_stops,
            "assumed_position_seconds": ct.assumed_position_s,
            "parameters": params,
        },
        "collision": {
            "status": match col.status {
                Status::Checked => "checked",
                Status::NotSimulated => "not_simulated",
            },
            "not_simulated": col.not_simulated,
            "frame": col.frame,
            "work_offset": col.work_offset,
            "start_position": col.start_position,
            "checked_against": col.checked_against,
            "solids": col
                .solids
                .iter()
                .map(|s| json!({
                    "name": s.name, "source": s.source, "basis": s.basis, "page": s.page,
                    "moves_with": s.moves_with,
                }))
                .collect::<Vec<_>>(),
            "tool": col.tool.as_ref().map(|t| json!({
                "source": t.source, "basis": t.basis, "page": t.page,
                "diameter": t.diameter, "length": t.length,
                "holder_diameter": t.holder_diameter, "holder_length": t.holder_length,
                "unit": t.unit,
            })),
        },
        "final_modal": run.final_modal,
        "findings": findings,
    }))
}
