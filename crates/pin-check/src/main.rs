//! pin-check command line: `run` checks one CamCraft fix PR, `replay` checks
//! a list of them. Original design; no outside source.

use std::path::PathBuf;
use std::process::ExitCode;

use pin_check::check::{self, Options};
use pin_check::{replay, report};

const USAGE: &str = "usage:
  pin-check run --camcraft <clone> --pr <N> [--merge <sha>] [--base <sha>] [--ref <ref>]
                [--out <dir>] [--scratch <dir>] [--target-dir <dir>] [--jobs <n>]
                [--timeout <secs>] [--no-run]
  pin-check replay --camcraft <clone> --list <file> [--only <N>...] [--out <dir>]
                  [--scratch <dir>] [--target-dir <dir>] [--jobs <n>] [--timeout <secs>]
                  [--no-run]

The CamCraft clone is only read; pin-check works in a throwaway clone under
--scratch. It copies the PR's test files onto the PR's base commit (the merge
base of the PR and main at the merge commit) and runs the named tests there,
then reports one of: fails on the parent (good), passes on the parent (does
not pin), does not compile on the parent (needs a human look). The replay list
holds `PR [MERGE_SHA]` lines, as mutation/replay-prs.txt does. Defaults:
--out scratch/pin-check, --scratch <out>/clone, --target-dir <out>/target,
--ref: the first of refs/remotes/upstream/main, refs/remotes/origin/main,
refs/heads/main that the clone has. Each cargo run is capped at --timeout
seconds (default 1800, 0 removes the cap); a run past the cap is stopped with
its whole process group on Unix and reported as a human look. Exit 0 when the
check ran, 2 on an error.";

struct Args {
    opts: Options,
    replay_list: Option<PathBuf>,
    only: Vec<u32>,
}

fn value<I: Iterator<Item = String>>(it: &mut I, flag: &str) -> Result<String, String> {
    it.next().ok_or_else(|| format!("{flag} needs a value"))
}

fn parse(args: &[String]) -> Result<Args, String> {
    let (sub, mut rest): (String, Vec<String>) = match args.split_first() {
        Some((sub, rest)) => (sub.clone(), rest.to_vec()),
        None => return Err(USAGE.to_string()),
    };
    if matches!(sub.as_str(), "help" | "--help" | "-h") {
        return Err(USAGE.to_string());
    }
    // --only takes one or more numbers; pull them out before the main scan.
    let mut only: Vec<u32> = Vec::new();
    let mut kept: Vec<String> = Vec::new();
    {
        let mut i = 0;
        while i < rest.len() {
            if rest[i] == "--only" {
                i += 1;
                while i < rest.len() && !rest[i].starts_with("--") {
                    let v = std::mem::take(&mut rest[i]);
                    only.push(
                        v.parse()
                            .map_err(|_| format!("--only needs PR numbers, got {v}"))?,
                    );
                    i += 1;
                }
            } else {
                kept.push(std::mem::take(&mut rest[i]));
                i += 1;
            }
        }
    }
    let mut camcraft: Option<PathBuf> = None;
    let mut out = PathBuf::from("scratch/pin-check");
    let mut scratch: Option<PathBuf> = None;
    let mut target_dir: Option<PathBuf> = None;
    let mut jobs: Option<u32> = None;
    let mut timeout: Option<u64> = None;
    let mut no_run = false;
    let mut pr: Option<u32> = None;
    let mut merge: Option<String> = None;
    let mut base: Option<String> = None;
    let mut reref: Option<String> = None;
    let mut list: Option<PathBuf> = None;
    let mut it = kept.into_iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--camcraft" => camcraft = Some(PathBuf::from(value(&mut it, "--camcraft")?)),
            "--out" => out = PathBuf::from(value(&mut it, "--out")?),
            "--scratch" => scratch = Some(PathBuf::from(value(&mut it, "--scratch")?)),
            "--target-dir" => target_dir = Some(PathBuf::from(value(&mut it, "--target-dir")?)),
            "--jobs" => {
                jobs = Some(
                    value(&mut it, "--jobs")?
                        .parse()
                        .map_err(|_| "--jobs needs a number".to_string())?,
                )
            }
            "--timeout" => {
                timeout = Some(
                    value(&mut it, "--timeout")?
                        .parse()
                        .map_err(|_| "--timeout needs a number of seconds".to_string())?,
                )
            }
            "--no-run" => no_run = true,
            "--pr" => {
                pr = Some(
                    value(&mut it, "--pr")?
                        .parse()
                        .map_err(|_| "--pr needs a number".to_string())?,
                )
            }
            "--merge" => merge = Some(value(&mut it, "--merge")?),
            "--base" => base = Some(value(&mut it, "--base")?),
            "--ref" => reref = Some(value(&mut it, "--ref")?),
            "--list" => list = Some(PathBuf::from(value(&mut it, "--list")?)),
            other => return Err(format!("unknown argument `{other}`\n\n{USAGE}")),
        }
    }
    let camcraft = camcraft.ok_or("--camcraft <clone> is required")?;
    let scratch = scratch.unwrap_or_else(|| out.join("clone"));
    let target_dir = target_dir.unwrap_or_else(|| out.join("target"));
    std::fs::create_dir_all(&out).map_err(|e| format!("{}: {e}", out.display()))?;
    let opts = Options {
        camcraft,
        out,
        scratch,
        target_dir,
        jobs,
        timeout,
        no_run,
        pr: pr.unwrap_or(0),
        merge,
        base,
        reref,
    };
    match sub.as_str() {
        "run" if pr.is_some() => Ok(Args {
            opts,
            replay_list: None,
            only,
        }),
        "replay" if list.is_some() => Ok(Args {
            opts,
            replay_list: list,
            only,
        }),
        "run" => Err("run needs --pr <N>".to_string()),
        "replay" => Err("replay needs --list <file>".to_string()),
        other => Err(format!("unknown command `{other}`\n\n{USAGE}")),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let parsed = parse(&args);
    let args = match parsed {
        Ok(a) => a,
        Err(e) => {
            eprintln!("pin-check: {e}");
            return ExitCode::from(2);
        }
    };
    let result = match &args.replay_list {
        Some(list) => match replay::read_list(list)
            .and_then(|entries| replay::run_all(&args.opts, &entries, &args.only))
        {
            Ok(reports) => {
                println!("\n{}", report::replay_table(&reports));
                Ok(())
            }
            Err(e) => Err(e),
        },
        None => match check::run(&args.opts) {
            Ok(r) => {
                println!("{}", report::one_line(&r));
                Ok(())
            }
            Err(e) => Err(e),
        },
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("pin-check: {e}");
            ExitCode::from(2)
        }
    }
}
