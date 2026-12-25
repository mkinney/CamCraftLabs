//! Test lane over a CamCraft checkout (CamCraftLabs#7): maps each posted
//! program to the rule set of its post family (a table kept as data), lints
//! it, and puts seeded faults into in-memory copies of real programs to show
//! that the lane fails on them. Rules are control-manual facts (see `rules`).

use std::collections::BTreeMap;
use std::path::Path;

use serde::Deserialize;

use crate::glob::matches;
use crate::{Finding, LintReport, RuleSet, Severity, Unchecked, lint, lint_report};

/// The family table: which files of a checkout are programs, and which rule
/// set applies to each. The first family whose pattern matches a file wins.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Families {
    /// Directories, relative to the checkout, that hold posted programs.
    pub roots: Vec<String>,
    /// File-name patterns of programs (other files under the roots are ignored).
    pub programs: Vec<String>,
    #[serde(rename = "family")]
    pub families: Vec<Family>,
    /// Machine of each catalog case, by its directory: see [`Families::read_cases`].
    #[serde(skip)]
    pub cases: BTreeMap<String, String>,
}

/// The one key of a catalog case's `case.toml` that the lane needs.
#[derive(Debug, Deserialize)]
struct Case {
    machine: Option<String>,
}

/// One post family.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Family {
    /// Path patterns relative to the checkout (`*` in a segment, `**` for segments).
    pub patterns: Vec<String>,
    /// Machine names (`*` as in a path segment) whose programs belong to this
    /// family. It limits only a program whose catalog case names its machine;
    /// empty means any machine.
    #[serde(default)]
    pub machines: Vec<String>,
    /// Rule set id (`rules/<id>.toml`); none means the file is not linted.
    pub rules: Option<String>,
    /// The file goes into the rs274 read-back job.
    #[serde(default)]
    pub readback: bool,
    /// The file goes into the Grbl simulator read-back job (CamCraftLabs#26).
    #[serde(default)]
    pub grbl_sim: bool,
    /// Which post this is, and why it is (not) linted or read back.
    pub note: String,
}

/// A fault to put into a copy of a program: the first `find` becomes `replace`.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fault {
    /// The rule that must fire.
    pub rule: String,
    pub file: String,
    pub find: String,
    pub replace: String,
    /// What the fault is, in a few words.
    pub what: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct FaultFile {
    #[serde(rename = "fault")]
    faults: Vec<Fault>,
}

/// Reads a seeded-fault file.
pub fn faults_from_toml(text: &str) -> Result<Vec<Fault>, String> {
    let f: FaultFile = toml::from_str(text).map_err(|e| format!("fault file: {e}"))?;
    Ok(f.faults)
}

impl Families {
    pub fn from_toml(text: &str) -> Result<Self, String> {
        toml::from_str(text).map_err(|e| format!("family file: {e}"))
    }

    /// Reads the machine of every catalog case (`case.toml` beside the program)
    /// under the roots. A catalog directory sorts cases by kind of work, not by
    /// control, so the path alone does not tell the post (CamCraftLabs#1167).
    pub fn read_cases(&mut self, checkout: &Path) -> Result<(), String> {
        let mut files = Vec::new();
        for root in &self.roots {
            let dir = checkout.join(root);
            if dir.is_dir() {
                walk(&dir, root, &|n| n == "case.toml", &mut files)?;
            }
        }
        for path in files {
            let case: Case =
                toml::from_str(&read(checkout, &path)?).map_err(|e| format!("{path}: {e}"))?;
            if let (Some((dir, _)), Some(m)) = (path.rsplit_once('/'), case.machine) {
                self.cases.insert(dir.to_string(), m);
            }
        }
        Ok(())
    }

    /// The family of a program path, if any. A case whose machine no family
    /// names has none: it is "not mapped", not linted with another control's rules.
    pub fn family_of(&self, path: &str) -> Option<&Family> {
        let machine = path.rsplit_once('/').and_then(|(d, _)| self.cases.get(d));
        self.families.iter().find(|f| {
            f.patterns.iter().any(|p| matches(p, path))
                && (f.machines.is_empty()
                    || machine.is_none_or(|m| f.machines.iter().any(|p| matches(p, m))))
        })
    }

    /// Leaves a family without a rule set when its set is not in `loaded`
    /// (for a partial directory of generated sets), so its programs are not linted.
    pub fn without_missing_sets(&mut self, loaded: &BTreeMap<String, RuleSet>) {
        for f in &mut self.families {
            if f.rules
                .as_deref()
                .is_some_and(|id| !loaded.contains_key(id))
            {
                f.rules = None;
            }
        }
    }

    /// The rule set ids that the table names.
    pub fn rule_set_ids(&self) -> Vec<&str> {
        let mut ids: Vec<&str> = self
            .families
            .iter()
            .filter_map(|f| f.rules.as_deref())
            .collect();
        ids.sort_unstable();
        ids.dedup();
        ids
    }

    fn is_program(&self, name: &str) -> bool {
        self.programs.iter().any(|p| matches(p, name))
    }

    /// All programs under the roots of a checkout, as sorted `/`-separated
    /// paths relative to it. A missing root is an error: the checkout is
    /// not the layout the table was written for.
    pub fn programs_in(&self, checkout: &Path) -> Result<Vec<String>, String> {
        let mut out = Vec::new();
        for root in &self.roots {
            let dir = checkout.join(root);
            if !dir.is_dir() {
                return Err(format!("{}: root not found in checkout", dir.display()));
            }
            walk(&dir, root, &|n| self.is_program(n), &mut out)?;
        }
        out.sort();
        Ok(out)
    }
}

/// Adds the files under `dir` whose name `keep` accepts, as `rel/...` paths.
fn walk(
    dir: &Path,
    rel: &str,
    keep: &dyn Fn(&str) -> bool,
    out: &mut Vec<String>,
) -> Result<(), String> {
    let entries = std::fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    for entry in entries {
        let entry = entry.map_err(|e| format!("{}: {e}", dir.display()))?;
        let name = entry.file_name().to_string_lossy().into_owned();
        let path = format!("{rel}/{name}");
        let kind = entry.file_type().map_err(|e| format!("{path}: {e}"))?;
        if kind.is_dir() {
            walk(&entry.path(), &path, keep, out)?;
        } else if kind.is_file() && keep(&name) {
            out.push(path);
        }
    }
    Ok(())
}

/// Loads `rules/<id>.toml` for every rule set the table names, and checks
/// that each file states the same control id as its name.
pub fn load_rule_sets(dir: &Path, fam: &Families) -> Result<BTreeMap<String, RuleSet>, String> {
    load_sets(dir, fam, false)
}

/// Like [`load_rule_sets`], but a family whose file is not in `dir` is left out
/// (its programs are then not linted), for a directory of generated rule sets
/// that covers only some controls (CamCraftLabs#8).
pub fn load_rule_sets_partial(
    dir: &Path,
    fam: &Families,
) -> Result<BTreeMap<String, RuleSet>, String> {
    load_sets(dir, fam, true)
}

fn load_sets(
    dir: &Path,
    fam: &Families,
    partial: bool,
) -> Result<BTreeMap<String, RuleSet>, String> {
    let mut sets = BTreeMap::new();
    for id in fam.rule_set_ids() {
        let path = dir.join(format!("{id}.toml"));
        if partial && !path.exists() {
            continue;
        }
        let text =
            std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let set = RuleSet::from_toml(&text).map_err(|e| format!("{}: {e}", path.display()))?;
        if set.control != id {
            return Err(format!(
                "{}: control is `{}`, expected `{id}`",
                path.display(),
                set.control
            ));
        }
        sets.insert(id.to_string(), set);
    }
    Ok(sets)
}

/// The lane result for one program.
#[derive(Debug, Clone)]
pub struct FileResult {
    pub path: String,
    /// The rule set used, or none when the family has no rule set.
    pub rules: Option<String>,
    /// The family note; empty for a file no family matched.
    pub note: String,
    pub mapped: bool,
    pub findings: Vec<Finding>,
    /// What the rules did not check in it.
    pub unchecked: Vec<Unchecked>,
}

/// The outcome of one seeded fault.
#[derive(Debug, Clone)]
pub struct SeedResult {
    pub fault: Fault,
    /// Did the rule fire with severity error (so that the lane fails)?
    pub caught: bool,
    /// Why the fault could not be put in, or what fired instead.
    pub detail: String,
}

/// The whole lane run.
#[derive(Debug, Clone, Default)]
pub struct Lane {
    pub files: Vec<FileResult>,
    pub seeds: Vec<SeedResult>,
}

impl Lane {
    /// Error findings on the corpus.
    pub fn errors(&self) -> usize {
        self.count(Severity::Error)
    }

    pub fn warnings(&self) -> usize {
        self.count(Severity::Warning)
    }

    fn count(&self, sev: Severity) -> usize {
        self.files
            .iter()
            .flat_map(|f| &f.findings)
            .filter(|x| x.severity == sev)
            .count()
    }

    /// The lane fails on an error finding or on a seeded fault it misses.
    pub fn failed(&self) -> bool {
        self.errors() > 0 || self.seeds.iter().any(|s| !s.caught)
    }
}

/// Lints every program of a checkout with the rule set of its family.
pub fn run(
    checkout: &Path,
    fam: &Families,
    sets: &BTreeMap<String, RuleSet>,
) -> Result<Vec<FileResult>, String> {
    let mut out = Vec::new();
    for path in fam.programs_in(checkout)? {
        let family = fam.family_of(&path);
        let rules = family.and_then(|f| f.rules.clone());
        let report = match &rules {
            Some(id) => lint_report(&read(checkout, &path)?, rule_set(sets, id)?),
            None => LintReport::default(),
        };
        out.push(FileResult {
            path,
            rules,
            note: family.map(|f| f.note.clone()).unwrap_or_default(),
            mapped: family.is_some(),
            findings: report.findings,
            unchecked: report.unchecked,
        });
    }
    Ok(out)
}

/// Puts each fault into an in-memory copy of its program and lints the copy
/// with the program's rule set. The fault is caught when its rule fires with
/// severity error. A fault whose text is not in the program is not caught:
/// the fault file is stale and must be fixed.
pub fn seed(
    checkout: &Path,
    fam: &Families,
    sets: &BTreeMap<String, RuleSet>,
    faults: &[Fault],
) -> Vec<SeedResult> {
    faults
        .iter()
        .map(|f| {
            let (caught, detail) = match seed_one(checkout, fam, sets, f) {
                Ok(r) => r,
                Err(e) => (false, e),
            };
            SeedResult {
                fault: f.clone(),
                caught,
                detail,
            }
        })
        .collect()
}

fn seed_one(
    checkout: &Path,
    fam: &Families,
    sets: &BTreeMap<String, RuleSet>,
    f: &Fault,
) -> Result<(bool, String), String> {
    let id = fam
        .family_of(&f.file)
        .and_then(|x| x.rules.as_deref())
        .ok_or_else(|| format!("{}: no rule set for this file", f.file))?;
    let text = read(checkout, &f.file)?;
    if !text.contains(&f.find) {
        return Err(format!("`{}` not found in {}", f.find, f.file));
    }
    let faulty = text.replacen(&f.find, &f.replace, 1);
    let found = lint(&faulty, rule_set(sets, id)?);
    let hit = found.iter().find(|x| x.rule == f.rule);
    Ok(match hit {
        Some(x) if x.severity == Severity::Error => {
            (true, format!("line {}: {}", x.line, x.message))
        }
        Some(x) => (false, format!("fired as a warning at line {}", x.line)),
        None => {
            let others: Vec<&str> = found.iter().map(|x| x.rule.as_str()).collect();
            (
                false,
                format!("{} did not fire (fired: {others:?})", f.rule),
            )
        }
    })
}

fn rule_set<'a>(sets: &'a BTreeMap<String, RuleSet>, id: &str) -> Result<&'a RuleSet, String> {
    sets.get(id)
        .ok_or_else(|| format!("rule set `{id}` not loaded"))
}

fn read(checkout: &Path, rel: &str) -> Result<String, String> {
    let path = checkout.join(rel);
    std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))
}

#[cfg(test)]
#[path = "lane_tests.rs"]
mod tests;
