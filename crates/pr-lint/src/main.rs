//! pr-lint command line: `pr` reads a pull request by number (through the gh
//! CLI), `diff` reads a local unified diff. Prints the findings in the shared
//! form (CamCraftLabs#34); with `--gate` it exits 1 when a finding fires.
//! Original design; no outside source.

use std::io::Read;
use std::path::Path;
use std::process::ExitCode;

use findings::{Report, render_markdown, render_text};
use pr_lint::Status;
use pr_lint::checks;
use pr_lint::diff;
use pr_lint::file_checks::needs_content;
use pr_lint::{FileChange, LintInput, Pull};

const USAGE: &str = "usage:
  pr-lint pr <N> [--repo <owner/name>] [--format brief|text|markdown|json] [--json <out>] [--gate]
  pr-lint diff <patch|-> [--root <dir>] [--body-file <path>] [--format ...] [--json <out>] [--gate]
  pr-lint usage

pr-lint reads a pull request (by number, through the gh CLI; --repo defaults to
the origin remote of the working directory) or a local unified diff, and checks
the mechanical rules of CamCraftLabs#114: the body names an issue (Fixes or
Refs), a decision file when the diff changes code, no source file over 400
lines, no new unwrap, expect, panic call or lint-suppression attribute outside
tests. Findings come in the shared form of CamCraftLabs#34. It only reads: it
never posts. The findings go to stdout, the summary to stderr. Exit: 0 when the
checks ran (findings are warnings unless --gate), 1 with --gate when a finding
fires, 2 on a usage or read error.";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(gate) => ExitCode::from(u8::from(gate)),
        Err(e) => {
            eprintln!("pr-lint: {e}");
            ExitCode::from(2)
        }
    }
}

fn run(args: &[String]) -> Result<bool, String> {
    match args.first().map(String::as_str) {
        Some("pr") => run_pr(&args[1..]),
        Some("diff") => run_diff(&args[1..]),
        _ => Err(USAGE.to_string()),
    }
}

#[derive(Default)]
struct Opts {
    repo: Option<String>,
    json_out: Option<String>,
    format: String,
    gate: bool,
    root: String,
    body_file: Option<String>,
}

fn parse_opts(args: &[String]) -> Result<(Opts, Vec<String>), String> {
    let mut o = Opts {
        format: "brief".to_string(),
        root: ".".to_string(),
        ..Default::default()
    };
    let mut positional = Vec::new();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--repo" => o.repo = Some(it.next().ok_or("--repo needs owner/name")?.clone()),
            "--json" => o.json_out = Some(it.next().ok_or("--json needs a file")?.clone()),
            "--format" => o.format = it.next().ok_or("--format needs a value")?.clone(),
            "--root" => o.root = it.next().ok_or("--root needs a directory")?.clone(),
            "--body-file" => {
                o.body_file = Some(it.next().ok_or("--body-file needs a file")?.clone())
            }
            "--gate" => o.gate = true,
            "-h" | "--help" => return Err(USAGE.to_string()),
            other => positional.push(other.to_string()),
        }
    }
    if !["brief", "text", "markdown", "json"].contains(&o.format.as_str()) {
        return Err(format!("unknown --format `{}`\n\n{USAGE}", o.format));
    }
    Ok((o, positional))
}

/// `pr-lint pr <N>`: read the pull request through gh and lint it.
fn run_pr(args: &[String]) -> Result<bool, String> {
    let (opts, positional) = parse_opts(args)?;
    let number: u64 = positional
        .first()
        .ok_or("pr needs a pull request number")?
        .parse()
        .map_err(|e| format!("the pull request number `{}`: {e}", positional[0]))?;
    if positional.len() > 1 {
        return Err(format!("pr takes one number, got {}", positional.len()));
    }
    let repo = match &opts.repo {
        Some(r) => r.clone(),
        None => pr_lint::gh::repo_from_origin()?,
    };
    let pull = pr_lint::gh::pull(&repo, number)?;
    let head = pull.head.clone();
    let gh_files = pr_lint::gh::files(&repo, number)?;
    let parsed = diff::parse(&pr_lint::gh::diff(&repo, number)?);
    let mut input = LintInput::new();
    input.pull = Some(pull);
    for gf in &gh_files {
        let p = parsed.iter().find(|p| {
            p.new_path.as_deref() == Some(gf.path.as_str())
                || (gf.status == Status::Deleted && p.old_path.as_deref() == Some(gf.path.as_str()))
        });
        let content = match p {
            Some(p) if p.status() != Status::Deleted && needs_content(&gf.path) => {
                match pr_lint::gh::content(&repo, &gf.path, &head) {
                    Ok(c) => c,
                    Err(e) => {
                        eprintln!("pr-lint: warning: {e}");
                        None
                    }
                }
            }
            _ => None,
        };
        input.files.push(FileChange {
            status: gf.status,
            old_path: p
                .and_then(|p| p.old_path.clone())
                .or_else(|| gf.old_path.clone()),
            new_path: Some(gf.path.clone()),
            added: p.map(|p| p.added.clone()).unwrap_or_default(),
            max_new_line: p.map_or(0, |p| p.max_new_line),
            content,
        });
    }
    finish(input, &opts)
}

/// `pr-lint diff <patch|->`: read a local unified diff and lint it.
fn run_diff(args: &[String]) -> Result<bool, String> {
    let (opts, positional) = parse_opts(args)?;
    let source = positional
        .first()
        .ok_or("diff needs a patch file, or - to read the patch from stdin")?;
    let patch = if source == "-" {
        let mut buf = String::new();
        std::io::stdin()
            .read_to_string(&mut buf)
            .map_err(|e| format!("stdin: {e}"))?;
        buf
    } else {
        std::fs::read_to_string(source).map_err(|e| format!("{source}: {e}"))?
    };
    let mut input = LintInput::new();
    if let Some(path) = &opts.body_file {
        let body = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
        input.pull = Some(Pull {
            number: None,
            title: String::new(),
            body,
            state: String::new(),
            head: String::new(),
        });
    }
    for p in diff::parse(&patch) {
        let content = match (p.status(), p.new_path.as_deref()) {
            (Status::Deleted, _) | (_, None) => None,
            (_, Some(path)) => read_tree_file(&opts.root, path),
        };
        input.files.push(FileChange {
            status: p.status(),
            old_path: p.old_path.clone(),
            new_path: p.new_path.clone(),
            added: p.added.clone(),
            max_new_line: p.max_new_line,
            content,
        });
    }
    finish(input, &opts)
}

/// The file as it stands under `root`, when it is there and is text.
fn read_tree_file(root: &str, path: &str) -> Option<String> {
    let text = std::fs::read_to_string(Path::new(root).join(path)).ok()?;
    if text.contains('\0') {
        None
    } else {
        Some(text)
    }
}

/// Renders, writes and reports one lint run; returns the gate result.
fn finish(input: LintInput, opts: &Opts) -> Result<bool, String> {
    let (report, summary) = checks::lint(&input);
    let rendered = match opts.format.as_str() {
        "text" => report
            .findings
            .iter()
            .map(render_text)
            .collect::<Vec<_>>()
            .join(""),
        "markdown" => render_markdown(&report.findings),
        "json" => report.to_json()?,
        _ => brief(&report),
    };
    if !rendered.trim().is_empty() {
        println!("{rendered}");
    }
    if let Some(path) = &opts.json_out {
        std::fs::write(path, report.to_json()?).map_err(|e| format!("{path}: {e}"))?;
    }
    let what = match input.pull.as_ref().and_then(|p| p.number) {
        Some(n) => format!("PR #{n}: "),
        None => String::new(),
    };
    let body = if !summary.body_checked {
        "body check skipped (no pull request body)".to_string()
    } else if summary.body_refs.is_empty() {
        "body: no issue reference".to_string()
    } else {
        let refs: Vec<String> = summary.body_refs.iter().map(|n| format!("#{n}")).collect();
        format!("body: {}", refs.join(", "))
    };
    eprintln!(
        "{what}{} findings; {} files, {} skipped (content not readable); {body}",
        report.findings.len(),
        input.files.len(),
        summary.skipped_no_content
    );
    Ok(opts.gate && !report.findings.is_empty())
}

/// One line per finding: severity, rule, what and where.
fn brief(report: &Report) -> String {
    report
        .findings
        .iter()
        .map(|f| {
            let at = match (&f.location.file, f.location.line) {
                (Some(file), Some(line)) => format!("{file}:{line}"),
                (Some(file), None) => file.clone(),
                (None, _) => f.location.detail.clone().unwrap_or_default(),
            };
            format!("{} {}: {} ({at})", f.severity.label(), f.rule_id, f.what)
        })
        .collect::<Vec<_>>()
        .join("\n")
}
