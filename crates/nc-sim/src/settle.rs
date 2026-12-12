//! Settling the machine runs against the simulator (CamCraftLabs#174): every record of a
//! machine is compared with nc-sim (accepted or refused, and the DRO reading of a travel
//! program against the simulated path) and with the machine file (the measured peck gap),
//! and every program of the test set needs a real record. A difference
//! is settled when the record's `difference` cites a fact (document and page), or when the
//! simulator or the machine file is fixed so that it goes away. Provenance: our own
//! comparison over the record format of `run_record` (CamCraftLabs#99, #172).

use std::path::Path;

use crate::machine::Machine;
use crate::rules::Rules;
use crate::run_record::{Comparison, RunRecord};
use crate::simulate;

/// The programs of the set whose record must carry a measurement with this `checks` key:
/// the DRO reading at the far end of a travel program, the G73 peck gap and the G83
/// re-entry gap.
pub const REQUIRED_CHECKS: [(&str, &str); 5] = [
    ("02-x-travel.nc", "path.x_max"),
    ("03-y-travel.nc", "path.y_max"),
    ("04-z-travel.nc", "path.z_max"),
    ("08-g73-peck-gap.nc", "cycles.peck_clearance"),
    ("09-g83-peck-gap.nc", "cycles.peck_clearance"),
];

/// The value that a record of an accepted run of `program` must check, if any.
pub fn required_check(program: &str) -> Option<&'static str> {
    let file = Path::new(program).file_name()?.to_str()?;
    REQUIRED_CHECKS
        .iter()
        .find(|(p, _)| *p == file)
        .map(|(_, key)| *key)
}

/// Where one record stands.
#[derive(Debug, Clone, PartialEq)]
pub enum State {
    /// The machine and nc-sim agree, and the record states no difference.
    Agrees,
    /// They differ, and the record's `difference` explains it. The text says what differs.
    Explained(String),
    /// Not settled: the text says what is left to do.
    Open(String),
    /// nc-sim claims nothing for this program and no measurement differs.
    NotSimulated,
}

/// One record and where it stands.
#[derive(Debug, Clone, PartialEq)]
pub struct RecordCheck {
    pub record: String,
    pub program: String,
    pub sample: bool,
    pub state: State,
}

/// All records of a machine, and the programs of the set with no real record.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Settlement {
    pub checks: Vec<RecordCheck>,
    /// Program file names of the set that have no real (`sample = false`) record.
    pub missing: Vec<String>,
}

impl Settlement {
    /// Real records that are not settled.
    pub fn open(&self) -> usize {
        self.real()
            .filter(|c| matches!(c.state, State::Open(_)))
            .count()
    }

    fn real(&self) -> impl Iterator<Item = &RecordCheck> {
        self.checks.iter().filter(|c| !c.sample)
    }

    /// Every program has a real record and every real record agrees or is explained.
    pub fn settled(&self) -> bool {
        self.missing.is_empty() && self.open() == 0 && self.real().next().is_some()
    }
}

/// Where one record stands against nc-sim (`run` is the simulation of its program).
/// Measurements are compared with the machine file or the simulated path by
/// [`RunRecord::measurement_differences`] (their `checks` key); a measurement with no
/// `checks` is not compared (nc-sim does not model the cut part). A run that the machine
/// refused has nothing to measure, so it needs no measurement.
pub fn check_record(r: &RunRecord, run: &crate::Run, machine: &Machine) -> State {
    if let Some(key) = required_check(&r.program)
        && r.result == "accepted"
        && !r
            .measurement
            .iter()
            .any(|m| m.checks.as_deref() == Some(key))
    {
        return State::Open(format!(
            "no measurement with `checks = \"{key}\"`: record it as the blank record \
             of lane/nc-sim-machine/RUN-SHEET.md shows"
        ));
    }
    let comparison = r.compare(run);
    let mut differs = r.measurement_differences(machine, run);
    if let Comparison::Differs(t) = &comparison {
        differs.insert(0, t.clone());
    }
    let stated = !r.difference.trim().is_empty();
    match (differs.is_empty(), stated) {
        (true, true) => State::Open("a difference is stated but there is none".to_string()),
        (true, false) if comparison == Comparison::NotSimulated => State::NotSimulated,
        (true, false) => State::Agrees,
        (false, true) => State::Explained(differs.join("; ")),
        (false, false) => State::Open(format!(
            "{}; fix nc-sim or the machine file, or explain it in `difference` with the \
             document and page",
            differs.join("; ")
        )),
    }
}

/// Checks every record in `records` against nc-sim, and lists the programs of `set` (the
/// folder of the test programs) that have no real record. Paths in a record are read from
/// `root`. A record that does not read is an error.
pub fn settle(
    root: &Path,
    records: &Path,
    set: &Path,
    rules: &Rules,
    machine: &Machine,
) -> Result<Settlement, String> {
    let mut out = Settlement::default();
    for path in toml_files(records)? {
        let name = file_name(&path);
        let text = std::fs::read_to_string(&path).map_err(|e| format!("{name}: {e}"))?;
        let r = RunRecord::from_toml(&text).map_err(|e| format!("{name}: {e}"))?;
        let program = root.join(&r.program);
        let source = std::fs::read_to_string(&program)
            .map_err(|e| format!("{name}: {}: {e}", program.display()))?;
        let state = check_record(&r, &simulate(&source, rules, machine), machine);
        out.checks.push(RecordCheck {
            record: name,
            program: r.program,
            sample: r.sample,
            state,
        });
    }
    let mut programs: Vec<String> = std::fs::read_dir(set)
        .map_err(|e| format!("{}: {e}", set.display()))?
        .filter_map(|e| e.ok().map(|e| file_name(&e.path())))
        .filter(|n| n.ends_with(".nc"))
        .collect();
    programs.sort();
    out.missing = programs
        .into_iter()
        .filter(|p| {
            !out.real().any(|c| {
                Path::new(&c.program)
                    .file_name()
                    .is_some_and(|f| f == p.as_str())
            })
        })
        .collect();
    Ok(out)
}

fn toml_files(dir: &Path) -> Result<Vec<std::path::PathBuf>, String> {
    let mut paths: Vec<_> = std::fs::read_dir(dir)
        .map_err(|e| format!("{}: {e}", dir.display()))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "toml"))
        .collect();
    paths.sort();
    Ok(paths)
}

fn file_name(p: &Path) -> String {
    p.file_name()
        .map_or(String::new(), |n| n.to_string_lossy().to_string())
}

/// A Markdown report: one row for each record, then what is left.
pub fn markdown(s: &Settlement, machine: &str) -> String {
    let mut md = format!("# Machine runs against nc-sim: {machine}\n\n");
    if !s.checks.is_empty() {
        md.push_str("| record | program | state |\n|---|---|---|\n");
        for c in &s.checks {
            let state = match &c.state {
                State::Agrees => "agrees".to_string(),
                State::Explained(t) => format!("explained in the record: {t}"),
                State::Open(t) => format!("**open**: {t}"),
                State::NotSimulated => "not simulated by nc-sim".to_string(),
            };
            let kind = if c.sample { " (sample)" } else { "" };
            md.push_str(&format!(
                "| {}{kind} | {} | {} |\n",
                c.record,
                c.program,
                state.replace('|', "\\|")
            ));
        }
        md.push('\n');
    }
    let real = s.real().count();
    md.push_str(&format!(
        "- real records: {real}; open: {}\n- programs with no real record: {}\n",
        s.open(),
        if s.missing.is_empty() {
            "none".to_string()
        } else {
            s.missing.join(", ")
        }
    ));
    md.push_str(if s.settled() {
        "- settled: every program has a real record, and each agrees or is explained.\n"
    } else {
        "- **not settled**. Run and record the programs as lane/nc-sim-machine/RUN-SHEET.md \
         says (CamCraftLabs#173).\n"
    });
    md
}
