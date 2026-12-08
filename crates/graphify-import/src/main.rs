//! `graphify-import check|link|emits|touches|kb`: see USAGE.

use std::path::PathBuf;
use std::process::ExitCode;

use graphify_import::{
    Error, emitters, kb_table, link_facts, link_kb_docs, load_dir, table, touches,
};
use ncfacts::FactSet;

const USAGE: &str = "usage:\n  graphify-import check <graphify-out-dir>\n  graphify-import link --graph <graphify-out-dir> --facts <data/ncfacts-dir> [--control <id>]\n  graphify-import emits <fact-id|G-or-M-code> --graph <dir> --facts <dir> [--control <id>]\n  graphify-import touches <node-id|label> --graph <dir> --facts <dir> [--control <id>]\n  graphify-import kb --graph <graphify-out-dir> --kb <kb-dir>";

struct Opts {
    graph: PathBuf,
    facts: Option<PathBuf>,
    kb: Option<PathBuf>,
    control: Option<String>,
    positional: Vec<String>,
}

fn parse_opts(args: &[String]) -> Result<Opts, Error> {
    let (mut graph, mut facts, mut kb, mut control, mut positional) =
        (None, None, None, None, Vec::new());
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
            "--kb" => kb = Some(PathBuf::from(val)),
            "--control" => control = Some(val.clone()),
            _ => return Err(Error(format!("unknown option {arg}\n{USAGE}"))),
        }
    }
    let Some(graph) = graph else {
        return Err(Error(format!("--graph is required\n{USAGE}")));
    };
    Ok(Opts {
        graph,
        facts,
        kb,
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
        Some("kb") => {
            let o = parse_opts(&args[1..])?;
            if !o.positional.is_empty() {
                return Err(Error(format!("kb takes no argument\n{USAGE}")));
            }
            if o.facts.is_some() {
                return Err(Error(format!("kb does not take --facts\n{USAGE}")));
            }
            if o.control.is_some() {
                return Err(Error(format!("kb does not take --control\n{USAGE}")));
            }
            let kb =
                o.kb.as_ref()
                    .ok_or_else(|| Error(format!("kb needs --kb\n{USAGE}")))?;
            let g = load_dir(&o.graph)?;
            Ok(kb_table(&link_kb_docs(kb, &g)?))
        }
        Some(cmd @ ("link" | "emits" | "touches")) => {
            let o = parse_opts(&args[1..])?;
            if o.kb.is_some() {
                return Err(Error(format!("{cmd} does not take --kb\n{USAGE}")));
            }
            let facts = o
                .facts
                .as_ref()
                .ok_or_else(|| Error(format!("{cmd} needs --facts\n{USAGE}")))?;
            let want = usize::from(cmd != "link");
            if o.positional.len() != want {
                return Err(Error(format!("{cmd} takes {want} argument(s)\n{USAGE}")));
            }
            let g = load_dir(&o.graph)?;
            let set = FactSet::load_dir(facts).map_err(|e| Error(e.to_string()))?;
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
