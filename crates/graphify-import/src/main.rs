//! `graphify-import check <graphify-out>` and `graphify-import link --graph <dir> --facts <dir>`.

use std::path::PathBuf;
use std::process::ExitCode;

use graphify_import::{Error, link_facts, load_dir, table};
use ncfacts::FactSet;

const USAGE: &str = "usage:\n  graphify-import check <graphify-out-dir>\n  graphify-import link --graph <graphify-out-dir> --facts <data/ncfacts-dir> [--control <id>]";

fn run(args: &[String]) -> Result<String, Error> {
    match args.first().map(String::as_str) {
        Some("check") if args.len() == 2 => {
            let g = load_dir(&PathBuf::from(&args[1]))?;
            Ok(format!(
                "ok: {} nodes, {} edges\n",
                g.nodes.len(),
                g.edges.len()
            ))
        }
        Some("link") => {
            let (mut graph, mut facts, mut control) = (None, None, None);
            let mut it = args[1..].iter();
            while let Some(flag) = it.next() {
                let val = it
                    .next()
                    .ok_or_else(|| Error(format!("{flag} needs a value\n{USAGE}")))?;
                match flag.as_str() {
                    "--graph" => graph = Some(PathBuf::from(val)),
                    "--facts" => facts = Some(PathBuf::from(val)),
                    "--control" => control = Some(val.clone()),
                    _ => return Err(Error(format!("unknown option {flag}\n{USAGE}"))),
                }
            }
            let (Some(graph), Some(facts)) = (graph, facts) else {
                return Err(Error(format!("--graph and --facts are required\n{USAGE}")));
            };
            let g = load_dir(&graph)?;
            let set = FactSet::load_dir(&facts).map_err(|e| Error(e.to_string()))?;
            let links = link_facts(
                set.iter()
                    .filter(|f| control.as_ref().is_none_or(|c| &f.control == c)),
                &g,
            );
            Ok(table(&links))
        }
        _ => Err(Error(USAGE.into())),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(out) => {
            print!("{out}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("graphify-import: {e}");
            ExitCode::from(2)
        }
    }
}
