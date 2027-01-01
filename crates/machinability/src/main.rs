//! `machinability analyze <file> [options]`, `machinability render`, `machinability fix` and
//! `machinability mcp`. Provenance: our own CLI.

use machinability::fix::{Pick, SHARP_CORNER};
use machinability::table::Paint;
use machinability::text::{t, tf};
use machinability::{
    Settings, apply, finish, machines, material_list, mcp, page, rate_file, relief, relief_apply,
    render, shop, textout,
};
use std::io::IsTerminal;
use std::process::ExitCode;

mod make_command;
mod options;

use options::{Coolants, numbers, setting};

/// `what`, with the usage text after it.
fn with_usage(what: String) -> String {
    format!("{what}\n{}", t("cli.usage"))
}

/// The error for an argument that the command does not take.
fn unknown_argument(argument: &str) -> String {
    with_usage(tf("cli.argument", &[("argument", &argument)]))
}

/// The error for an option at the end of the line.
fn needs_value(option: &str) -> String {
    tf("cli.needs_value", &[("option", &option)])
}

/// The error for a `--format` that the command does not have.
fn unknown_format(format: &str) -> String {
    tf("cli.format.unknown", &[("format", &format)])
}

/// `machinability materials [WORDS..] [--format text|json]` (CamCraftLabs#289).
fn run_materials(args: &[String]) -> Result<(), String> {
    let (mut query, mut format) = (Vec::new(), "text".to_string());
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--format" => format = it.next().cloned().ok_or_else(|| needs_value("--format"))?,
            f if f.starts_with("--") => return Err(unknown_argument(f)),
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
            return Err(tf("cli.material.none", &[("query", &query.join(" "))]));
        }
        "text" => print!("{}", material_list::text(&list)),
        other => return Err(unknown_format(other)),
    }
    Ok(())
}

/// `machinability machines [WORDS..] [--format text|json]`.
fn run_machines(args: &[String]) -> Result<(), String> {
    let (mut query, mut format) = (Vec::new(), "text".to_string());
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--format" => format = it.next().cloned().ok_or_else(|| needs_value("--format"))?,
            f if f.starts_with("--") => return Err(unknown_argument(f)),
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
                return Err(tf("cli.machine.none", &[("query", &query.join(" "))]));
            }
            let specs = machinability::specs::all()?;
            for m in &list {
                let line = machines::line(m);
                if specs.iter().any(|s| s.id == m.id) {
                    println!("{line} {}", t("cli.machine.specs"));
                } else {
                    println!("{line}");
                }
            }
        }
        other => return Err(unknown_format(other)),
    }
    Ok(())
}

/// `machinability finishes [--format text|json]`: the Ra choices of `--finish` (CamCraftLabs#292).
fn run_finishes(args: &[String]) -> Result<(), String> {
    let format = match args {
        [] => "text",
        [f, v] if f == "--format" => v.as_str(),
        _ => return Err(with_usage(t("cli.format.finishes").to_string())),
    };
    match format {
        "json" => println!(
            "{}",
            serde_json::to_string_pretty(&finish::grades()?).map_err(|e| e.to_string())?
        ),
        "text" => println!("{}", finish::help()?),
        other => return Err(unknown_format(other)),
    }
    Ok(())
}

fn run_fix(args: &[String]) -> Result<(), String> {
    let mut s = Settings::default();
    let (mut file, mut rule, mut out, mut save, mut radius, mut format) =
        (None, None, None, None, None, None);
    let (mut shape, mut wall) = (None, None);
    let mut pick = Pick::All;
    let mut coolants = Coolants::default();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut val = |name: &str| it.next().cloned().ok_or_else(|| needs_value(name));
        if setting(a, &mut val, &mut s, &mut coolants)? {
            continue;
        }
        match a.as_str() {
            "--rule" => rule = Some(val("--rule")?),
            "--out" => out = Some(val("--out")?),
            "--save" => save = Some(val("--save")?),
            "--shape" => shape = Some(val("--shape")?),
            "--wall" => wall = Some(val("--wall")?),
            "--format" => format = Some(val("--format")?),
            "--radius" => {
                radius = Some(
                    val("--radius")?
                        .parse::<f64>()
                        .map_err(|_| tf("cli.number", &[("option", a)]))?,
                )
            }
            "--finding" => {
                let mut ns = match pick {
                    Pick::Numbers(ns) => ns,
                    Pick::All => Vec::new(),
                    Pick::Like(_) => return Err(t("cli.finding_and_like").into()),
                };
                ns.extend(numbers(&val("--finding")?)?);
                pick = Pick::Numbers(ns);
            }
            "--like" => {
                if pick != Pick::All {
                    return Err(t("cli.finding_and_like").into());
                }
                pick = Pick::Like(val("--like")?.parse().map_err(|_| t("cli.like"))?);
            }
            f if !f.starts_with("--") && file.is_none() => file = Some(f.to_string()),
            other => return Err(unknown_argument(other)),
        }
    }
    coolants.apply(&mut s);
    let file = file.ok_or(t("cli.usage"))?;
    let rule = rule.ok_or_else(|| tf("cli.fix.rule", &[("rule", &SHARP_CORNER)]))?;
    let out = out.ok_or(t("cli.fix.out"))?;
    let format = format.unwrap_or_else(|| "text".into());
    if format != "text" && format != "json" {
        return Err(unknown_format(&format));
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
    let relief = relief::Options::parse(shape.as_deref(), wall.as_deref(), radius)?;
    let done = match relief.filter(|_| rule == SHARP_CORNER) {
        Some(o) => relief_apply::relieve_file(&file, &s, &pick, &o, save.is_some())?,
        None => apply::apply_file(&file, &s, &rule, &pick, radius, save.is_some())?,
    };
    std::fs::write(&out, &done.step).map_err(|e| format!("{out}: {e}"))?;
    if let (Some(path), Some(bytes)) = (&save, &done.design) {
        std::fs::write(path, bytes).map_err(|e| format!("{path}: {e}"))?;
    }
    if format == "json" {
        let v = serde_json::json!({ "out": out, "save": save, "outcome": done.outcome, "left": done.left, "script": done.script });
        println!(
            "{}",
            serde_json::to_string_pretty(&v).map_err(|e| e.to_string())?
        );
    } else {
        print!("{}", done.text);
        let wrote = match &save {
            Some(design) => tf("cli.fix.wrote_two", &[("file", &out), ("design", design)]),
            None => tf("cli.fix.wrote", &[("file", &out)]),
        };
        println!("{wrote}");
    }
    Ok(())
}

/// Says at once that the other sides are tried (CamCraftLabs#1642), beside the result and not in it.
fn say_trying() {
    eprintln!("{}", machinability::rotate::trying());
}

fn run(args: &[String]) -> Result<(), String> {
    match args.first().map(String::as_str) {
        Some("mcp") => mcp::serve(std::io::stdin().lock(), std::io::stdout().lock()),
        Some("fix") => run_fix(&args[1..]),
        Some("make") => make_command::run(&args[1..]),
        Some("machines") => run_machines(&args[1..]),
        Some("materials") => run_materials(&args[1..]),
        Some("finishes") => run_finishes(&args[1..]),
        Some("--help" | "-h" | "help") => {
            let (usage, make) = (t("cli.usage"), t("worksheet.usage"));
            println!("{usage}\n{make}\n\n{}", finish::help()?);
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
                let mut val = |name: &str| it.next().cloned().ok_or_else(|| needs_value(name));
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
                    other => return Err(unknown_argument(other)),
                }
            }
            coolants.apply(&mut s);
            let file = file.ok_or(t("cli.usage"))?;
            if render_cmd {
                if as_page && view.is_some() {
                    return Err(t("cli.view_and_page").into());
                }
                let view = render::View::parse(view.as_deref().unwrap_or("iso"))?;
                let (b, a) = rate_file(&file, &s, say_trying)?;
                if as_page {
                    print!("{}", page::html(&b, &a));
                } else {
                    print!("{}", render::svg(&b, &a, view));
                }
                return Ok(());
            }
            let format = format.as_deref().unwrap_or("text");
            // JSON is for a program, which may read both outputs as one.
            let say = if format == "json" { || {} } else { say_trying };
            let (_, a) = rate_file(&file, &s, say)?;
            match format {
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
                other => return Err(unknown_format(other)),
            }
            Ok(())
        }
        _ => Err(t("cli.usage").to_string()),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{}", tf("cli.error", &[("error", &e)]));
            ExitCode::from(2)
        }
    }
}
