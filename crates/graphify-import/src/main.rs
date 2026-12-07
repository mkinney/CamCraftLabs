//! `graphify-import check|link|emits|touches`: see USAGE.

use std::path::PathBuf;
use std::process::ExitCode;

use graphify_import::{Error, emitters, link_facts, load_dir, table, touches};
use ncfacts::FactSet;

const USAGE: &str = "usage:\n  graphify-import check <graphify-out-dir>\n  graphify-import link --graph <graphify-out-dir> --facts <data/ncfacts-dir> [--control <id>]\n  graphify-import emits <fact-id|G-or-M-code> --graph <dir> --facts <dir> [--control <id>]\n  graphify-import touches <node-id|label> --graph <dir> --facts <dir> [--control <id>]";

struct Opts {
    graph: PathBuf,
    facts: PathBuf,
    control: Option<String>,
    positional: Vec<String>,
}

fn parse_opts(args: &[String]) -> Result<Opts, Error> {
    let (mut graph, mut facts, mut control, mut positional) = (None, None, None, Vec::new());
    let mut it = args.iter();
    while let Some(arg) = it.next() {
        if !arg.starts_with("--") {
            positional.push(arg.clone());
            continue;
        }
        let val = it
            .next()
            .ok_or_else(|| Error(format!("{arg} needs a value\n{USAGE}")))?;
        match arg.as_str() {
            "--graph" => graph = Some(PathBuf::from(val)),
            "--facts" => facts = Some(PathBuf::from(val)),
            "--control" => control = Some(val.clone()),
            _ => return Err(Error(format!("unknown option {arg}\n{USAGE}"))),
        }
    }
    let (Some(graph), Some(facts)) = (graph, facts) else {
        return Err(Error(format!("--graph and --facts are required\n{USAGE}")));
    };
    Ok(Opts {
        graph,
        facts,
        control,
        positional,
    })
}

fn run(args: &[String]) -> Result<String, Error> {
    let cmd = args.first().map(String::as_str);
    match cmd {
        Some("check") if args.len() == 2 => {
            let g = load_dir(&PathBuf::from(&args[1]))?;
            Ok(format!(
                "ok: {} nodes, {} edges\n",
                g.nodes.len(),
                g.edges.len()
            ))
        }
        Some(cmd @ ("link" | "emits" | "touches")) => {
            let o = parse_opts(&args[1..])?;
            let want = usize::from(cmd != "link");
            if o.positional.len() != want {
                return Err(Error(format!("{cmd} takes {want} argument(s)\n{USAGE}")));
            }
            let g = load_dir(&o.graph)?;
            let set = FactSet::load_dir(&o.facts).map_err(|e| Error(e.to_string()))?;
            let facts = set
                .iter()
                .filter(|f| o.control.as_ref().is_none_or(|c| &f.control == c));
            let links = match cmd {
                "emits" => emitters(facts, &g, &o.positional[0])?,
                "touches" => touches(facts, &g, &o.positional[0])?,
                _ => link_facts(facts, &g),
            };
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
