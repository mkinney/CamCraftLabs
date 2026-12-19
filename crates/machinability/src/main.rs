//! `machinability analyze <file> [options]`, `machinability render`, `machinability fix` and
//! `machinability mcp`. Provenance: our own CLI.

use machinability::coolant::Coolant;
use machinability::fix::{Pick, SHARP_CORNER};
use machinability::settings::{length, parse_directions, parse_thread, size};
use machinability::table::Paint;
use machinability::{
    Settings, analyze_file, analyze_with_brep, apply, finish, fix, machines, material_list, mcp,
    page, render, shop, textout,
};
use std::io::IsTerminal;
use std::process::ExitCode;

const USAGE: &str = "usage:
  machinability analyze <part.step|part.solidcraft|part.json> [--format text|json|markdown|report]
                        [--directions top|6|4axis|4axis-b|4axis-reclamp|3+2|+z,-x,..]
                        [--tool-min-radius MM] [--stock X,Y,Z] [--travel X,Y,Z | --machine ID]
                        [--workholding-height MM] [--tool-length MM] (Z room; default each 100 or a quarter of Z travel, the less)
                        [--min-drill MM] (smallest practical drill, default 3; 0: no small hole check)
                        [--bored-hole FACE_ID[,FACE_ID]..] [--material ID (machinability materials)] [--thread SPEC:DEPTH[:HOLE_DEPTH]]..
                        [--coolant flood|mist|air|none]  the machine's coolant (default flood)
                        [--finish standard|6.3|3.2|1.6|0.8|0.4|0.2|RAum|RAuin] (required finish Ra, default
                        standard = 3.2 um / 125 uin; `machinability finishes` says what each means)
                        [--hardened] (a steel part hardened after machining: MACH-HARDEN) [--all] [--sources]
                        text and markdown: the score table, then one card per problem; --all lists
                        every place of a problem, --sources prints the sources [n] in full; colour
                        on a terminal only (not when piped or with NO_COLOR); json: everything;
                        report: a short Markdown report to send to a shop (part, settings, score,
                        each finding's faces and fix)
  machinability finishes [--format text|json]
                        the Ra choices of --finish in plain words, with their uin values and sources
  machinability render <part> [--view iso|iso-back|top|bottom|front|back|left|right] [--page] [analyze options]
                        SVG picture with the findings marked; --page writes the whole HTML page
  machinability fix <part.step|part.sc|part.solidcraft> --rule MACH-SHARP-CORNER --out fixed.step [--save fixed.sc]
                        [--radius MM] [--finding N[,N..]].. [--like N] [--format text|json] [analyze options]
                        rounds the flagged inside corners with SolidCraft headless, checks the part again
                        and writes it; findings are numbered from 1 as analyze lists them (default: all of
                        the rule; --like N: all in the group of finding N); the radius defaults to 1.3 x
                        --tool-min-radius; a design input also gets the changed design (default fixed.sc)
  machinability machines [WORDS..] [--format text|json]
                        the machines that --machine takes, with their X, Y, Z travel; WORDS filter them
                        (\"770\" lists the Tormach 770s); --machine takes an id or words that match one machine
                        a machine marked [specs] has its limits from its operator manual: the travel and
                        spindle speed findings cite the manual page
  machinability materials [WORDS..] [--format text|json]
                        the materials that --material takes, by group, each group from the easiest to
                        the hardest to cut; WORDS filter them (\"crs\" finds cold-rolled 1018, \"delrin\" acetal);
                        no match is an error in text, and [] with exit 0 in json (for scripts)
  machinability mcp         MCP server on stdin and stdout (tools analyze_part, render_findings, apply_fix,
                        list_machines, list_materials)";

/// `machinability materials [WORDS..] [--format text|json]` (CamCraftLabs#289).
fn run_materials(args: &[String]) -> Result<(), String> {
    let (mut query, mut format) = (Vec::new(), "text".to_string());
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--format" => format = it.next().cloned().ok_or("--format needs a value")?,
            f if f.starts_with("--") => return Err(format!("unknown argument {f}\n{USAGE}")),
            w => query.push(w.to_string()),
        }
    }
    let list = material_list::search(&query.join(" "))?;
    match format.as_str() {
        "json" => println!(
            "{}",
            serde_json::to_string_pretty(&list).map_err(|e| e.to_string())?
        ),
        "text" if list.is_empty() => {
            return Err(format!("no material matches '{}'", query.join(" ")));
        }
        "text" => print!("{}", material_list::text(&list)),
        other => return Err(format!("unknown format {other}")),
    }
    Ok(())
}

/// `machinability machines [WORDS..] [--format text|json]`.
fn run_machines(args: &[String]) -> Result<(), String> {
    let (mut query, mut format) = (Vec::new(), "text".to_string());
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--format" => format = it.next().cloned().ok_or("--format needs a value")?,
            f if f.starts_with("--") => return Err(format!("unknown argument {f}\n{USAGE}")),
            w => query.push(w.to_string()),
        }
    }
    let list = machines::search(&query.join(" "))?;
    match format.as_str() {
        "json" => println!(
            "{}",
            serde_json::to_string_pretty(&machinability::specs::listed(&list)?)
                .map_err(|e| e.to_string())?
        ),
        "text" => {
            if list.is_empty() {
                return Err(format!("no machine matches '{}'", query.join(" ")));
            }
            let specs = machinability::specs::all()?;
            for m in &list {
                let mark = if specs.iter().any(|s| s.id == m.id) {
                    " [specs]"
                } else {
                    ""
                };
                println!("{}{mark}", machines::line(m));
            }
        }
        other => return Err(format!("unknown format {other}")),
    }
    Ok(())
}

/// `machinability finishes [--format text|json]`: the Ra choices of `--finish` (CamCraftLabs#292).
fn run_finishes(args: &[String]) -> Result<(), String> {
    let format = match args {
        [] => "text",
        [f, v] if f == "--format" => v.as_str(),
        _ => return Err(format!("finishes takes only --format text|json\n{USAGE}")),
    };
    match format {
        "json" => println!(
            "{}",
            serde_json::to_string_pretty(&finish::grades()?).map_err(|e| e.to_string())?
        ),
        "text" => println!("{}", finish::help()?),
        other => return Err(format!("unknown format {other}")),
    }
    Ok(())
}

fn triple(t: &str) -> Result<[f64; 3], String> {
    let n: Vec<f64> = t.split(',').filter_map(|x| x.trim().parse().ok()).collect();
    match n.as_slice() {
        [x, y, z] => Ok([*x, *y, *z]),
        _ => Err(format!("'{t}': give X,Y,Z")),
    }
}

/// The coolant given with `--coolant` and the one of the `--machine`, kept apart until all
/// arguments are read: the machine fills the coolant only when `--coolant` is not given
/// (CamCraftLabs#290).
#[derive(Default)]
struct Coolants {
    given: Option<Coolant>,
    machine: Option<Coolant>,
}

impl Coolants {
    fn apply(&self, s: &mut Settings) {
        s.coolant = machines::coolant_for(self.machine, self.given);
    }
}

/// Sets one analyze option; false when `a` is not one.
fn setting(
    a: &str,
    value: &mut dyn FnMut(&str) -> Result<String, String>,
    s: &mut Settings,
    c: &mut Coolants,
) -> Result<bool, String> {
    match a {
        "--directions" => s.directions = parse_directions(&value(a)?)?,
        "--tool-min-radius" => {
            s.tool_min_radius = value(a)?
                .parse()
                .map_err(|_| "--tool-min-radius: a number")?
        }
        "--stock" => s.stock = Some(size("--stock", triple(&value(a)?)?)?),
        "--travel" | "--machine" if s.travel.is_some() => {
            return Err("give --machine or --travel once, not both".into());
        }
        "--travel" => s.travel = Some(size("--travel", triple(&value(a)?)?)?),
        "--workholding-height" | "--tool-length" | "--min-drill" => {
            let x = value(a)?
                .parse::<f64>()
                .map_err(|_| format!("{a}: a number in mm"))?;
            let x = length(a, x)?;
            match a {
                "--tool-length" => s.tool_length = Some(x),
                "--min-drill" => s.min_drill = x,
                _ => s.workholding_height = Some(x),
            }
        }
        "--machine" => {
            let m = machines::lookup(&value(a)?)?;
            s.travel = Some(m.travel_mm);
            c.machine = m.coolant;
            // A machine with specs: its manual facts, cited in the findings (CamCraftLabs#572).
            machinability::specs::pick(s, &m.id)?;
        }
        "--material" => {
            let m = value(a)?;
            machinability::material::lookup(&m)?;
            s.material = m;
        }
        "--coolant" => c.given = Some(machinability::coolant::parse(&value(a)?)?),
        "--thread" => s.threads.push(parse_thread(&value(a)?)?),
        "--bored-hole" => s
            .bored_holes
            .extend(numbers(&value(a)?).map_err(|_| "bored-hole: give nonnegative wall face ids")?),
        "--finish" => s.finish_ra = finish::parse(&value(a)?)?,
        "--hardened" => s.hardened = true,
        _ => return Ok(false),
    }
    Ok(true)
}

fn numbers(t: &str) -> Result<Vec<usize>, String> {
    t.split(',')
        .map(|x| {
            x.trim()
                .parse::<usize>()
                .map_err(|_| format!("'{x}': a finding number"))
        })
        .collect()
}

fn run_fix(args: &[String]) -> Result<(), String> {
    let mut s = Settings::default();
    let (mut file, mut rule, mut out, mut save, mut radius, mut format) =
        (None, None, None, None, None, None);
    let mut pick = Pick::All;
    let mut coolants = Coolants::default();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut val = |name: &str| it.next().cloned().ok_or(format!("{name} needs a value"));
        if setting(a, &mut val, &mut s, &mut coolants)? {
            continue;
        }
        match a.as_str() {
            "--rule" => rule = Some(val("--rule")?),
            "--out" => out = Some(val("--out")?),
            "--save" => save = Some(val("--save")?),
            "--format" => format = Some(val("--format")?),
            "--radius" => {
                radius = Some(
                    val("--radius")?
                        .parse::<f64>()
                        .map_err(|_| "--radius: a number")?,
                )
            }
            "--finding" => {
                let mut ns = match pick {
                    Pick::Numbers(ns) => ns,
                    Pick::All => Vec::new(),
                    Pick::Like(_) => return Err("--finding and --like do not go together".into()),
                };
                ns.extend(numbers(&val("--finding")?)?);
                pick = Pick::Numbers(ns);
            }
            "--like" => {
                if pick != Pick::All {
                    return Err("--finding and --like do not go together".into());
                }
                pick = Pick::Like(
                    val("--like")?
                        .parse()
                        .map_err(|_| "--like: a finding number")?,
                );
            }
            f if !f.starts_with("--") && file.is_none() => file = Some(f.to_string()),
            other => return Err(format!("unknown argument {other}\n{USAGE}")),
        }
    }
    coolants.apply(&mut s);
    let file = file.ok_or(USAGE)?;
    let rule = rule.ok_or(format!("--rule is needed ({SHARP_CORNER})"))?;
    let out = out.ok_or("--out is needed: the file for the changed STEP")?;
    let format = format.unwrap_or_else(|| "text".into());
    if format != "text" && format != "json" {
        return Err(format!("unknown format {format}"));
    }
    let save = save.or_else(|| {
        apply::is_design(&file).then(|| {
            let stem = out
                .strip_suffix(".step")
                .or_else(|| out.strip_suffix(".stp"))
                .unwrap_or(&out);
            format!("{stem}.sc")
        })
    });
    let done = apply::apply_file(&file, &s, &rule, &pick, radius, save.is_some())?;
    std::fs::write(&out, &done.step).map_err(|e| format!("{out}: {e}"))?;
    if let (Some(path), Some(bytes)) = (&save, &done.design) {
        std::fs::write(path, bytes).map_err(|e| format!("{path}: {e}"))?;
    }
    if format == "json" {
        let v = serde_json::json!({ "out": out, "save": save, "outcome": done.outcome, "script": done.script });
        println!(
            "{}",
            serde_json::to_string_pretty(&v).map_err(|e| e.to_string())?
        );
    } else {
        print!("{}", fix::text(&done.outcome));
        println!(
            "wrote {out}{}",
            save.map(|p| format!(" and {p}")).unwrap_or_default()
        );
    }
    Ok(())
}

fn run(args: &[String]) -> Result<(), String> {
    match args.first().map(String::as_str) {
        Some("mcp") => mcp::serve(std::io::stdin().lock(), std::io::stdout().lock()),
        Some("fix") => run_fix(&args[1..]),
        Some("machines") => run_machines(&args[1..]),
        Some("materials") => run_materials(&args[1..]),
        Some("finishes") => run_finishes(&args[1..]),
        Some("--help" | "-h" | "help") => {
            println!("{USAGE}\n\n{}", finish::help()?);
            Ok(())
        }
        Some("analyze" | "render") => {
            let render_cmd = args[0] == "render";
            let (mut view, mut as_page) = (None, false);
            let mut s = Settings::default();
            let (mut file, mut format) = (None, None);
            let mut out = textout::Options::default();
            let mut coolants = Coolants::default();
            let mut it = args[1..].iter();
            while let Some(a) = it.next() {
                let mut val =
                    |name: &str| it.next().cloned().ok_or(format!("{name} needs a value"));
                if setting(a, &mut val, &mut s, &mut coolants)? {
                    continue;
                }
                match a.as_str() {
                    "--view" if render_cmd => view = Some(val("--view")?),
                    "--page" if render_cmd => as_page = true,
                    "--format" if !render_cmd => format = Some(val("--format")?),
                    "--all" if !render_cmd => out.all = true,
                    "--sources" if !render_cmd => out.sources = true,
                    f if !f.starts_with("--") && file.is_none() => file = Some(f.to_string()),
                    other => return Err(format!("unknown argument {other}\n{USAGE}")),
                }
            }
            coolants.apply(&mut s);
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
                "markdown" => print!("{}", textout::markdown(&a, out)),
                "report" => print!(
                    "{}",
                    shop::report(&a, &shop::face_numbers(&a)).to_markdown()
                ),
                "text" => {
                    // Colour on a terminal only: never when piped or with NO_COLOR (CamCraftLabs#282).
                    out.paint = Paint(Paint::wanted(
                        std::io::stdout().is_terminal(),
                        std::env::var_os("NO_COLOR").as_deref(),
                    ));
                    print!("{}", textout::text(&a, out));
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
