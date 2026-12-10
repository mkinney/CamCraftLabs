//! Cycle time against the owner's timed air cuts (CamCraftLabs#121, #178): each real
//! air-cut record of a machine is simulated and its recorded time compared with the
//! estimate, in the band of docs/decisions/121-nc-sim-cycle-runs.md. Provenance: our own
//! comparison; the record format is `run_record` (CamCraftLabs#99).

use std::collections::BTreeSet;
use std::path::Path;

use crate::issue::Outcome;
use crate::machine::Machine;
use crate::rules::Rules;
use crate::run_record::RunRecord;
use crate::{cycle_time, simulate};

/// The band, relative to the recorded time (docs/decisions/121-nc-sim-cycle-runs.md).
pub const TOLERANCE: f64 = 0.10;

/// What one real air-cut record gave.
#[derive(Debug, Clone, PartialEq)]
pub enum Verdict {
    /// The estimate is inside the band.
    Within { sim: f64, measured: f64 },
    /// The estimate is outside the band, and the record's `cycle_time_difference`
    /// explains why (CamCraftLabs#178 done-means 3).
    Explained {
        sim: f64,
        measured: f64,
        why: String,
        explanation: String,
    },
    /// The estimate and the record do not agree; the text says why.
    Fails {
        sim: Option<f64>,
        measured: Option<f64>,
        why: String,
    },
    /// The simulator does not accept the program; the run-record test owns that.
    NotCompared(String),
}

/// One real air-cut record and its verdict.
#[derive(Debug, Clone, PartialEq)]
pub struct RunCheck {
    /// The record's file name.
    pub record: String,
    /// The program, as the record names it.
    pub program: String,
    pub verdict: Verdict,
}

/// Every real air-cut record of a folder, checked.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RunChecks {
    pub checks: Vec<RunCheck>,
    /// Records skipped because they are `sample = true` format examples.
    pub samples: usize,
    /// Real records of programs that are not air cuts (they cut a part).
    pub not_air: usize,
    /// Motion values of the machine whose `source` names a run record.
    pub citations: Vec<Citation>,
}

/// A motion calibration value whose source is a run record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Citation {
    /// The value, as `motion.<name>`.
    pub param: String,
    /// The record, as a path from the repository root.
    pub record: String,
}

impl RunChecks {
    pub fn explained(&self) -> usize {
        self.checks
            .iter()
            .filter(|c| matches!(c.verdict, Verdict::Explained { .. }))
            .count()
    }

    pub fn compared(&self) -> usize {
        self.checks
            .iter()
            .filter(|c| !matches!(c.verdict, Verdict::NotCompared(_)))
            .count()
    }

    pub fn failed(&self) -> usize {
        self.checks
            .iter()
            .filter(|c| matches!(c.verdict, Verdict::Fails { .. }))
            .count()
    }
}

/// Why a simulated and a recorded time do not agree within `tolerance`, or `None`.
pub fn difference(sim: Option<f64>, measured: Option<f64>, tolerance: f64) -> Option<String> {
    let Some(measured) = measured else {
        return Some("the air-cut record has no cycle_time_s to compare".to_string());
    };
    if !measured.is_finite() || measured <= 0.0 {
        return Some(format!(
            "the recorded cycle time {measured} is not above zero"
        ));
    }
    let Some(sim) = sim else {
        return Some("the simulator has no cycle time".to_string());
    };
    let relative = (sim - measured).abs() / measured;
    (relative > tolerance).then(|| {
        format!(
            "simulated {sim:.3} s against recorded {measured:.3} s differs by {:.1}%, outside the ±{:.0}% band",
            relative * 100.0,
            tolerance * 100.0
        )
    })
}

/// The programs of the lane, as `expected.toml` lists them (file names).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LanePrograms {
    /// Programs marked `air = true`.
    pub air: BTreeSet<String>,
    /// Programs marked `air = false` (they cut a part).
    pub part: BTreeSet<String>,
}

/// The file names that `expected.toml` marks as air cuts (`air = true`).
pub fn air_cut_programs(expected_toml: &str) -> Result<BTreeSet<String>, String> {
    lane_programs(expected_toml).map(|l| l.air)
}

/// Every `[[program]]` of `expected.toml`, split by its `air` flag.
pub fn lane_programs(expected_toml: &str) -> Result<LanePrograms, String> {
    let value: toml::Value =
        toml::from_str(expected_toml).map_err(|e| format!("expected.toml: {e}"))?;
    let programs = value
        .get("program")
        .and_then(toml::Value::as_array)
        .ok_or("expected.toml has no [[program]] tables")?;
    let mut lane = LanePrograms::default();
    for p in programs {
        let file = p
            .get("file")
            .and_then(toml::Value::as_str)
            .ok_or("expected.toml: a [[program]] has no file")?;
        let is_air = p
            .get("air")
            .and_then(toml::Value::as_bool)
            .ok_or(format!("expected.toml: {file} has no air = true or false"))?;
        let set = if is_air {
            &mut lane.air
        } else {
            &mut lane.part
        };
        set.insert(file.to_string());
    }
    Ok(lane)
}

/// Checks every real air-cut record in `records`. Program paths in a record are read
/// from `root` (the repository root). A record that does not parse, or a real record of a
/// program that `lane` does not list (so it is not known to be an air cut), is an error.
pub fn check(
    root: &Path,
    records: &Path,
    lane: &LanePrograms,
    rules: &Rules,
    machine: &Machine,
) -> Result<RunChecks, String> {
    let mut paths: Vec<_> = std::fs::read_dir(records)
        .map_err(|e| format!("{}: {e}", records.display()))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "toml"))
        .collect();
    paths.sort();
    let mut out = RunChecks::default();
    for path in paths {
        let name = path
            .file_name()
            .map_or(String::new(), |n| n.to_string_lossy().to_string());
        let text = std::fs::read_to_string(&path).map_err(|e| format!("{name}: {e}"))?;
        let record = RunRecord::from_toml(&text).map_err(|e| format!("{name}: {e}"))?;
        if record.sample {
            out.samples += 1;
            continue;
        }
        let file = Path::new(&record.program)
            .file_name()
            .map_or(String::new(), |n| n.to_string_lossy().to_string());
        if lane.part.contains(&file) {
            out.not_air += 1;
            continue;
        }
        if !lane.air.contains(&file) {
            return Err(format!(
                "{name}: program `{}` is not a [[program]] of expected.toml, so it is not \
                 known to be an air cut or a part; add it there or fix the record",
                record.program
            ));
        }
        let program = root.join(&record.program);
        let source = std::fs::read_to_string(&program)
            .map_err(|e| format!("{name}: {}: {e}", program.display()))?;
        let run = simulate(&source, rules, machine);
        let verdict = if run.outcome == Outcome::Accepted {
            let estimate = cycle_time(&run, machine);
            let explanation = record.cycle_time_difference.trim();
            match (
                difference(estimate.seconds, record.cycle_time_s, TOLERANCE),
                estimate.seconds,
                record.cycle_time_s,
            ) {
                (None, Some(sim), Some(measured)) if explanation.is_empty() => {
                    Verdict::Within { sim, measured }
                }
                (None, sim, measured) => Verdict::Fails {
                    sim,
                    measured,
                    why: "cycle_time_difference explains a difference that is not there: \
                          the estimate is inside the band, so remove it"
                        .to_string(),
                },
                // Only a time outside the band can be explained; a missing estimate
                // is a missing fact, never excused by a note.
                (Some(why), Some(sim), Some(measured)) if !explanation.is_empty() => {
                    Verdict::Explained {
                        sim,
                        measured,
                        why,
                        explanation: explanation.to_string(),
                    }
                }
                (Some(why), sim, measured) => Verdict::Fails {
                    sim,
                    measured,
                    why: with_reasons(why, &estimate),
                },
            }
        } else {
            let word = match run.outcome {
                Outcome::Refused => "refuses",
                _ => "does not simulate",
            };
            Verdict::NotCompared(format!(
                "the simulator {word} the program; the run-record test compares that"
            ))
        };
        out.checks.push(RunCheck {
            record: name,
            program: record.program,
            verdict,
        });
    }
    out.citations = cited_runs(root, machine)?;
    Ok(out)
}

const RUNS_DIR: &str = "data/machine-runs/";

/// Every motion value whose `source` names a run record (`data/machine-runs/…`). Each
/// one must be a calibration value, and each named record must exist under `root`, be a
/// real run (not a sample) and have a recorded cycle time. Anything else is an error.
pub fn cited_runs(root: &Path, machine: &Machine) -> Result<Vec<Citation>, String> {
    let mut out = Vec::new();
    for (name, p) in machine.motion.named() {
        let param = format!("motion.{name}");
        let mut rest = p.source.as_str();
        while let Some(at) = rest.find(RUNS_DIR) {
            let tail = &rest[at..];
            let end = tail
                .find(|c: char| c.is_whitespace() || ",;)]\"'`".contains(c))
                .unwrap_or(tail.len());
            let record = tail[..end].trim_end_matches('.').to_string();
            rest = &tail[end..];
            let bad = |why: &str| Err(format!("{param}: source names `{record}`, {why}"));
            if p.basis != crate::machine::Basis::Calibration {
                return bad("but only a calibration value can come from a run");
            }
            if !record.ends_with(".toml") || record.contains("..") {
                return bad(
                    "which is not a run record file (data/machine-runs/<machine>/<file>.toml)",
                );
            }
            let Ok(text) = std::fs::read_to_string(root.join(&record)) else {
                return bad("which does not exist");
            };
            let run = match RunRecord::from_toml(&text) {
                Ok(run) => run,
                Err(e) => return bad(&format!("which does not parse: {e}")),
            };
            if run.sample {
                return bad("which is a sample, not a real run");
            }
            if run.cycle_time_s.is_none() {
                return bad("which has no recorded cycle time");
            }
            out.push(Citation {
                param: param.clone(),
                record,
            });
        }
    }
    Ok(out)
}

/// Adds the missing values and the lower bound to a "no cycle time" reason.
fn with_reasons(why: String, estimate: &crate::CycleTime) -> String {
    if estimate.seconds.is_some() || estimate.not_simulated.is_empty() {
        return why;
    }
    let bound = estimate
        .lower_bound_s
        .map_or(String::new(), |b| format!("; at least {b:.3} s"));
    format!("{why} ({}{bound})", estimate.not_simulated.join("; "))
}

fn secs(v: Option<f64>) -> String {
    v.map_or("-".to_string(), |s| format!("{s:.3} s"))
}

/// A Markdown report: one row for each real air-cut record, then the counts.
pub fn markdown(checks: &RunChecks, machine: &str) -> String {
    let mut md = format!(
        "# Cycle time against the timed air cuts: {machine}\n\nBand: ±{:.0}% of the recorded time (docs/decisions/121-nc-sim-cycle-runs.md).\n\n",
        TOLERANCE * 100.0
    );
    if checks.checks.is_empty() {
        md.push_str(
            "No real air-cut record yet, so nothing was compared and agreement is unconfirmed. \
             Record the runs as lane/nc-sim-machine/RUN-SHEET.md says (CamCraftLabs#173).\n\n",
        );
    } else {
        md.push_str(
            "| record | program | recorded | simulated | result |\n|---|---|---|---|---|\n",
        );
        for c in &checks.checks {
            let (measured, sim, result) = match &c.verdict {
                Verdict::Within { sim, measured } => {
                    let pct = (sim - measured) / measured * 100.0;
                    (Some(*measured), Some(*sim), format!("within ({pct:+.1}%)"))
                }
                Verdict::Explained {
                    sim,
                    measured,
                    explanation,
                    ..
                } => {
                    let pct = (sim - measured) / measured * 100.0;
                    let text = format!("explained ({pct:+.1}%): {explanation}");
                    (Some(*measured), Some(*sim), text)
                }
                Verdict::Fails { sim, measured, why } => {
                    (*measured, *sim, format!("**fails**: {why}"))
                }
                Verdict::NotCompared(why) => (None, None, format!("not compared: {why}")),
            };
            md.push_str(&format!(
                "| {} | {} | {} | {} | {} |\n",
                cell(&c.record),
                cell(&c.program),
                secs(measured),
                secs(sim),
                cell(&result)
            ));
        }
        md.push('\n');
    }
    md.push_str(&format!(
        "- compared: {}; outside the band or not estimated: {}\n- outside the band but explained in the record: {}\n- skipped: {} sample records, {} records of programs that cut a part\n",
        checks.compared(),
        checks.failed(),
        checks.explained(),
        checks.samples,
        checks.not_air
    ));
    if checks.citations.is_empty() {
        md.push_str("- motion values calibrated from these runs: none\n");
    } else {
        md.push_str("- motion values calibrated from these runs:\n");
        for c in &checks.citations {
            md.push_str(&format!("  - `{}` from `{}`\n", c.param, c.record));
        }
    }
    md
}

/// A Markdown table cell: newlines become spaces and `|` is escaped.
fn cell(text: &str) -> String {
    text.replace(['\n', '\r'], " ").replace('|', "\\|")
}
