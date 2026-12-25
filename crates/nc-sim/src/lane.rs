//! The lane: simulates every posted program of a CamCraft checkout that the lane file
//! selects, compares each with the reader's output, and checks the seeded faults.
//! Provenance: our own harness, modelled on nc-lint's lane (CamCraftLabs#7).

use std::collections::BTreeMap;
use std::path::Path;

use nc_lint::canon;
use nc_lint::glob;
use serde::Deserialize;

use crate::collision::{self, Collision};
use crate::compare::{Verdict, compare};
use crate::interp::simulate;
use crate::issue::{Issue, Outcome, Run};
use crate::machine::Machine;
use crate::rules::Rules;
use crate::timing::{CycleTime, cycle_time};

/// The lane file (`lane/nc-sim-lane.toml`).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LaneConfig {
    /// Folders of the checkout that are searched.
    pub roots: Vec<String>,
    /// Path patterns of the programs of the machine (`*` in a segment, `**` for segments).
    pub include: Vec<String>,
    #[serde(default)]
    pub explained: Vec<Explained>,
}

/// A known difference between the simulator and the reader, with its reason.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Explained {
    pub id: String,
    pub file: String,
    /// `outcome` or `path`.
    pub kind: String,
    /// Text that the difference message must contain.
    pub contains: String,
    pub reason: String,
}

/// One seeded fault (`lane/nc-sim-faults.toml`).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fault {
    pub id: String,
    /// The rule that must fire.
    pub rule: String,
    pub file: String,
    pub find: String,
    pub replace: String,
    pub what: String,
    /// `refusal` (the control stops) or `finding` (a machine limit).
    pub expect: String,
    /// What rs274 does with the faulty program: `refuse` or `accept`. Checked when the lane
    /// has rs274 output for the faults. Where it differs from the simulator, `reader_note` says why.
    #[serde(default)]
    pub reader: Option<String>,
    #[serde(default)]
    pub reader_note: Option<String>,
}

#[derive(Debug, Deserialize)]
struct FaultFile {
    fault: Vec<Fault>,
}

impl LaneConfig {
    pub fn from_toml(text: &str) -> Result<Self, String> {
        toml::from_str(text).map_err(|e| format!("lane file: {e}"))
    }
}

/// Reads a faults file.
pub fn faults_from_toml(text: &str) -> Result<Vec<Fault>, String> {
    toml::from_str::<FaultFile>(text)
        .map(|f| f.fault)
        .map_err(|e| format!("faults file: {e}"))
}

#[derive(Debug)]
pub struct ProgramResult {
    pub path: String,
    pub run: Run,
    pub verdict: Option<Verdict>,
    /// The id of the explained-difference entry that covers a difference.
    pub explained: Option<String>,
    /// The cycle time of an accepted program (`None` when the control would not run it).
    pub cycle: Option<CycleTime>,
    /// The collision check of the program against the machine file's geometry.
    pub collision: Collision,
}

#[derive(Debug)]
pub struct SeedResult {
    pub fault: Fault,
    pub caught: bool,
    pub detail: String,
    /// The faulty program, for the rs274 run.
    pub text: String,
    /// What rs274 did with it (`refused: ...` or `accepted`), and whether that is what the fault expects.
    pub reader: Option<(String, bool)>,
}

#[derive(Debug, Default)]
pub struct Lane {
    pub programs: Vec<ProgramResult>,
    pub seeds: Vec<SeedResult>,
}

impl Lane {
    /// Programs that the control would refuse, though CamCraft posted them.
    pub fn refused(&self) -> usize {
        self.programs
            .iter()
            .filter(|p| p.run.outcome == Outcome::Refused)
            .count()
    }

    /// Differences with the reader that no entry explains.
    pub fn unexplained(&self) -> usize {
        self.programs
            .iter()
            .filter(|p| {
                matches!(p.verdict, Some(Verdict::Outcome { .. } | Verdict::Path(_)))
                    && p.explained.is_none()
            })
            .count()
    }

    /// Programs with an `NS-COLLISION` finding: CamCraft posted a program that meets the machine.
    pub fn collided(&self) -> usize {
        self.programs
            .iter()
            .filter(|p| !p.collision.issues.is_empty())
            .count()
    }

    pub fn missed_seeds(&self) -> usize {
        self.seeds.iter().filter(|s| !s.caught).count()
    }

    /// Faults for which rs274 did something other than the fault file expects.
    pub fn reader_surprises(&self) -> usize {
        self.seeds
            .iter()
            .filter(|s| s.reader.as_ref().is_some_and(|r| !r.1))
            .count()
    }

    /// Programs that ran, but not to the end here or not compared with the machine.
    pub fn incomplete(&self) -> usize {
        let programs = self.programs.iter();
        programs.filter(|p| p.run.incomplete()).count()
    }

    pub fn failed(&self) -> bool {
        self.refused() > 0
            || self.collided() > 0
            || self.unexplained() > 0
            || self.missed_seeds() > 0
            || self.reader_surprises() > 0
    }
}

fn read(root: &Path, rel: &str) -> Result<String, String> {
    std::fs::read_to_string(root.join(rel)).map_err(|e| format!("{rel}: {e}"))
}

fn walk(dir: &Path, rel: &str, out: &mut Vec<String>) -> Result<(), String> {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return Ok(());
    };
    for entry in rd {
        let entry = entry.map_err(|e| format!("{}: {e}", dir.display()))?;
        let name = entry.file_name().to_string_lossy().to_string();
        let path = format!("{rel}/{name}");
        if entry.path().is_dir() {
            walk(&entry.path(), &path, out)?;
        } else {
            out.push(path);
        }
    }
    Ok(())
}

/// The programs of the checkout that the lane file selects, sorted.
pub fn programs_in(checkout: &Path, cfg: &LaneConfig) -> Result<Vec<String>, String> {
    let mut all = Vec::new();
    for root in &cfg.roots {
        walk(&checkout.join(root), root, &mut all)?;
    }
    all.retain(|p| cfg.include.iter().any(|pat| glob::matches(pat, p)));
    all.sort();
    Ok(all)
}

fn explain<'a>(cfg: &'a LaneConfig, path: &str, v: &Verdict) -> Option<&'a Explained> {
    let (kind, text) = match v {
        Verdict::Outcome { sim, reader } => ("outcome", format!("{sim} against {reader}")),
        Verdict::Path(d) => ("path", d.join("; ")),
        _ => return None,
    };
    cfg.explained
        .iter()
        .find(|e| e.kind == kind && glob::matches(&e.file, path) && text.contains(&e.contains))
}

/// Runs the lane. `canon_dir` holds `<program path>.canon` files from the reader.
pub fn run(
    checkout: &Path,
    cfg: &LaneConfig,
    rules: &Rules,
    machine: &Machine,
    canon_dir: Option<&Path>,
    faults: &[Fault],
    faulty_canon: Option<&Path>,
) -> Result<Lane, String> {
    let mut lane = Lane::default();
    for path in programs_in(checkout, cfg)? {
        let run = simulate(&read(checkout, &path)?, rules, machine);
        let verdict = match canon_dir {
            Some(dir) => {
                let text = read(dir, &format!("{path}.canon"))?;
                Some(compare(&run, &canon::parse(&text)))
            }
            None => None,
        };
        let explained = verdict
            .as_ref()
            .and_then(|v| explain(cfg, &path, v))
            .map(|e| e.id.clone());
        let cycle = (run.outcome == Outcome::Accepted).then(|| cycle_time(&run, machine));
        let collision = collision::check(&run, machine);
        lane.programs.push(ProgramResult {
            path,
            run,
            verdict,
            explained,
            cycle,
            collision,
        });
    }
    let mut cache: BTreeMap<String, String> = BTreeMap::new();
    for f in faults {
        if !cache.contains_key(&f.file) {
            cache.insert(f.file.clone(), read(checkout, &f.file)?);
        }
        let mut s = seed(f, &cache[&f.file], rules, machine)?;
        if let Some(dir) = faulty_canon {
            let run = canon::parse(&read(dir, &format!("{}.nc.canon", f.id))?);
            let (got, ok) = match (run.errors.first(), f.reader.as_deref()) {
                (Some(e), want) => (format!("refused: {}", e.message), want != Some("accept")),
                (None, want) => ("accepted".to_string(), want != Some("refuse")),
            };
            s.reader = Some((got, ok));
        }
        lane.seeds.push(s);
    }
    Ok(lane)
}

/// Every issue of a run: the simulator's own and the collision check's.
fn all_issues(run: &Run, machine: &Machine) -> Vec<Issue> {
    let mut issues = run.issues.clone();
    issues.extend(collision::check(run, machine).issues);
    issues
}

fn fires(issues: &[Issue], f: &Fault) -> bool {
    issues
        .iter()
        .any(|i| i.rule_id == f.rule && i.refusal == (f.expect == "refusal"))
}

/// Puts one fault into a copy of its program and checks that the rule fires,
/// and that it did not fire on the program as it was.
pub fn seed(f: &Fault, text: &str, rules: &Rules, machine: &Machine) -> Result<SeedResult, String> {
    if !text.contains(&f.find) {
        return Err(format!(
            "fault {}: `find` not found in {}: CamCraft changed the program; update the anchor",
            f.id, f.file
        ));
    }
    let before = all_issues(&simulate(text, rules, machine), machine);
    if fires(&before, f) {
        return Err(format!(
            "fault {}: rule {} already fires on the original",
            f.id, f.rule
        ));
    }
    let faulty = text.replacen(&f.find, &f.replace, 1);
    let after = all_issues(&simulate(&faulty, rules, machine), machine);
    let caught = fires(&after, f);
    let detail = after
        .iter()
        .map(|i| format!("{} line {}: {}", i.rule_id, i.line, i.what))
        .collect::<Vec<_>>()
        .join("; ");
    Ok(SeedResult {
        fault: f.clone(),
        caught,
        detail,
        text: faulty,
        reader: None,
    })
}
