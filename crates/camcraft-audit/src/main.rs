//! Entry point of the MCP server; follows the public MCP stdio transport (JSON-RPC lines) as CamCraft uses it.
//! `camcraft-audit mcp [--rules-dir <dir>] [--root <dir>]`: the MCP server on
//! stdin and stdout. Nothing else is written to stdout; errors go to stderr.

use std::path::PathBuf;
use std::process::ExitCode;

use camcraft_audit::audit_nc::Rules;
use camcraft_audit::files::Access;
use camcraft_audit::{rpc, tools::Server};

const USAGE: &str = "usage: camcraft-audit mcp [--rules-dir <dir>] [--root <dir>]
  --rules-dir  extra nc-lint rule files (*.toml); same control replaces the built-in set
  --root       only read files inside this directory";

fn run(args: &[String]) -> Result<(), String> {
    if args.first().map(String::as_str) != Some("mcp") {
        return Err(USAGE.into());
    }
    let (mut rules_dir, mut root) = (None, None);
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
            _ => return Err(USAGE.into()),
        }
    }
    let server = Server {
        rules: Rules::load(rules_dir.as_deref())?,
        access: Access { root },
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
