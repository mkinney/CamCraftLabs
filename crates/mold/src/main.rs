//! `mold check <part> [options]`, `mold make`, `mold air`, `mold render` and `mold mcp`.
//! Provenance: our own CLI.

use mold::catalog::{t, tf};
use mold::render_cli::{check_option, needs_value, unknown_argument};
use mold::{Settings, check_file, mcp};
use std::process::ExitCode;

fn run(args: &[String]) -> Result<(), String> {
    match args.first().map(String::as_str) {
        Some("mcp") => mcp::serve(std::io::stdin().lock(), std::io::stdout().lock()),
        Some("make") => mold::make_cli::run(&args[1..]),
        Some("air") => {
            print!("{}", mold::air_cli::run(&args[1..])?);
            Ok(())
        }
        Some("finished") => {
            print!("{}", mold::finished_cli::run(&args[1..])?);
            Ok(())
        }
        Some("shell") => {
            print!("{}", mold::shell_cli::run(&args[1..])?);
            Ok(())
        }
        Some("render") => {
            print!("{}", mold::render_cli::run(&args[1..])?);
            Ok(())
        }
        Some("check") => {
            let mut s = Settings::default();
            let (mut file, mut format, mut script) = (None, None, None);
            let (mut process, mut material, mut machine) = (None, None, None);
            let mut it = args[1..].iter();
            while let Some(a) = it.next() {
                let mut val = |name: &str| it.next().cloned().ok_or_else(|| needs_value(name));
                // --material and --process are read here, not in `check_option`: a metal is
                // checked against the process row by `process_and_material` below.
                match a.as_str() {
                    "--material" => {
                        material = Some(val("--material")?);
                        continue;
                    }
                    "--machine" => {
                        machine = Some(val("--machine")?);
                        continue;
                    }
                    "--process" => {
                        process = Some(val("--process")?);
                        continue;
                    }
                    // The silicone of a silicone mold and its backing (CamCraftLabs#961).
                    "--silicone" => {
                        s.silicone.silicone = Some(val("--silicone")?);
                        continue;
                    }
                    "--backing" => {
                        s.silicone.backing = Some(val("--backing")?);
                        continue;
                    }
                    // Up while the mold is filled: `turned` (over), `same`, or as `--pull`.
                    "--fill-up" => {
                        s.silicone.fill = mold::silicone_ask::Fill::read(&val("--fill-up")?)?;
                        continue;
                    }
                    "--all-directions" => {
                        s.silicone.all_directions = true;
                        continue;
                    }
                    _ => {}
                }
                if check_option(a, &mut it, &mut s)? {
                    continue;
                }
                let mut val = |name: &str| it.next().cloned().ok_or_else(|| needs_value(name));
                match a.as_str() {
                    "--format" => format = Some(val("--format")?),
                    "--draft-script" => script = Some(val("--draft-script")?),
                    f if !f.starts_with("--") && file.is_none() => file = Some(f.to_string()),
                    other => return Err(unknown_argument(other, "cli.check.usage")),
                }
            }
            let (p, m) =
                mold::settings::process_and_material(process.as_deref(), material.as_deref())?;
            s.process = p;
            s.material = m;
            s.silicone.only_for(&s.process)?;
            let file = file.ok_or(t("cli.check.usage"))?;
            let (c, press) = match machine.as_deref() {
                Some(m) => mold::press::check_file(&file, &s, m).map(|(c, p)| (c, Some(p)))?,
                None => (check_file(&file, &s)?, None),
            };
            let press_line = press.as_ref().map(|p| p.line());
            let press_notes = press.as_ref().map(|p| p.note_lines()).unwrap_or_default();
            if let Some(path) = script {
                let body = match &c.draft_script {
                    Some(v) => serde_json::to_string_pretty(v).map_err(|e| e.to_string())?,
                    None => return Err(t("cli.no_draft").into()),
                };
                std::fs::write(&path, body + "\n").map_err(|e| format!("{path}: {e}"))?;
            }
            match format.as_deref().unwrap_or("text") {
                "json" => {
                    let mut v = serde_json::to_value(&c).map_err(|e| e.to_string())?;
                    if let (Some(p), Some(o)) = (&press, v.as_object_mut()) {
                        let p = serde_json::to_value(p).map_err(|e| e.to_string())?;
                        o.insert("press".into(), p);
                    }
                    println!(
                        "{}",
                        serde_json::to_string_pretty(&v).map_err(|e| e.to_string())?
                    );
                }
                "markdown" => {
                    if let Some(line) = &press_line {
                        println!("{line}\n");
                    }
                    if let Some(r) = &c.parting_raised {
                        println!("{}\n", mold::parting::raised_note(r));
                    }
                    print!(
                        "{}\n\n{}",
                        c.rating.text,
                        findings::render_markdown(&c.report.findings)
                    );
                    for n in &press_notes {
                        println!("\n{n}");
                    }
                    if !c.hints.is_empty() {
                        println!("\n## {}\n", t("cli.hints.heading"));
                        print!("{}", findings::render_markdown(&c.hints));
                    }
                }
                "report" => print!(
                    "{}",
                    mold::shop::report(&c, &mold::shop::face_numbers(&c)).to_markdown()
                ),
                "text" => {
                    let summary = tf(
                        "cli.summary",
                        &[
                            ("file", &file),
                            ("pull", &c.pull_label),
                            ("height", &format!("{:.2}", c.parting)),
                            ("material", &c.material),
                            ("wall", &mold::shop::wall(&c)),
                            ("n", &c.report.findings.len()),
                        ],
                    );
                    println!("{summary}");
                    if let Some(r) = &c.parting_raised {
                        println!("{}", mold::parting::raised_note(r));
                    }
                    if let Some(line) = &press_line {
                        println!("{line}");
                    }
                    println!("{}", c.rating.text);
                    for f in &c.report.findings {
                        println!("{}", findings::render_text(f));
                    }
                    for n in &press_notes {
                        println!("{n}");
                    }
                    for line in c.silicone.iter().flat_map(|k| &k.lines) {
                        println!("{line}");
                    }
                    if !c.hints.is_empty() {
                        println!("{}", tf("cli.hints", &[("n", &c.hints.len())]));
                        for f in &c.hints {
                            println!("{}", findings::render_text(f));
                        }
                    }
                }
                other => return Err(tf("cli.format.unknown", &[("format", &other)])),
            }
            Ok(())
        }
        Some("stretch") => {
            print!("{}", mold::stretch_cli::run(&args[1..])?);
            Ok(())
        }
        Some("bubbles") => {
            print!("{}", mold::bubbles_cli::run(&args[1..])?);
            Ok(())
        }
        _ => Err(format!(
            "{}{}\n{}\n{}\n{}\n{}",
            t("cli.check.usage"),
            t("cli.make.usage"),
            t("cli.air.usage"),
            t("cli.bubbles.usage"),
            t("cli.render.usage"),
            [
                t("cli.stretch.usage"),
                t("cli.finished.usage"),
                t("cli.shell.usage")
            ]
            .join("\n")
        )),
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
