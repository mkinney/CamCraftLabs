//! patch-id-check command line: `check` compares one PR's two heads, `replay`
//! compares a pinned list of them. Original design; no outside source.

use std::path::PathBuf;
use std::process::ExitCode;

use patch_id_check::{check, label, replay};

const USAGE: &str = "usage:
  patch-id-check check --repo <clone> --old <sha> --new <sha> --base <sha> [--out <file>]
  patch-id-check replay --repo <clone> --cases <file> [--out <dir>]

The clone is only read; the tool never writes to it. `check` reports whether
the PR's own diff is unchanged between the reviewed head (--old) and the
current head (--new), with git patch-id and git range-diff only. --base is a
commit on the PR's base branch: for a merged PR, the merge commit's first
parent; for an open PR, the head of its base branch. The answer is one of unchanged,
changed, cannot-tell; --out writes the label suggestion as a JSON file.
`replay` runs the same check over a case file, one JSON object per line
({\"pr\", \"merge\", \"old\", \"new\"}), and writes results.json and table.md
under --out (default scratch/patch-id-replay). Shadow mode: nothing is posted
on CamCraft PRs. Exit 0 when the check ran, 2 on an error.";

struct Opts {
    sub: String,
    vals: Vec<(String, String)>,
}

impl Opts {
    fn parse(args: &[String]) -> Result<Opts, String> {
        let (sub, rest) = args.split_first().ok_or_else(|| USAGE.to_string())?;
        if matches!(sub.as_str(), "help" | "--help" | "-h") {
            return Err(USAGE.to_string());
        }
        let mut vals = Vec::new();
        let mut it = rest.iter();
        while let Some(k) = it.next() {
            let key = k
                .strip_prefix("--")
                .ok_or_else(|| format!("unexpected `{k}` (options start with --)"))?;
            let v = it
                .next()
                .ok_or_else(|| format!("`--{key}` needs a value"))?
                .clone();
            vals.push((key.to_string(), v));
        }
        Ok(Opts {
            sub: sub.clone(),
            vals,
        })
    }

    fn get(&self, key: &str) -> Option<&str> {
        self.vals
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_str())
    }

    fn need(&self, key: &str) -> Result<String, String> {
        self.get(key)
            .map(str::to_string)
            .ok_or_else(|| format!("--{key} is required"))
    }

    fn repo(&self) -> Result<PathBuf, String> {
        Ok(PathBuf::from(self.need("repo")?))
    }
}

fn run(opts: Opts) -> Result<ExitCode, String> {
    match opts.sub.as_str() {
        "check" => check_cmd(&opts),
        "replay" => replay_cmd(&opts),
        _ => Err(USAGE.to_string()),
    }
}

fn check_cmd(opts: &Opts) -> Result<ExitCode, String> {
    let repo = opts.repo()?;
    let old = opts.need("old")?;
    let new = opts.need("new")?;
    let base = opts.need("base")?;
    let report = check::check(&repo, &old, &new, &base)?;
    println!("verdict: {}", report.verdict.word());
    println!("  {}", report.reason);
    println!(
        "old head: {}  fork point: {}  ({} own commits)",
        short(&report.old_head),
        short(&report.fork_old),
        report.commits_old.len()
    );
    println!(
        "new head: {}  fork point: {}  ({} own commits)",
        short(&report.new_head),
        short(&report.fork_new),
        report.commits_new.len()
    );
    for side in [("old", &report.commits_old), ("new", &report.commits_new)] {
        for c in side.1 {
            println!(
                "  {}: {} {} patch-id {}",
                side.0,
                short(&c.sha),
                c.subject,
                short(&c.patch_id)
            );
        }
    }
    let marks: Vec<&str> = report.range_diff.iter().map(|l| l.mark.as_str()).collect();
    println!("range-diff: {} lines ({})", marks.len(), marks.join(" "));
    let s = label::suggestion(&report);
    match opts.get("out") {
        Some(out) => {
            let path = PathBuf::from(out);
            label::write(&path, &s)?;
            println!(
                "suggested label: {} (written to {})",
                s.suggested_label.unwrap_or("none"),
                path.display()
            );
        }
        None => println!(
            "suggested label: {} (no --out file written)",
            s.suggested_label.unwrap_or("none")
        ),
    }
    Ok(ExitCode::SUCCESS)
}

fn replay_cmd(opts: &Opts) -> Result<ExitCode, String> {
    let repo = opts.repo()?;
    let cases_path = PathBuf::from(opts.need("cases")?);
    let out = PathBuf::from(opts.get("out").unwrap_or("scratch/patch-id-replay"));
    let cases = replay::read_cases(&cases_path)?;
    let (results, summary) = replay::run(&repo, &cases)?;
    replay::write_outputs(&out, &results, &summary)?;
    println!(
        "{} cases: {} unchanged, {} changed, {} cannot-tell; {} forward, {} rewrite",
        summary.cases,
        summary.unchanged,
        summary.changed,
        summary.cannot_tell,
        summary.forward,
        summary.rewrite
    );
    println!(
        "table: {}   results: {}",
        out.join("table.md").display(),
        out.join("results.json").display()
    );
    Ok(ExitCode::SUCCESS)
}

fn short(sha: &str) -> String {
    sha.chars().take(8).collect()
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match Opts::parse(&args).and_then(run) {
        Ok(code) => code,
        Err(e) => {
            eprintln!("patch-id-check: {e}");
            ExitCode::from(2)
        }
    }
}
