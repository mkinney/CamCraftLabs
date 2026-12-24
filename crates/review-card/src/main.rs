//! review-card CLI (CamCraftLabs#31). Usage:
//!   review-card build --pr N --head SHA --base SHA --base-dir D --head-dir D
//!       --out DIR [--pr-json FILE] [--families FILE --rules DIR] [--force]
//!       [--formula-findings FILE] [--formula-findings-base FILE]
//!       [--collaborators FILE] [--pr-diff FILE] [--issues FILE]
//!       [--clcheck-report FILE]
//!   review-card show CARD-DIR
//! The base and head directories may carry `renders/` (collect.sh with
//! COLLECT_RENDER=1): the card then gets the PNG pairs (CamCraftLabs#183).

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use nc_lint::lane::{Families, load_rule_sets};
use review_card::{Inputs, build, card, card_dir, image, is_full_sha, read, render, stored, write};

const USAGE: &str = "usage: review-card build --pr N --head SHA --base SHA --base-dir D --head-dir D --out DIR [--pr-json FILE] [--families FILE --rules DIR] [--formula-findings FILE] [--formula-findings-base FILE] [--collaborators FILE] [--pr-diff FILE] [--issues FILE] [--clcheck-report FILE] [--force]\n       review-card show CARD-DIR";

#[derive(Default)]
struct Args {
    opts: Vec<(String, String)>,
    force: bool,
}

impl Args {
    fn parse(list: &[String]) -> Result<Args, String> {
        let mut a = Args::default();
        let mut it = list.iter();
        while let Some(k) = it.next() {
            if k == "--force" {
                a.force = true;
                continue;
            }
            let key = k.strip_prefix("--").ok_or(format!("unexpected `{k}`"))?;
            let v = it.next().ok_or(format!("`{k}` needs a value"))?;
            a.opts.push((key.to_string(), v.clone()));
        }
        Ok(a)
    }

    fn get(&self, key: &str) -> Option<&str> {
        self.opts
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_str())
    }

    fn need(&self, key: &str) -> Result<&str, String> {
        self.get(key).ok_or(format!("--{key} is required"))
    }
}

fn run(args: &[String]) -> Result<String, String> {
    match args.first().map(String::as_str) {
        Some("build") => build_cmd(&Args::parse(&args[1..])?),
        Some("show") => {
            let dir = args.get(1).ok_or("show needs a card directory")?;
            let c = read(Path::new(dir))?;
            Ok(summary(&c))
        }
        _ => Err(USAGE.to_string()),
    }
}

/// The options `build` takes (`--force` is consumed by the parser). An
/// unknown option is an error, so a renamed or mistyped flag cannot pass a
/// value silently to nothing.
const BUILD_KEYS: [&str; 15] = [
    "pr",
    "head",
    "base",
    "base-dir",
    "head-dir",
    "out",
    "pr-json",
    "families",
    "rules",
    "formula-findings",
    "formula-findings-base",
    "collaborators",
    "pr-diff",
    "issues",
    "clcheck-report",
];

fn build_cmd(a: &Args) -> Result<String, String> {
    for (k, _) in &a.opts {
        if !BUILD_KEYS.contains(&k.as_str()) {
            return Err(format!("unknown --{k}"));
        }
    }
    let pr: u64 = a.need("pr")?.parse().map_err(|_| "--pr is not a number")?;
    let head = a.need("head")?;
    if !is_full_sha(head) {
        return Err("--head must be the full 40-digit sha".to_string());
    }
    let dir = card_dir(Path::new(a.need("out")?), pr, head);
    if dir.join("card.json").exists() && !a.force {
        return Ok(format!("cached: {}\n", dir.display()));
    }
    let (base_dir, head_dir) = (
        Path::new(a.need("base-dir")?),
        Path::new(a.need("head-dir")?),
    );
    let base_tree = card::read_tree(base_dir)?;
    let head_tree = card::read_tree(head_dir)?;
    // CamCraft's own render of each side (CamCraftLabs#183), when collect.sh made one.
    let (base_renders, head_renders) = (render::read(base_dir)?, render::read(head_dir)?);
    let pr_json = a
        .get("pr-json")
        .map(|p| std::fs::read_to_string(p).map_err(|e| format!("{p}: {e}")))
        .transpose()?;
    let lint = match (a.get("families"), a.get("rules")) {
        (Some(f), Some(r)) => {
            let text = std::fs::read_to_string(f).map_err(|e| format!("{f}: {e}"))?;
            let mut fam = Families::from_toml(&text)?;
            fam.read_cases(head_dir)?;
            let sets = load_rule_sets(&PathBuf::from(r), &fam)?;
            Some((fam, sets))
        }
        (None, None) => None,
        _ => return Err("--families and --rules go together".to_string()),
    };
    let read_report = |key: &str| -> Result<Option<String>, String> {
        a.get(key)
            .map(|p| std::fs::read_to_string(p).map_err(|e| format!("{p}: {e}")))
            .transpose()
    };
    let formula_findings = read_report("formula-findings")?;
    let formula_findings_base = read_report("formula-findings-base")?;
    let clcheck_report = read_report("clcheck-report")?;
    let collaborators_text = read_report("collaborators")?;
    let collaborators = collaborators_text
        .as_deref()
        .map(|t| review_card::collaborators::parse(t).map_err(|e| format!("--collaborators: {e}")))
        .transpose()?;
    if collaborators.is_some() && pr_json.is_none() {
        return Err("--collaborators needs --pr-json: there are no reviews to check".to_string());
    }
    // The digest inputs of the review queue (CamCraftLabs#180), kept as given.
    let (pr_diff, issues) = (read_report("pr-diff")?, read_report("issues")?);
    let kept = stored::files(&stored::Stored {
        pr_json: pr_json.as_deref(),
        diff: pr_diff.as_deref(),
        collaborators: collaborators_text.as_deref(),
        issues: issues.as_deref(),
    })?;
    let (mut c, mut diffs) = build(&Inputs {
        pr,
        head,
        base: a.need("base")?,
        base_tree: &base_tree,
        head_tree: &head_tree,
        pr_json: pr_json.as_deref(),
        lint: lint.as_ref().map(|(f, s)| (f, s)),
        formula_findings: formula_findings.as_deref(),
        formula_findings_base: formula_findings_base.as_deref(),
        collaborators: collaborators.as_deref(),
        clcheck_report: clcheck_report.as_deref(),
    })?;
    diffs.extend(kept);
    // PNG pairs of the changed programs (CamCraftLabs#182), for a terminal
    // with an image protocol; the text pairs stay for every other terminal.
    let images = image::add(&mut c, &base_tree, &head_tree)?;
    // Then CamCraft's own render of each changed operation (CamCraftLabs#183).
    let renders = render::attach(&mut c, &base_renders, &head_renders);
    image::write(&dir, &images)?;
    render::write(&dir, &renders)?;
    write(&dir, &c, &diffs)?;
    Ok(format!("{}\n{}", dir.display(), summary(&c)))
}

/// A short text of a card.
pub fn summary(c: &card::Card) -> String {
    let n = &c.counts;
    let mut s = format!(
        "PR {} head {} class {:?}: {} outputs, {} identical, {} changed, {} added, {} removed\n",
        c.pr, c.head, c.risk, n.total, n.identical, n.changed, n.added, n.removed
    );
    for o in c
        .outputs
        .iter()
        .filter(|o| o.status != card::Status::Identical)
    {
        s.push_str(&format!(
            "  {:?} {} (+{} -{})\n",
            o.status, o.path, o.added, o.removed
        ));
    }
    let images = c
        .pictures
        .files
        .iter()
        .filter(|f| f.ends_with(".png"))
        .count();
    if images > 0 {
        s.push_str(&format!("  pictures: {} image pair(s)\n", images / 2));
    }
    for k in &c.checks {
        s.push_str(&format!(
            "  check {}: {:?} - {}\n",
            k.name, k.status, k.detail
        ));
    }
    s
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(text) => {
            print!("{text}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("review-card: {e}");
            ExitCode::from(2)
        }
    }
}
