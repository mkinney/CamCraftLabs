//! Check results on the changed outputs of a card (CamCraftLabs#31). nc-lint
//! runs here, as a library, with the family table of the nc-lint lane. The
//! formula checks run on the findings report of the camcraft-oracle harness.
//! The checks that need an outside program are listed as `not-run` with the
//! reason, never as a pass.

use std::collections::BTreeMap;

use findings::Finding;
use nc_lint::lane::Families;
use nc_lint::{RuleSet, Severity, lint};
use serde::{Deserialize, Serialize};

use crate::card::{Kind, Output, Status, Tree};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CheckStatus {
    Pass,
    Fail,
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

/// The formula checks of one head (CamCraftLabs#31): the findings report that
/// the camcraft-oracle harness (`harness/camcraft-oracle`, with
/// `FORMULA_FINDINGS_JSON`) wrote for this head, in the shared finding form of
/// `crates/formulas`. The card does not build CamCraft itself: with no report
/// the caller keeps the check `not-run`, never a pass.
pub fn formula_findings(json: &str) -> Result<CheckResult, String> {
    let report = findings::Report::from_json(json)?;
    let n = report.findings.len();
    Ok(CheckResult {
        name: "formula-checks".to_string(),
        status: if n == 0 {
            CheckStatus::Pass
        } else {
            CheckStatus::Fail
        },
        detail: if n == 0 {
            format!(
                "the camcraft-oracle harness at this head: every formula check agrees with the published formulas (tolerance {})",
                formulas::check::AGREE
            )
        } else {
            format!(
                "{n} CamCraft function(s) differ from the published formulas at this head (camcraft-oracle harness, tolerance {})",
                formulas::check::AGREE
            )
        },
        files: Vec::new(),
        findings: report.findings.iter().map(finding_line).collect(),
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
    let (mut skipped, mut seen) = (0, 0);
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
        let found = lint(text, set);
        let count = |sev: Severity| found.iter().filter(|f| f.severity == sev).count();
        files.push(CheckFile {
            path: o.path.clone(),
            rules: set.control.clone(),
            errors: count(Severity::Error),
            warnings: count(Severity::Warning),
            findings: found
                .iter()
                .take(SHOWN)
                .map(|f| format!("line {}: {}: {}", f.line, f.rule, f.message))
                .collect(),
        });
    }
    let errors: usize = files.iter().map(|f| f.errors).sum();
    let warnings: usize = files.iter().map(|f| f.warnings).sum();
    CheckResult {
        name: "nc-lint".to_string(),
        status: if errors > 0 {
            CheckStatus::Fail
        } else {
            CheckStatus::Pass
        },
        detail: format!(
            "{seen} changed programs, {} linted, {skipped} without a rule set; {errors} errors, {warnings} warnings",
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
            "/../../rules/fanuc-0if-mc.toml"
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

    /// The findings report the camcraft-oracle harness writes (FORMULA_FINDINGS_JSON).
    fn report_json(with_finding: bool) -> String {
        use formulas::check::{AGREE, Comparison};
        let c = Comparison {
            label: "spindle-speed-feed (n)".to_string(),
            camcraft_fn: "tools::cutting::rpm_for".to_string(),
            cases: 1600,
            max_rel: if with_finding { 0.5 } else { AGREE / 2.0 },
            worst: "Vc=100.0, D=10.00".to_string(),
        };
        let list = formulas::check::findings(&[c], AGREE).unwrap();
        findings::Report::new(list).to_json().unwrap()
    }

    #[test]
    fn a_differing_formula_makes_the_check_fail_with_its_finding() {
        let r = formula_findings(&report_json(true)).unwrap();
        assert_eq!(r.name, "formula-checks");
        assert_eq!(r.status, CheckStatus::Fail, "{r:?}");
        assert!(
            r.detail.contains("1 CamCraft function(s) differ"),
            "{}",
            r.detail
        );
        assert_eq!(r.findings.len(), 1);
        assert!(
            r.findings[0].contains("FORMULA-SPINDLE-SPEED"),
            "{}",
            r.findings[0]
        );
        assert!(r.findings[0].contains("will fail"), "{}", r.findings[0]);
        assert!(
            r.findings[0].contains("Vc=100.0, D=10.00"),
            "{}",
            r.findings[0]
        );
    }

    #[test]
    fn an_empty_report_passes_and_a_bad_one_is_an_error() {
        let r = formula_findings(&report_json(false)).unwrap();
        assert_eq!(r.status, CheckStatus::Pass, "{r:?}");
        assert!(r.findings.is_empty());
        assert!(
            r.detail.contains("every formula check agrees"),
            "{}",
            r.detail
        );
        assert!(formula_findings("{").is_err());
        assert!(formula_findings(r#"{"schema_version":999,"findings":[]}"#).is_err());
    }
}
