//! Entry point of the MCP server; follows the public MCP stdio transport (JSON-RPC lines) as CamCraft uses it.
//! `camcraft-audit mcp [--rules-dir <dir>] [--root <dir>] [--harness <file>]`: the MCP server on
//! stdin and stdout. Nothing else is written to stdout; errors go to stderr.

use std::path::PathBuf;
use std::process::ExitCode;

use camcraft_audit::audit_nc::Rules;
use camcraft_audit::files::Access;
use camcraft_audit::{rpc, tools::Server};

const USAGE: &str =
    "usage: camcraft-audit mcp [--rules-dir <dir>] [--root <dir>] [--harness <file>]
  --rules-dir  extra nc-lint rule files (*.toml); same control replaces the built-in set
  --root       only read files inside this directory
  --harness    the audit_toolpath harness: a TOML file with one [harness] table
               (the pilot containers by default)";

fn run(args: &[String]) -> Result<(), String> {
    if args.first().map(String::as_str) != Some("mcp") {
        return Err(USAGE.into());
    }
    let (mut rules_dir, mut root, mut harness_file) = (None, None, None);
    let mut it = args[1..].iter();
    while let Some(a) = it.next() {
        let v = |it: &mut std::slice::Iter<String>| {
            it.next()
                .map(PathBuf::from)
                .ok_or(format!("{a} needs a directory"))
        };
        match a.as_str() {
            "--rules-dir" => rules_dir = Some(v(&mut it)?),
            "--root" => root = Some(v(&mut it)?),
            "--harness" => harness_file = Some(v(&mut it)?),
            _ => return Err(USAGE.into()),
        }
    }
    // The operator's harness: the containers and the paths inside them that
    // `audit_toolpath` runs in. A case file's `[harness]` must match it.
    let harness = match harness_file {
        Some(p) => {
            let text =
                std::fs::read_to_string(&p).map_err(|e| format!("harness {}: {e}", p.display()))?;
            cl_check::case::Harness::parse(&text)
                .map_err(|e| format!("harness {}: {e}", p.display()))?
        }
        None => camcraft_audit::audit_toolpath::default_harness(),
    };
    let server = Server {
        rules: Rules::load(rules_dir.as_deref())?,
        access: Access { root },
        harness,
    };
    let stdin = std::io::stdin();
    rpc::serve(&server, stdin.lock(), std::io::stdout().lock()).map_err(|e| e.to_string())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("camcraft-audit: {e}");
            ExitCode::from(2)
        }
    }
}
