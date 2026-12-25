//! Check results on the changed outputs of a card (CamCraftLabs#31). nc-lint
//! runs here, as a library, with the family table of the nc-lint lane. The
//! formula checks run on the findings report of the camcraft-oracle harness.
//! The checks that need an outside program are listed as `not-run` with the
//! reason, never as a pass.

use std::collections::BTreeMap;

use findings::Finding;
use nc_lint::lane::Families;
use nc_lint::{RuleSet, Severity, lint_report};
use serde::{Deserialize, Serialize};

use crate::card::{Kind, Output, Status, Tree};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CheckStatus {
    Pass,
    Fail,
    /// Nothing failed, but a part of the input was not checked: not a pass.
    Incomplete,
    NotRun,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CheckFile {
    pub path: String,
    pub rules: String,
    pub errors: usize,
    pub warnings: usize,
    /// The first findings: `line N: rule: message`.
    pub findings: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CheckResult {
    pub name: String,
    pub status: CheckStatus,
    pub detail: String,
    pub files: Vec<CheckFile>,
    /// Findings in the shared form, one line each (`RULE [severity]: what
    /// (measured)`). A check that reports findings in that form fills this;
    /// older cards read back with it empty.
    #[serde(default)]
    pub findings: Vec<String>,
}

/// A check that was not run, and why.
pub fn not_run(name: &str, why: &str) -> CheckResult {
    CheckResult {
        name: name.to_string(),
        status: CheckStatus::NotRun,
        detail: why.to_string(),
        files: Vec::new(),
        findings: Vec::new(),
    }
}

/// One finding as a single line of the card.
fn finding_line(f: &Finding) -> String {
    let mut s = format!("{} [{}]: {}", f.rule_id, f.severity.label(), f.what);
    if let Some(m) = &f.why.measured {
        s.push_str(&format!(" ({m})"));
    }
    if let Some(d) = &f.location.detail {
        s.push_str(&format!(" - {d}"));
    }
    s
}

/// A head finding counts as `also at the base` when its measured relative
/// difference is no larger than the base's by more than this relative margin:
/// the two harness runs of the same code can differ by floating-point noise,
/// and a real worsening is far above it. The margin keeps noise from failing a
/// card; it is not a tolerance for a real difference (CamCraftLabs#31, B1).
const MEASURE_TOL: f64 = 1e-6;

/// Where a head's finding stands against the baseline report.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mark {
    /// The base carries the same rule and the same CamCraft function, with no
    /// larger a measured difference.
    Also,
    /// The base carries no such rule and function.
    New,
    /// The base carries the rule and the function, but the head's measured
    /// difference is larger than the base's.
    Worse,
}

impl Mark {
    fn tag(self) -> &'static str {
        match self {
            Mark::Also => "also at the base",
            Mark::New => "new at this head",
            Mark::Worse => "worse at this head",
        }
    }
}

/// The formula checks of one head (CamCraftLabs#31): the findings report that
/// the camcraft-oracle harness (`harness/camcraft-oracle`, with
/// `FORMULA_FINDINGS_JSON`) wrote for this head, in the shared finding form of
/// `crates/formulas`. `base` is the same report for the card's base commit:
/// the merge-base the PR branched from, the commit the card's output diff is
/// taken against. A head finding is marked `also at the base` when the base
/// report carries the same rule and the same CamCraft function and the head's
/// measured relative difference is no larger than the base's within
/// [`MEASURE_TOL`]; a finding the base does not carry is `new at this head`,
/// and one the base carries with a smaller difference is `worse at this head`;
/// either fails the check, so a head that breaks another function under a
/// known rule, or makes a known finding worse, cannot pass as one that adds
/// none. Without a base report the marking is absent and every finding fails,
/// as before. The card does not build CamCraft itself: with no head report the
/// caller keeps the check `not-run`, never a pass.
pub fn formula_findings(json: &str, base: Option<&str>) -> Result<CheckResult, String> {
    let report = findings::Report::from_json(json)?;
    // The baseline keyed by rule plus CamCraft function: one rule covers more
    // than one function (`FORMULA-SPINDLE-SPEED` is the rule of both
    // `tools::cutting::rpm_for` and `tools::turning_data::rpm_at`), so a rule
    // id alone would call a finding of another function a known one (B1).
    // When a report carries the same key twice, the larger difference stands.
    let base_by_key: Option<BTreeMap<(String, String), f64>> = match base {
        Some(b) => {
            let mut m: BTreeMap<(String, String), f64> = BTreeMap::new();
            for f in &findings::Report::from_json(b)?.findings {
                let key = (
                    f.rule_id.clone(),
                    formulas::check::camcraft_fn_of(f)?.to_string(),
                );
                let rel = formulas::check::measured_rel_of(f)?;
                m.entry(key)
                    .and_modify(|r| *r = (*r).max(rel))
                    .or_insert(rel);
            }
            Some(m)
        }
        None => None,
    };
    let marked: Vec<(String, Option<Mark>)> = report
        .findings
        .iter()
        .map(|f| {
            let mark = match &base_by_key {
                None => None,
                Some(m) => {
                    let key = (
                        f.rule_id.clone(),
                        formulas::check::camcraft_fn_of(f)?.to_string(),
                    );
                    let rel = formulas::check::measured_rel_of(f)?;
                    Some(match m.get(&key) {
                        None => Mark::New,
                        Some(&base_rel) if rel <= base_rel * (1.0 + MEASURE_TOL) => Mark::Also,
                        Some(_) => Mark::Worse,
                    })
                }
            };
            Ok((finding_line(f), mark))
        })
        .collect::<Result<Vec<_>, String>>()?;
    let n = report.findings.len();
    let count = |mark: Mark| marked.iter().filter(|(_, m)| *m == Some(mark)).count();
    let (also, new, worse) = (count(Mark::Also), count(Mark::New), count(Mark::Worse));
    let (status, detail) = match (base_by_key.is_some(), n, new + worse) {
        (_, 0, _) => (
            CheckStatus::Pass,
            format!(
                "the camcraft-oracle harness at this head: every formula check agrees with the published formulas (tolerance {})",
                formulas::check::AGREE
            ),
        ),
        (false, _, _) => (
            CheckStatus::Fail,
            format!(
                "{n} CamCraft function(s) differ from the published formulas at this head (camcraft-oracle harness, tolerance {})",
                formulas::check::AGREE
            ),
        ),
        (true, _, 0) => (
            CheckStatus::Pass,
            format!(
                "{n} CamCraft function(s) differ at this head; all {n} also differ at the card's base and none is worse there, so this head adds none (camcraft-oracle harness, tolerance {})",
                formulas::check::AGREE
            ),
        ),
        (true, _, _) => (
            CheckStatus::Fail,
            format!(
                "{n} CamCraft function(s) differ at this head: {new} new at this head, {worse} worse at this head, {also} also at the base (camcraft-oracle harness, tolerance {})",
                formulas::check::AGREE
            ),
        ),
    };
    let findings = marked
        .into_iter()
        .map(|(line, mark)| match mark {
            Some(m) => format!("{line} [{}]", m.tag()),
            None => line,
        })
        .collect();
    Ok(CheckResult {
        name: "formula-checks".to_string(),
        status,
        detail,
        files: Vec::new(),
        findings,
    })
}

const SHOWN: usize = 5;

/// Lints the changed or added programs of the head with the rule set of their
/// post family. A program whose family has no rule set is counted as skipped.
pub fn nc_lint(
    head: &Tree,
    outputs: &[Output],
    fam: &Families,
    sets: &BTreeMap<String, RuleSet>,
) -> CheckResult {
    let mut files = Vec::new();
    let (mut skipped, mut seen, mut holes) = (0, 0, 0);
    for o in outputs {
        let moved = matches!(o.status, Status::Changed | Status::Added);
        let Some(text) = head
            .get(&o.path)
            .filter(|_| moved && o.kind == Kind::Program)
        else {
            continue;
        };
        seen += 1;
        let id = fam.family_of(&o.path).and_then(|f| f.rules.as_deref());
        let Some(set) = id.and_then(|i| sets.get(i)) else {
            skipped += 1;
            continue;
        };
        let report = lint_report(text, set);
        holes += report.unchecked.len();
        let found = report.findings;
        let unchecked = report.unchecked.iter();
        let count = |sev: Severity| found.iter().filter(|f| f.severity == sev).count();
        files.push(CheckFile {
            path: o.path.clone(),
            rules: set.control.clone(),
            errors: count(Severity::Error),
            warnings: count(Severity::Warning),
            findings: found
                .iter()
                .map(|f| format!("line {}: {}: {}", f.line, f.rule, f.message))
                .chain(unchecked.map(|u| format!("line {}: not checked: {}", u.line, u.reason)))
                .take(SHOWN)
                .collect(),
        });
    }
    let errors: usize = files.iter().map(|f| f.errors).sum();
    let warnings: usize = files.iter().map(|f| f.warnings).sum();
    CheckResult {
        name: "nc-lint".to_string(),
        status: if errors > 0 {
            CheckStatus::Fail
        } else if holes > 0 {
            CheckStatus::Incomplete
        } else {
            CheckStatus::Pass
        },
        detail: format!(
            "{seen} changed programs, {} linted, {skipped} without a rule set; {errors} errors, {warnings} warnings, {holes} parts not checked",
            files.len()
        ),
        files,
        findings: Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::card::compare;

    const FAM: &str = r#"
roots = ["examples/catalog"]
programs = ["*.nc"]
[[family]]
patterns = ["examples/catalog/2d/**"]
rules = "fanuc-0if-mc"
note = "t"
"#;

    fn rules() -> BTreeMap<String, RuleSet> {
        let text = std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../rules/generated/fanuc-0if-mc.toml"
        ))
        .unwrap();
        let mut m = BTreeMap::new();
        m.insert(
            "fanuc-0if-mc".to_string(),
            RuleSet::from_toml(&text).unwrap(),
        );
        m
    }

    fn outs(base: &Tree, head: &Tree) -> Vec<Output> {
        compare(base, head).into_iter().map(|x| x.0).collect()
    }

    #[test]
    fn unchanged_programs_are_not_linted() {
        let fam = Families::from_toml(FAM).unwrap();
        let t: Tree = [(
            "examples/catalog/2d/a/a.nc".to_string(),
            "G0 X1\n".to_string(),
        )]
        .into();
        let r = nc_lint(&t, &outs(&t, &t), &fam, &rules());
        assert_eq!(r.status, CheckStatus::Pass);
        assert!(r.detail.starts_with("0 changed programs"), "{}", r.detail);
    }

    #[test]
    fn program_without_family_rules_is_skipped_not_passed_silently() {
        let fam = Families::from_toml(FAM).unwrap();
        let p = "examples/catalog/turning/a/a.nc".to_string();
        let head: Tree = [(p, "G0 X1\n".to_string())].into();
        let r = nc_lint(&head, &outs(&Tree::new(), &head), &fam, &rules());
        assert!(r.detail.contains("1 without a rule set"), "{}", r.detail);
        assert!(r.files.is_empty());
    }

    #[test]
    fn a_program_with_a_macro_statement_is_not_a_pass() {
        let fam = Families::from_toml(FAM).unwrap();
        let p = "examples/catalog/2d/a/a.nc".to_string();
        let head: Tree = [(p, "%\nG90 G54 G00 X0. Y0.\nG00 X#1\nM30\n%\n".to_string())].into();
        let r = nc_lint(&head, &outs(&Tree::new(), &head), &fam, &rules());
        assert_eq!(r.status, CheckStatus::Incomplete, "{r:?}");
        assert_eq!(
            r.files[0].findings,
            ["line 3: not checked: macro statement"]
        );
    }

    #[test]
    fn changed_program_is_linted_and_counted() {
        let fam = Families::from_toml(FAM).unwrap();
        let p = "examples/catalog/2d/a/a.nc".to_string();
        // X40 without a decimal point: the seeded fault of rule FANUC-0IF-MC-01.
        let head: Tree = [(p, "%\nO0001 (T)\nG01 X40 Y-3. Z-2. F500.\n%\n".to_string())].into();
        let r = nc_lint(&head, &outs(&Tree::new(), &head), &fam, &rules());
        assert_eq!(r.files.len(), 1);
        assert_eq!(r.files[0].rules, "fanuc-0if-mc");
        assert_eq!(r.status, CheckStatus::Fail, "{r:?}");
        assert!(
            r.files[0]
                .findings
                .iter()
                .any(|f| f.contains("FANUC-0IF-MC-01"))
        );
    }
}
