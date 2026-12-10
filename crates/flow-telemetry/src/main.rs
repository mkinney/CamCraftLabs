//! flow-telemetry command line: `fetch` reads a snapshot from GitHub (through
//! the gh CLI, read-only), `report` prints the flow numbers of one range and
//! `compare` two ranges side by side, from GitHub or from a saved snapshot.
//! Original design; no outside source.

use std::process::ExitCode;

use flow_telemetry::{Options, Range, SNAPSHOT_SCHEMA, Snapshot, gh, metrics, render, time};

const USAGE: &str = "usage:
  flow-telemetry fetch   --repo <owner/name> --since <date> --out <snapshot.json>
  flow-telemetry report  (--repo <owner/name> | --input <snapshot.json>) --from <date> --to <date>
                         [--label <merge-ready label>] [--workflow <file>]... [--out <report.md>]
  flow-telemetry compare (--repo <owner/name> | --input <snapshot.json>) --a <from>..<to> --b <from>..<to>
                         [--label <merge-ready label>] [--workflow <file>]... [--out <report.md>]

Reads public pull request and workflow run data of a GitHub repository (through
the gh CLI; every call is a read) and reports the flow of a date range as
Markdown: PRs opened and merged, time in each state (draft, ready, merge-ready),
the merge-ready queue, reviews per merged PR and red-main minutes. Dates are
YYYY-MM-DD (midnight UTC) or YYYY-MM-DDTHH:MM:SSZ; the end of a range is
exclusive. The merge-ready label defaults to `merge-ready`. Red main counts the
runs of every workflow on the default branch, or with --workflow (repeatable;
a file name such as post-merge.yml or its path) only those. People appear only
as roles, never by name. Exit: 0 on success, 2 on a usage or read error.";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("flow-telemetry: {e}");
            ExitCode::from(2)
        }
    }
}

#[derive(Default)]
struct Opts {
    repo: Option<String>,
    input: Option<String>,
    out: Option<String>,
    since: Option<String>,
    from: Option<String>,
    to: Option<String>,
    a: Option<String>,
    b: Option<String>,
    label: Option<String>,
    workflows: Vec<String>,
}

fn parse_opts(args: &[String]) -> Result<Opts, String> {
    let mut o = Opts::default();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let slot = match a.as_str() {
            "--repo" => &mut o.repo,
            "--input" => &mut o.input,
            "--out" => &mut o.out,
            "--since" => &mut o.since,
            "--from" => &mut o.from,
            "--to" => &mut o.to,
            "--a" => &mut o.a,
            "--b" => &mut o.b,
            "--label" => &mut o.label,
            "--workflow" => {
                let w = it.next().ok_or("--workflow needs a workflow file")?;
                o.workflows.push(w.clone());
                continue;
            }
            "-h" | "--help" => return Err(USAGE.to_string()),
            other => return Err(format!("unknown argument `{other}`\n\n{USAGE}")),
        };
        *slot = Some(it.next().ok_or(format!("{a} needs a value"))?.clone());
    }
    Ok(o)
}

fn need<'a>(v: &'a Option<String>, flag: &str) -> Result<&'a str, String> {
    v.as_deref()
        .ok_or_else(|| format!("{flag} is required\n\n{USAGE}"))
}

fn now() -> Result<i64, String> {
    let d = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|e| format!("clock: {e}"))?;
    i64::try_from(d.as_secs()).map_err(|e| format!("clock: {e}"))
}

/// Reads `<from>..<to>` as a range.
fn parse_range(text: &str) -> Result<Range, String> {
    let (a, b) = text
        .split_once("..")
        .ok_or_else(|| format!("`{text}` is not <from>..<to>"))?;
    Range::new(time::parse_bound(a)?, time::parse_bound(b)?)
}

/// The snapshot from `--input`, or read from GitHub from `since`.
fn snapshot(o: &Opts, since: i64) -> Result<Snapshot, String> {
    match (&o.input, &o.repo) {
        (Some(path), None) => {
            let text = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
            let snap: Snapshot = serde_json::from_str(&text).map_err(|e| format!("{path}: {e}"))?;
            if snap.schema != SNAPSHOT_SCHEMA {
                return Err(format!(
                    "{path}: snapshot schema {} is not {SNAPSHOT_SCHEMA}",
                    snap.schema
                ));
            }
            Ok(snap)
        }
        (None, Some(repo)) => gh::read_snapshot(repo, since, now()?),
        _ => Err(format!("give one of --repo and --input\n\n{USAGE}")),
    }
}

fn write(out: &Option<String>, text: &str) -> Result<(), String> {
    match out {
        Some(path) => std::fs::write(path, text).map_err(|e| format!("{path}: {e}")),
        None => {
            print!("{text}");
            Ok(())
        }
    }
}

fn options(o: &Opts) -> Options {
    let mut opts = Options::default();
    if let Some(l) = &o.label {
        opts.merge_ready_label = l.clone();
    }
    opts.workflows = o.workflows.clone();
    opts
}

fn run(args: &[String]) -> Result<(), String> {
    let (cmd, rest) = args.split_first().ok_or(USAGE)?;
    let o = parse_opts(rest)?;
    match cmd.as_str() {
        "fetch" => {
            let since = time::parse_bound(need(&o.since, "--since")?)?;
            let snap = gh::read_snapshot(need(&o.repo, "--repo")?, since, now()?)?;
            let text = serde_json::to_string_pretty(&snap).map_err(|e| format!("snapshot: {e}"))?;
            std::fs::write(need(&o.out, "--out")?, text + "\n")
                .map_err(|e| format!("{}: {e}", need(&o.out, "--out").unwrap_or_default()))
        }
        "report" => {
            let range = Range::new(
                time::parse_bound(need(&o.from, "--from")?)?,
                time::parse_bound(need(&o.to, "--to")?)?,
            )?;
            let snap = snapshot(&o, range.start)?;
            let r = metrics::report(&snap, range, &options(&o))?;
            write(&o.out, &render::markdown(&r, snap.fetched_at))
        }
        "compare" => {
            let a = parse_range(need(&o.a, "--a")?)?;
            let b = parse_range(need(&o.b, "--b")?)?;
            let snap = snapshot(&o, a.start.min(b.start))?;
            let opts = options(&o);
            let ra = metrics::report(&snap, a, &opts)?;
            let rb = metrics::report(&snap, b, &opts)?;
            write(&o.out, &render::compare(&ra, &rb, snap.fetched_at))
        }
        _ => Err(USAGE.to_string()),
    }
}
