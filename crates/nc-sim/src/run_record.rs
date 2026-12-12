//! The record of one run on the real machine, and its comparison with the simulator.
//! Provenance: our own format (CamCraftLabs#99, #172); the fields are what the owner
//! reads off the control and the part. A record is TOML in `data/machine-runs/<machine>/`.

use serde::Deserialize;

use crate::issue::{Outcome, Run};
use crate::machine::Machine;

/// What a measurement can check (`checks = "..."`): a machine-file value, or the largest
/// X, Y or Z in program coordinates that the simulated path reaches (a DRO reading).
pub const CHECKABLE: &[&str] = &[
    "cycles.peck_clearance",
    "path.x_max",
    "path.y_max",
    "path.z_max",
];

/// One measurement of the part, with the instrument that gave it.
#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Measurement {
    pub name: String,
    pub value: f64,
    pub unit: String,
    pub instrument: String,
    /// The smallest step the instrument reads, in `unit` (CamCraftLabs#173 step 7).
    pub resolution: f64,
    /// The value of nc-sim this measurement checks (one of [`CHECKABLE`]), if any.
    #[serde(default)]
    pub checks: Option<String>,
}

/// One run of one test program on the machine.
#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct RunRecord {
    /// `true`: an example that exercises the reader, not a real run.
    #[serde(default)]
    pub sample: bool,
    /// Date of the run, `YYYY-MM-DD`.
    pub date: String,
    pub pathpilot_version: String,
    /// `MF` or `ML`: how the machine's serial number starts. It says which operator
    /// manual applies (docs/nc-sim-770mx-manual-values.md). Absent when not read.
    #[serde(default)]
    pub serial_prefix: Option<String>,
    /// The program, as a path from the repository root (`lane/nc-sim-machine/*.nc`).
    pub program: String,
    /// `accepted` or `refused`.
    pub result: String,
    /// The alarm text, as the control shows it. Empty when the program was accepted.
    #[serde(default)]
    pub alarm_text: String,
    pub cycle_time_s: Option<f64>,
    /// `control` (read from the control) or `stopwatch`.
    pub cycle_time_source: Option<String>,
    /// The Feed Rate Override slider of the timed run, in percent (UM10587 0626A p. 158).
    pub feed_override_percent: Option<f64>,
    /// The Maxvel Override slider of the timed run, in percent (UM10587 0626A p. 160).
    pub maxvel_override_percent: Option<f64>,
    #[serde(default)]
    pub measurement: Vec<Measurement>,
    /// Why the run differs from the simulator, with the cited fact. Empty when it does not.
    #[serde(default)]
    pub difference: String,
    /// Why the recorded cycle time is outside the band of the nc-sim estimate, with the
    /// cited cause (CamCraftLabs#178). Empty when the time is inside the band.
    #[serde(default)]
    pub cycle_time_difference: String,
    #[serde(default)]
    pub notes: String,
}

/// What the comparison with the simulator found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Comparison {
    /// The machine and the simulator agree on accepted or refused.
    Same,
    /// They differ; the text says how.
    Differs(String),
    /// The simulator claims nothing for this program, so there is nothing to compare.
    NotSimulated,
}

impl RunRecord {
    /// Reads a record and checks it (see [`RunRecord::validate`]).
    pub fn from_toml(text: &str) -> Result<RunRecord, String> {
        let r = Self::parse(text)?;
        r.validate()?;
        Ok(r)
    }

    /// Reads a record without checking its values (a blank template parses).
    pub fn parse(text: &str) -> Result<RunRecord, String> {
        toml::from_str(text).map_err(|e| format!("run record: {e}"))
    }

    /// The first thing that is wrong or still blank in the record.
    pub fn validate(&self) -> Result<(), String> {
        if !is_date(&self.date) {
            return Err(format!("date `{}` is not YYYY-MM-DD", self.date));
        }
        if self.pathpilot_version.trim().is_empty() {
            return Err("pathpilot_version is empty".to_string());
        }
        let p = &self.program;
        if !(p.starts_with("lane/nc-sim-machine/") && p.ends_with(".nc") && !p.contains("..")) {
            return Err(format!(
                "program `{p}` is not a lane/nc-sim-machine/*.nc path"
            ));
        }
        match (self.result.as_str(), self.alarm_text.trim().is_empty()) {
            ("accepted", true) | ("refused", false) => {}
            ("accepted", false) => return Err("an accepted run has no alarm_text".to_string()),
            ("refused", true) => return Err("a refused run needs its alarm_text".to_string()),
            (other, _) => return Err(format!("result `{other}` is not accepted or refused")),
        }
        if let Some(p) = &self.serial_prefix
            && !matches!(p.as_str(), "MF" | "ML")
        {
            return Err(format!("serial_prefix `{p}` is not MF or ML"));
        }
        self.check_cycle_time()?;
        for (name, percent) in self.overrides() {
            if percent.is_some_and(|p| !p.is_finite() || p <= 0.0) {
                return Err(format!("{name} must be a number above zero"));
            }
        }
        for m in &self.measurement {
            check_measurement(m)?;
        }
        let why = self.difference.trim();
        if !self.sample && !why.is_empty() && !cites_a_page(why) {
            return Err(format!(
                "difference `{why}` cites no fact: name the document and its page (`p. N`)"
            ));
        }
        Ok(())
    }

    fn check_cycle_time(&self) -> Result<(), String> {
        if self.cycle_time_s.is_none() && !self.cycle_time_difference.trim().is_empty() {
            return Err("cycle_time_difference without cycle_time_s".to_string());
        }
        match (self.cycle_time_s, self.cycle_time_source.as_deref()) {
            (Some(t), Some("control" | "stopwatch")) if t.is_finite() && t > 0.0 => Ok(()),
            (Some(_), Some("control" | "stopwatch")) => {
                Err("cycle_time_s must be a number above zero".to_string())
            }
            (Some(_), _) => Err("cycle_time_source must be control or stopwatch".to_string()),
            (None, Some(_)) => Err("cycle_time_source without cycle_time_s".to_string()),
            (None, None) if self.result == "accepted" => {
                Err("an accepted run needs cycle_time_s and its source".to_string())
            }
            (None, None) => Ok(()),
        }
    }

    fn overrides(&self) -> [(&'static str, Option<f64>); 2] {
        [
            ("feed_override_percent", self.feed_override_percent),
            ("maxvel_override_percent", self.maxvel_override_percent),
        ]
    }

    /// Why the recorded time cannot be compared with the estimate, which is for the
    /// programmed feeds and full rapids: an override is not 100 percent, or not stated.
    /// The feed override scales G1, G2 and G3 but not G0; the maxvel override limits G0
    /// too (UM10587 0626A pp. 158 and 160), so both count.
    pub fn time_not_comparable(&self) -> Option<String> {
        self.overrides()
            .into_iter()
            .find_map(|(name, percent)| match percent {
                Some(p) if (p - 100.0).abs() < 1e-9 => None,
                Some(p) => Some(format!(
                    "the run was timed with {name} = {p}; only a run at 100 is compared"
                )),
                None => Some(format!(
                    "the record does not state {name}; only a run at 100 is compared"
                )),
            })
    }

    /// Compares the machine's result with the simulator's. The alarm text is not
    /// compared: the simulator cites a manual, the control prints its own words.
    pub fn compare(&self, run: &Run) -> Comparison {
        let sim = match run.outcome {
            Outcome::Accepted => "accepted",
            Outcome::Refused => "refused",
            Outcome::NotSimulated => return Comparison::NotSimulated,
        };
        if sim == self.result {
            return Comparison::Same;
        }
        let rule = run
            .issues
            .iter()
            .find(|i| i.refusal)
            .map(|i| format!(" ({} at line {})", i.rule_id, i.line))
            .unwrap_or_default();
        Comparison::Differs(format!(
            "the machine {} the program; the simulator {sim}{rule}",
            self.result
        ))
    }

    /// Each measurement that checks a machine-file value or the simulated path (`run`) and
    /// lies more than its resolution away from it, described. Empty when every one agrees
    /// (or none checks). The path is compared only when nc-sim accepts the program: it
    /// claims no end point for a program that it refuses or does not simulate.
    pub fn measurement_differences(&self, machine: &Machine, run: &Run) -> Vec<String> {
        let mut out = Vec::new();
        for m in &self.measurement {
            let Some(key) = m.checks.as_deref() else {
                continue;
            };
            let (value, units, from) = match key {
                "cycles.peck_clearance" => (
                    machine.cycles.peck_clearance,
                    machine.units.as_str(),
                    "machine file",
                ),
                "path.x_max" | "path.y_max" | "path.z_max" => {
                    let axis = match key {
                        "path.x_max" => 0,
                        "path.y_max" => 1,
                        _ => 2,
                    };
                    match path_max_mm(run, axis) {
                        Some(v) => (v, "mm", "simulated path"),
                        None => continue,
                    }
                }
                _ => continue,
            };
            let Some(want) = convert(value, units, &m.unit) else {
                out.push(format!(
                    "`{}`: cannot compare {} with the {from} in {units}",
                    m.name, m.unit
                ));
                continue;
            };
            // One count of the instrument is no difference (the factor absorbs rounding).
            if (m.value - want).abs() > m.resolution * (1.0 + 1e-9) {
                out.push(format!(
                    "`{}` measured {} {u}; the {from} ({key}) gives {want:.4} {u}, \
                     more than the resolution {} {u} apart",
                    m.name,
                    m.value,
                    m.resolution,
                    u = m.unit
                ));
            }
        }
        out
    }
}

/// The serial prefix that the real (not sample) records name, if any. Records that
/// name different prefixes are an error: one machine has one serial number.
pub fn serial_prefix_of(records: &[RunRecord]) -> Result<Option<String>, String> {
    let mut found: Option<&str> = None;
    for r in records.iter().filter(|r| !r.sample) {
        match (found, r.serial_prefix.as_deref()) {
            (_, None) => {}
            (None, Some(p)) => found = Some(p),
            (Some(a), Some(b)) if a == b => {}
            (Some(a), Some(b)) => {
                return Err(format!(
                    "the records name two serial prefixes, {a} and {b} ({})",
                    r.program
                ));
            }
        }
    }
    Ok(found.map(str::to_string))
}

fn check_measurement(m: &Measurement) -> Result<(), String> {
    let blank =
        m.name.trim().is_empty() || m.unit.trim().is_empty() || m.instrument.trim().is_empty();
    if blank || !m.value.is_finite() {
        return Err(format!(
            "measurement `{}` needs a name, a finite value, a unit and an instrument",
            m.name
        ));
    }
    if !(m.resolution.is_finite() && m.resolution > 0.0) {
        return Err(format!(
            "measurement `{}` needs the resolution of its instrument, above zero",
            m.name
        ));
    }
    if let Some(k) = &m.checks {
        if !CHECKABLE.contains(&k.as_str()) {
            return Err(format!(
                "measurement `{}` checks `{k}`, which is not one of {CHECKABLE:?}",
                m.name
            ));
        }
        if !matches!(m.unit.as_str(), "in" | "mm") {
            return Err(format!(
                "measurement `{}` checks a length: its unit must be in or mm",
                m.name
            ));
        }
    }
    Ok(())
}

/// The largest coordinate of `axis` (0 X, 1 Y, 2 Z) at the end of a move, in mm. `None`
/// when the simulator does not accept the program or the program does not move.
fn path_max_mm(run: &Run, axis: usize) -> Option<f64> {
    if run.outcome != Outcome::Accepted {
        return None;
    }
    run.moves
        .iter()
        .map(|m| m.end[axis] * if m.inch { 25.4 } else { 1.0 })
        .reduce(f64::max)
}

/// A length from the machine file's units (`inch` or `mm`) into a record unit (`in`, `mm`).
fn convert(value: f64, file_units: &str, unit: &str) -> Option<f64> {
    let to_mm = match file_units {
        "inch" => 25.4,
        "mm" => 1.0,
        _ => return None,
    };
    match unit {
        "in" => Some(value * to_mm / 25.4),
        "mm" => Some(value * to_mm),
        _ => None,
    }
}

/// Whether `text` names a printed page: `p. 12`, `p.12`, `pp. 60 to 67`, `p. A-4`.
pub fn cites_a_page(text: &str) -> bool {
    let word_start = |head: &str| {
        head.chars()
            .next_back()
            .is_none_or(|c| !c.is_alphanumeric())
    };
    text.match_indices("p.").any(|(i, _)| {
        let head = &text[..i];
        let starts = word_start(head) || head.strip_suffix('p').is_some_and(word_start);
        let token = text[i + 2..].split_whitespace().next().unwrap_or_default();
        starts && token.chars().any(|c| c.is_ascii_digit())
    })
}

fn is_date(s: &str) -> bool {
    let p: Vec<&str> = s.split('-').collect();
    let [y, m, d] = p.as_slice() else {
        return false;
    };
    let num = |t: &str, len: usize| {
        (t.len() == len && t.bytes().all(|b| b.is_ascii_digit()))
            .then(|| t.parse::<u32>().ok())
            .flatten()
    };
    matches!(
        (num(y, 4), num(m, 2), num(d, 2)),
        (Some(_), Some(1..=12), Some(1..=31))
    )
}
