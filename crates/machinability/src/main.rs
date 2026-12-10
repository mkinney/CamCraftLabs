//! `machinability analyze <file> [options]` and `machinability mcp`. Provenance: our own CLI.

use machinability::settings::{parse_directions, parse_thread};
use machinability::{Settings, analyze_file, analyze_with_brep, mcp, page, render};
use std::process::ExitCode;

const USAGE: &str = "usage:
  machinability analyze <part.step|part.solidcraft|part.json> [--format text|json|markdown]
                        [--directions top|6|4axis|4axis-b|4axis-reclamp|3+2|+z,-x,..]
                        [--tool-min-radius MM] [--stock X,Y,Z] [--travel X,Y,Z]
                        [--material aluminum-6061|stainless-304|titanium-6al4v|..] [--thread SPEC:DEPTH[:HOLE_DEPTH]]..
  machinability render <part> [--view iso|iso-back|top|bottom|front|back|left|right] [--page] [analyze options]
                        SVG picture with the findings marked; --page writes the whole HTML page
  machinability mcp          MCP server on stdin and stdout (tools analyze_part, render_findings)";

/// The notes that the summary's "Not checked: see the notes below" points to, for the CLI.
const NOTES: &str = "Notes: the checks are a screen by point probes on a mesh, not a proof, and the limits are rules of thumb that are settings. What is not checked: docs/machinability.md, section Limits.";

fn triple(t: &str) -> Result<[f64; 3], String> {
    let n: Vec<f64> = t.split(',').filter_map(|x| x.trim().parse().ok()).collect();
    match n.as_slice() {
        [x, y, z] => Ok([*x, *y, *z]),
        _ => Err(format!("'{t}': give X,Y,Z")),
    }
}

fn run(args: &[String]) -> Result<(), String> {
    match args.first().map(String::as_str) {
        Some("mcp") => mcp::serve(std::io::stdin().lock(), std::io::stdout().lock()),
        Some("analyze" | "render") => {
            let render_cmd = args[0] == "render";
            let (mut view, mut as_page) = (None, false);
            let mut s = Settings::default();
            let (mut file, mut format) = (None, None);
            let mut it = args[1..].iter();
            while let Some(a) = it.next() {
                let mut val =
                    |name: &str| it.next().cloned().ok_or(format!("{name} needs a value"));
                match a.as_str() {
                    "--view" if render_cmd => view = Some(val("--view")?),
                    "--page" if render_cmd => as_page = true,
                    "--format" if !render_cmd => format = Some(val("--format")?),
                    "--directions" => s.directions = parse_directions(&val("--directions")?)?,
                    "--tool-min-radius" => {
                        s.tool_min_radius = val("--tool-min-radius")?
                            .parse()
                            .map_err(|_| "--tool-min-radius: a number")?
                    }
                    "--stock" => s.stock = Some(triple(&val("--stock")?)?),
                    "--travel" => s.travel = Some(triple(&val("--travel")?)?),
                    "--material" => {
                        let m = val("--material")?;
                        machinability::material::lookup(&m)?;
                        s.material = m;
                    }
                    "--thread" => s.threads.push(parse_thread(&val("--thread")?)?),
                    f if !f.starts_with("--") && file.is_none() => file = Some(f.to_string()),
                    other => return Err(format!("unknown argument {other}\n{USAGE}")),
                }
            }
            let file = file.ok_or(USAGE)?;
            if render_cmd {
                if as_page && view.is_some() {
                    return Err("--view does not apply with --page (the page has two views)".into());
                }
                let view = render::View::parse(view.as_deref().unwrap_or("iso"))?;
                let (b, a) = analyze_with_brep(&file, &s)?;
                if as_page {
                    print!("{}", page::html(&b, &a));
                } else {
                    print!("{}", render::svg(&b, &a, view));
                }
                return Ok(());
            }
            let a = analyze_file(&file, &s)?;
            match format.as_deref().unwrap_or("text") {
                "json" => println!(
                    "{}",
                    serde_json::to_string_pretty(&a).map_err(|e| e.to_string())?
                ),
                "markdown" if a.report.findings.is_empty() => {
                    print!("{}\n\n{NOTES}\n", a.summary)
                }
                "markdown" => print!("{}", findings::render_markdown(&a.report.findings)),
                "text" => {
                    println!(
                        "{file}: score {:.0} ({}), {}, material {}",
                        a.score, a.verdict, a.setups_text, a.material
                    );
                    if a.report.findings.is_empty() {
                        println!("{}\n{NOTES}", a.summary);
                    }
                    for f in &a.report.findings {
                        println!("{}", findings::render_text(f));
                    }
                }
                other => return Err(format!("unknown format {other}")),
            }
            Ok(())
        }
        _ => Err(USAGE.to_string()),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("machinability: {e}");
            ExitCode::from(2)
        }
    }
}
