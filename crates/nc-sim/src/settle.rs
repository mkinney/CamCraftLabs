//! Settling the machine runs against the simulator (CamCraftLabs#174): every record of a
//! machine is compared with nc-sim (accepted or refused) and with the machine file (the
//! measured peck gap), and every program of the test set needs a real record. A difference
//! is settled when the record's `difference` cites a fact (document and page), or when the
//! simulator or the machine file is fixed so that it goes away. Provenance: our own
//! comparison over the record format of `run_record` (CamCraftLabs#99, #172).

use std::path::Path;

use crate::machine::Machine;
use crate::rules::Rules;
use crate::run_record::{Comparison, Measurement, RunRecord};
use crate::simulate;

/// The measurement names of the run sheet that the machine file's peck gap predicts.
pub const GAP_MEASUREMENTS: [&str; 2] = ["G73 peck gap", "G83 re-entry gap"];

/// The program of the set whose record must carry each peck-gap measurement.
pub const GAP_PROGRAMS: [(&str, &str); 2] = [
    ("08-g73-peck-gap.nc", GAP_MEASUREMENTS[0]),
    ("09-g83-peck-gap.nc", GAP_MEASUREMENTS[1]),
];

/// The peck-gap measurement that a record of `program` must carry, if any.
pub fn required_gap(program: &str) -> Option<&'static str> {
    let file = Path::new(program).file_name()?.to_str()?;
    GAP_PROGRAMS
        .iter()
        .find(|(p, _)| *p == file)
        .map(|(_, name)| *name)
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

/// Why a measured peck gap does not match the machine file, or `None`. A measurement
/// that is not a peck gap gives `None` (nc-sim does not model the cut part).
pub fn gap_difference(m: &Measurement, machine: &Machine) -> Option<String> {
    if !GAP_MEASUREMENTS.contains(&m.name.as_str()) {
        return None;
    }
    let per_machine_unit = match (machine.units.as_str(), m.unit.as_str()) {
        ("inch", "in") | ("mm", "mm") => 1.0,
        ("inch", "mm") => 25.4,
        ("mm", "in") => 1.0 / 25.4,
        _ => return Some(format!("{}: unit `{}` is not in or mm", m.name, m.unit)),
    };
    let expected = machine.cycles.peck_clearance * per_machine_unit;
    // A reading one step off must give the same answer in both directions; the relative
    // slack absorbs the binary rounding of decimal values such as 0.009 - 0.010.
    ((m.value - expected).abs() > m.resolution * (1.0 + 1e-9)).then(|| {
        format!(
            "{}: measured {} {u}, the machine file gives {expected:.4} {u} (resolution {} {u})",
            m.name,
            m.value,
            m.resolution,
            u = m.unit
        )
    })
}

/// Where one record stands against nc-sim (`run` is the simulation of its program).
pub fn check_record(r: &RunRecord, run: &crate::Run, machine: &Machine) -> State {
    if let Some(name) = required_gap(&r.program)
        && !r.measurement.iter().any(|m| m.name == name)
    {
        return State::Open(format!(
            "no `{name}` measurement: record it with that exact name \
             (blank records of lane/nc-sim-machine/RUN-SHEET.md)"
        ));
    }
    let comparison = r.compare(run);
    let mut differs: Vec<String> = r
        .measurement
        .iter()
        .filter_map(|m| gap_difference(m, machine))
        .collect();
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
