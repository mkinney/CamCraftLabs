//! review-card: the evidence card of one CamCraft PR head (CamCraftLabs#31).
//! Built from the machine outputs of CamCraft on `main` and on the head
//! (made by `scripts/collect.sh`), the check results, and the PR data that
//! `gh pr view --json` prints. Cached by PR head: `<out>/pr-<N>/<head>/`.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use nc_lint::RuleSet;
use nc_lint::lane::Families;

pub mod card;
pub mod checks;
pub mod clcheck;
pub mod collaborators;
pub mod diff;
pub mod image;
pub mod plot;
pub mod render;
pub mod reviews;
pub mod stored;

pub use card::{Card, Risk, Status};

/// Everything a card is built from.
pub struct Inputs<'a> {
    pub pr: u64,
    /// Full head sha (40 hex digits): a card belongs to one exact head.
    pub head: &'a str,
    pub base: &'a str,
    pub base_tree: &'a card::Tree,
    pub head_tree: &'a card::Tree,
    /// Output of `gh pr view --json ...`; none when the PR was not fetched.
    pub pr_json: Option<&'a str>,
    /// The nc-lint family table and rule sets; none skips nc-lint.
    pub lint: Option<(&'a Families, &'a BTreeMap<String, RuleSet>)>,
    /// The findings report (JSON of `findings::Report`) that the
    /// camcraft-oracle harness wrote for this head; none keeps the formula
    /// checks `not-run` (CamCraftLabs#31).
    pub formula_findings: Option<&'a str>,
    /// The same report for the card's base commit (the merge-base the PR
    /// branched from): a finding whose rule and CamCraft function the base
    /// carries too, with no larger a measured difference, is marked `also at
    /// the base`; a finding new at this head or worse than the base fails the
    /// check (CamCraftLabs#31). None marks nothing and lets every finding
    /// fail, as before.
    pub formula_findings_base: Option<&'a str>,
    /// The collaborator logins (from [`collaborators::parse`]) a counted
    /// review's author must be in; none leaves the authors unchecked and the
    /// card says so (CamCraftLabs#179).
    pub collaborators: Option<&'a [String]>,
    /// The JSON report of `cl-check run --json` on the changed 3D outputs of
    /// this head; none keeps the cl-check check `not-run` with the reason
    /// (CamCraftLabs#181). A broken report is an error.
    pub clcheck_report: Option<&'a str>,
}

/// A full sha: 40 lower-case hex digits.
pub fn is_full_sha(s: &str) -> bool {
    s.len() == 40 && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// The directory of a card, inside the cache directory.
pub fn card_dir(out: &Path, pr: u64, head: &str) -> PathBuf {
    out.join(format!("pr-{pr}")).join(head)
}

fn diff_name(path: &str) -> String {
    format!("diffs/{}.diff", path.replace('/', "__"))
}

fn plot_name(path: &str, side: &str) -> String {
    format!("plots/{}.{side}.txt", path.replace('/', "__"))
}

/// Builds the card and its files: the diffs and the toolpath plots (name
/// relative to the card directory, text).
pub fn build(inp: &Inputs) -> Result<(Card, Vec<(String, String)>), String> {
    if !is_full_sha(inp.head) {
        return Err(format!("head `{}` is not a full 40-digit sha", inp.head));
    }
    // A card over trees with no catalog program on either side would call
    // "nothing posted" class A: refuse it (the collect run failed or the catalog moved).
    let has_program = |t: &card::Tree| {
        t.keys().any(|p| {
            p.starts_with("examples/catalog/")
                && p.rsplit('/')
                    .next()
                    .and_then(card::kind_of)
                    .is_some_and(|k| k == card::Kind::Program)
        })
    };
    if !has_program(inp.base_tree) && !has_program(inp.head_tree) {
        return Err(
            "neither tree has a catalog program (examples/catalog/**): the collect run posted nothing"
                .to_string(),
        );
    }
    let mut outputs = Vec::new();
    let mut diffs = Vec::new();
    let mut plots: Vec<(String, String)> = Vec::new();
    for (mut o, text) in card::compare(inp.base_tree, inp.head_tree) {
        if let Some(t) = text {
            let name = diff_name(&o.path);
            o.diff_file = Some(name.clone());
            diffs.push((name, t));
        }
        if o.kind == card::Kind::Program && o.status != Status::Identical {
            let (b, a) = plot::pair(
                inp.base_tree.get(&o.path).map(String::as_str),
                inp.head_tree.get(&o.path).map(String::as_str),
            );
            plots.push((plot_name(&o.path, "before"), b));
            plots.push((plot_name(&o.path, "after"), a));
        }
        outputs.push(o);
    }
    let pic_files: Vec<String> = plots.iter().map(|(n, _)| n.clone()).collect();
    diffs.extend(plots);
    let mut checks = Vec::new();
    match inp.lint {
        Some((fam, sets)) => checks.push(checks::nc_lint(inp.head_tree, &outputs, fam, sets)),
        None => checks.push(checks::not_run("nc-lint", "no family table given")),
    }
    checks.push(clcheck::result(inp.clcheck_report)?);
    match inp.formula_findings {
        Some(json) => checks.push(checks::formula_findings(json, inp.formula_findings_base)?),
        None => checks.push(checks::not_run(
            "formula-checks",
            "run the camcraft-oracle harness on this head (FORMULA_FINDINGS_JSON) and pass its report with --formula-findings, and the report of the card's base commit with --formula-findings-base; the card does not build CamCraft itself",
        )),
    }
    let (meta, reviews) = match inp.pr_json {
        Some(j) => {
            let (m, r) = reviews::from_gh(j, inp.head, inp.collaborators)?;
            (Some(m), Some(r))
        }
        None => (None, None),
    };
    let card = Card {
        schema: card::SCHEMA,
        pr: inp.pr,
        head: inp.head.to_string(),
        base: inp.base.to_string(),
        risk: card::risk(&outputs),
        counts: card::counts(&outputs),
        outputs,
        checks,
        meta,
        reviews,
        pictures: card::Pictures {
            status: if pic_files.is_empty() { "none" } else { "text" }.to_string(),
            files: pic_files,
            notes: Vec::new(),
        },
    };
    Ok((card, diffs))
}

/// Writes `card.json` and the diff files into the card directory.
pub fn write(dir: &Path, card: &Card, diffs: &[(String, String)]) -> Result<(), String> {
    let put = |p: PathBuf, text: &str| -> Result<(), String> {
        if let Some(parent) = p.parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
        }
        std::fs::write(&p, text).map_err(|e| format!("{}: {e}", p.display()))
    };
    for (name, text) in diffs {
        put(dir.join(name), text)?;
    }
    let json = serde_json::to_string_pretty(card).map_err(|e| format!("card: {e}"))?;
    put(dir.join("card.json"), &(json + "\n"))
}

/// Reads a card back from its directory.
pub fn read(dir: &Path) -> Result<Card, String> {
    let p = dir.join("card.json");
    let text = std::fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()))?;
    serde_json::from_str(&text).map_err(|e| format!("{}: {e}", p.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEAD: &str = "0123456789abcdef0123456789abcdef01234567";

    fn inputs<'a>(b: &'a card::Tree, h: &'a card::Tree, head: &'a str) -> Inputs<'a> {
        Inputs {
            pr: 7,
            head,
            base: "base",
            base_tree: b,
            head_tree: h,
            pr_json: None,
            lint: None,
            formula_findings: None,
            formula_findings_base: None,
            collaborators: None,
            clcheck_report: None,
        }
    }

    #[test]
    fn trees_without_a_catalog_program_are_refused() {
        let t = card::Tree::new();
        let e = build(&inputs(&t, &t, HEAD)).unwrap_err();
        assert!(e.contains("catalog program"), "{e}");
        let g: card::Tree = [(
            "crates/app/tests/golden/a.cl".to_string(),
            "x\n".to_string(),
        )]
        .into();
        assert!(build(&inputs(&g, &g, HEAD)).is_err());
    }

    #[test]
    fn short_head_is_refused() {
        let t = card::Tree::new();
        assert!(build(&inputs(&t, &t, "0123abc")).is_err());
        assert!(!is_full_sha(&HEAD.to_uppercase()));
    }

    #[test]
    fn card_round_trips_through_its_directory() {
        let p = "examples/catalog/2d/s/s.nc".to_string();
        let base: card::Tree = [(p.clone(), "G0 X1\n".to_string())].into();
        let head: card::Tree = [(p, "G0 X2\n".to_string())].into();
        let (c, diffs) = build(&inputs(&base, &head, HEAD)).unwrap();
        assert_eq!(c.risk, Risk::B);
        assert_eq!(diffs.len(), 3); // one diff, two plots
        let dir = std::env::temp_dir().join(format!("review-card-rt-{}", std::process::id()));
        let cd = card_dir(&dir, 7, HEAD);
        write(&cd, &c, &diffs).unwrap();
        let back = read(&cd).unwrap();
        assert_eq!(back.head, HEAD);
        assert_eq!(back.pictures.status, "text");
        assert_eq!(back.pictures.files.len(), 2);
        for f in &back.pictures.files {
            assert!(cd.join(f).is_file(), "{f}");
        }
        let df = back.outputs[0].diff_file.as_deref().unwrap();
        assert!(
            std::fs::read_to_string(cd.join(df))
                .unwrap()
                .contains("+G0 X2")
        );
        std::fs::remove_dir_all(&dir).unwrap();
        // the three named checks are present; only nc-lint could have run
        assert_eq!(back.checks.len(), 3);
        assert!(
            back.checks
                .iter()
                .all(|c| c.status == checks::CheckStatus::NotRun)
        );
    }

    #[test]
    fn added_and_removed_programs_get_a_plot_pair_with_one_blank_side() {
        let p = "examples/catalog/2d/s/s.nc".to_string();
        let other: card::Tree = [(
            "examples/catalog/2d/t/t.nc".to_string(),
            "G1 X1 Y1\n".to_string(),
        )]
        .into();
        let with: card::Tree = [(p, "G1 X5 Y5\n".to_string())].into();
        let get = |files: &[(String, String)], n: &str| {
            files
                .iter()
                .find(|f| f.0 == n)
                .map(|f| f.1.clone())
                .unwrap()
        };
        let blank = |t: &str| t.chars().all(|c| c == '\u{2800}' || c == '\n');
        // added: the before side is blank, the after side is not
        let (c, files) = build(&inputs(
            &other,
            &{
                let mut h = other.clone();
                h.extend(with.clone());
                h
            },
            HEAD,
        ))
        .unwrap();
        assert_eq!(c.pictures.files.len(), 2);
        assert!(blank(&get(&files, &c.pictures.files[0])));
        assert!(!blank(&get(&files, &c.pictures.files[1])));
        // removed: the reverse
        let (c, files) = build(&inputs(
            &{
                let mut b = other.clone();
                b.extend(with);
                b
            },
            &other,
            HEAD,
        ))
        .unwrap();
        assert_eq!(c.pictures.files.len(), 2);
        assert!(!blank(&get(&files, &c.pictures.files[0])));
        assert!(blank(&get(&files, &c.pictures.files[1])));
    }

    #[test]
    fn a_formula_findings_report_becomes_a_real_check() {
        let p = "examples/catalog/2d/s/s.nc".to_string();
        let base: card::Tree = [(p.clone(), "G0 X1\n".to_string())].into();
        let head: card::Tree = [(p, "G0 X2\n".to_string())].into();
        let use_report = |json: Option<&str>| {
            let mut inp = inputs(&base, &head, HEAD);
            inp.formula_findings = json;
            build(&inp).unwrap()
        };
        // no report: not-run, with the reason that says how to fill it
        let (c, _) = use_report(None);
        let f = c
            .checks
            .iter()
            .find(|k| k.name == "formula-checks")
            .unwrap();
        assert_eq!(f.status, checks::CheckStatus::NotRun);
        assert!(f.detail.contains("camcraft-oracle"), "{}", f.detail);
        // a report of the harness: a real pass or fail
        let comp = formulas::check::Comparison {
            label: "chord-sagitta".to_string(),
            camcraft_fn: "geometry::profile_mesh::profile_chord_error".to_string(),
            cases: 2400,
            max_rel: 2.0,
            worst: "r=1.00".to_string(),
        };
        let list = formulas::check::findings(&[comp], formulas::check::AGREE).unwrap();
        let json = findings::Report::new(list).to_json().unwrap();
        let (c, _) = use_report(Some(&json));
        let f = c
            .checks
            .iter()
            .find(|k| k.name == "formula-checks")
            .unwrap();
        assert_eq!(f.status, checks::CheckStatus::Fail);
        assert!(
            f.findings[0].contains("FORMULA-CHORD-SAGITTA"),
            "{:?}",
            f.findings
        );
        // a broken report is an error, not a silent pass
        let mut inp = inputs(&base, &head, HEAD);
        inp.formula_findings = Some("not json");
        assert!(build(&inp).is_err());
        // a base report carrying the same rule and function with the same
        // measured difference: the finding is marked `also at the base` and
        // the check passes, because this head adds nothing
        let mut inp = inputs(&base, &head, HEAD);
        inp.formula_findings = Some(&json);
        inp.formula_findings_base = Some(&json);
        let (c, _) = build(&inp).unwrap();
        let f = c
            .checks
            .iter()
            .find(|k| k.name == "formula-checks")
            .unwrap();
        assert_eq!(f.status, checks::CheckStatus::Pass, "{f:?}");
        assert!(
            f.findings[0].ends_with("[also at the base]"),
            "{:?}",
            f.findings
        );
    }
}
