//! The record of one run on the real machine, and its comparison with the simulator.
//! Provenance: our own format (CamCraftLabs#99, #172); the fields are what the owner
//! reads off the control and the part. A record is TOML in `data/machine-runs/<machine>/`.

use serde::Deserialize;

use crate::issue::{Outcome, Run};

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
        self.check_cycle_time()?;
        for m in &self.measurement {
            let blank = m.name.trim().is_empty()
                || m.unit.trim().is_empty()
                || m.instrument.trim().is_empty();
            if blank || !m.value.is_finite() {
                return Err(format!(
                    "measurement `{}` needs a name, a finite value, a unit and an instrument",
                    m.name
                ));
            }
            if !(m.resolution.is_finite() && m.resolution > 0.0) {
                return Err(format!(
                    "measurement `{}` needs the instrument's resolution, above zero",
                    m.name
                ));
            }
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
