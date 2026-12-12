//! discord-bot command line: `serve` runs the local test endpoint, `commands` prints the
//! command definitions that Discord's registration takes (after checking them against
//! Discord's limits), `preflight` checks a running endpoint before its URL is given to
//! Discord, `rehearse` runs every command over HTTP on 127.0.0.1 against fake Discord
//! servers and prints the record of the guide's step 7, and `answer` runs one command from
//! JSON on stdin for the gateway bot (CamCraftLabs#167), with no network at all. It never
//! calls Discord's API for registration, holds no bot token, and deploys nothing. It
//! downloads attachments from Discord's hosts and sends the follow-up of heavy commands;
//! with the preflight requests to the URL the caller names, those are the only network calls.

use std::path::PathBuf;
use std::process::ExitCode;

use std::sync::Arc;

use discord_bot::https::{HttpsFetch, HttpsFollowup};
use discord_bot::jobs::{Jobs, MAX_WAIT, Queue};
use discord_bot::part_check::{self, PartCheck};
use discord_bot::{App, PublicKey, answer, commands, preflight, rehearse, server};

const USAGE: &str = "usage:
  discord-bot commands
  discord-bot serve [--root <repo checkout>] [--addr <host:port>]   (env DISCORD_PUBLIC_KEY: 64 hex characters)
  discord-bot preflight <https://<host>/interactions>
  discord-bot rehearse [--root <repo checkout>]   (all commands on 127.0.0.1, no Discord)
  discord-bot answer [--root <repo checkout>]   (one interaction as JSON on stdin, the reply as JSON on stdout; no network)
The server listens on 127.0.0.1:8787 by default. POST /interactions.";

/// Prints the command list only when it fits Discord's registration limits.
fn print_commands() -> Result<(), String> {
    let list = commands();
    let problems = preflight::registration_problems(&list);
    if !problems.is_empty() {
        return Err(format!(
            "the command list breaks Discord's limits:\n  {}",
            problems.join("\n  ")
        ));
    }
    println!("{list}");
    Ok(())
}

/// The local rehearsal of the test-server run: prints its record, or the step that failed.
fn run_rehearse(args: &[String]) -> Result<(), String> {
    let root = match args {
        [] => PathBuf::from("."),
        [flag, dir] if flag == "--root" => PathBuf::from(dir),
        _ => return Err("rehearse takes only --root <repo checkout>".into()),
    };
    for line in rehearse::run(&root, PartCheck::this_program()?)? {
        println!("{line}");
    }
    Ok(())
}

/// The `answer` mode of the gateway hand-off (CamCraftLabs#167): CamCraft Bot runs this for
/// one command, with the interaction on stdin and the reply on stdout, and posts the reply.
fn run_answer(args: &[String]) -> Result<(), String> {
    let root = match args {
        [] => PathBuf::from("."),
        [flag, dir] if flag == "--root" => PathBuf::from(dir),
        _ => return Err("answer takes only --root <repo checkout>".into()),
    };
    answer::run(&root)
}

fn run_preflight(args: &[String]) -> Result<(), String> {
    let [url] = args else {
        return Err("preflight needs exactly one URL".into());
    };
    for line in preflight::endpoint(url)? {
        println!("{line}");
    }
    Ok(())
}

/// Heavy commands: two workers, and at most eight jobs that wait.
const WORKERS: usize = 2;
const QUEUE_DEPTH: usize = 8;

fn serve(args: &[String]) -> Result<(), String> {
    let mut root = PathBuf::from(".");
    let mut addr = "127.0.0.1:8787".to_string();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--root" => root = it.next().ok_or("--root needs a directory")?.into(),
            "--addr" => addr = it.next().ok_or("--addr needs host:port")?.clone(),
            other => return Err(format!("unknown option `{other}`")),
        }
    }
    let key = std::env::var("DISCORD_PUBLIC_KEY")
        .map_err(|_| "set DISCORD_PUBLIC_KEY (the application's public key)")?;
    let jobs = Jobs {
        exec: Arc::new(Queue::start(WORKERS, QUEUE_DEPTH)?),
        followup: Arc::new(HttpsFollowup::discord()),
        part_check: PartCheck::this_program()?,
        max_wait: MAX_WAIT,
    };
    let app = App::load(
        &root,
        Some(PublicKey::from_hex(&key)?),
        Box::new(HttpsFetch::discord()),
    )?
    .with_jobs(jobs);
    let srv =
        tiny_http::Server::http(&addr).map_err(|e| format!("cannot listen on {addr}: {e}"))?;
    eprintln!("listening on http://{addr}/interactions");
    server::serve(&app, &srv);
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.first().map(String::as_str) {
        Some("commands") => print_commands(),
        Some("serve") => serve(&args[1..]),
        Some("preflight") => run_preflight(&args[1..]),
        Some("rehearse") => run_rehearse(&args[1..]),
        Some("answer") => run_answer(&args[1..]),
        // Not in the usage text: `serve` starts it, one process for each part.
        Some(part_check::SUBCOMMAND) => match &args[1..] {
            [name] => part_check::check_stdin(name),
            _ => Err("check-part needs exactly one file name".into()),
        },
        _ => Err(USAGE.to_string()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("discord-bot: {e}");
            ExitCode::from(2)
        }
    }
}
