//! `mold check <part> [options]`, `mold make`, `mold render` and `mold mcp`.
//! Provenance: our own CLI.

use mold::render_cli::check_option;
use mold::{Settings, check_file, mcp};
use std::process::ExitCode;

const USAGE: &str = "usage:
  mold check <part.step|part.solidcraft|part.sc|part.json> [--pull +z|-x|..|X,Y,Z] [--parting MM]
             [--material pp|hdpe|ldpe|ps|abs|pom|pa66|pa66-gf|pa6|pa6-gf|pc|tpu]
             [--texture DEPTH_MM[:F1,F2,..]]
             [--side-action +y|-x|..|X,Y,Z ..] [--thread F1[,F2..]:PITCH ..] [--shutoff F1,F2,..]
             [--format text|json|markdown|report]
             [--draft-script FILE]
             [--gate X,Y,Z ...] [--cosmetic F1,F2,..] [--load F1,F2,..] [--snap F1,F2,.. ..]
             [--flow-leader F1,F2,..]
      Checks the part for injection molding along the pull (default +z) with a flat parting
      plane (default: at the lowest point of the part). --draft-script writes the offered draft
      as a SolidCraft command script of solid.draft steps. --side-action (repeatable, or
      +y;-x) names the way a slide leaves the part, across the pull: an undercut that it frees
      is the costed MOLD-SIDE-ACTION, sized as an angle-pin slide, not MOLD-UNDERCUT.
      --shutoff names the shut-off faces of a stepped parting line (where core and cavity
      steel meet across the step): each is checked for its angle to the pull
      (MOLD-DRAFT-SHUTOFF: under 3 deg costly, under 5 deg a note), not for draft.
      --snap (repeatable, or F3,F4;F9,F10) picks a straight snap-fit arm by its faces: MOLD-SNAP
      gives its length, thickness, hook overlap and bending strain against the plastic's limit.
      --thread (repeatable) marks a molded thread by the face of its cylinder and its pitch
      in mm (MOLD-THREAD).
      --flow-leader names the faces of an intended flow leader (a thicker channel from the
      gate), which is left out of the wall variation of MOLD-WALL-VAR.
      --format report prints a short Markdown report to send to a shop (part, settings,
      rating, each finding's faces and fix).
      After the findings come the hints, advice only: a suggested gate (thickest section, off
      the show faces), the weld lines where the fronts of a fill estimate meet (round holes,
      boss cores, between gates) and the last place to fill. --gate (once per gate) fills from
      your gates instead; --cosmetic names show faces, --load hinge, snap or loaded faces.
             [--glass-filled] [--threaded F1,F2,..]
      MOLD-HOLE-EDGE judges the web beside each hole: 1 x the hole diameter, 3 x for a hole
      whose wall --threaded names. It is costly with --glass-filled, a note otherwise.
             [--process gravity-permanent|zamak-gravity|gravity-sand|gravity-plaster --material METAL]
      With --process the part is checked for gravity casting in that metal (the CAST-* rules).
             [--process rotational [--material hdpe|ldpe]]
      Rotational molding of a hollow part (the ROTO-* rules, on the outside skin); mold make
      refuses it.
             [--process rubber [--hardness SHORE_A]]
      Molded rubber (the RUBBER-* rules: knife edge, hole, corner, parting-line edge, undercut
      as a cost with no limit, hardness note); mold make refuses it.
  mold mcp     MCP server on stdin and stdout (tool check_part)
  mold make     see below
  mold render   see below
";

fn run(args: &[String]) -> Result<(), String> {
    match args.first().map(String::as_str) {
        Some("mcp") => mcp::serve(std::io::stdin().lock(), std::io::stdout().lock()),
        Some("make") => mold::make_cli::run(&args[1..]),
        Some("render") => {
            print!("{}", mold::render_cli::run(&args[1..])?);
            Ok(())
        }
        Some("check") => {
            let mut s = Settings::default();
            let (mut file, mut format, mut script) = (None, None, None);
            let (mut process, mut material) = (None, None);
            let mut it = args[1..].iter();
            while let Some(a) = it.next() {
                let mut val =
                    |name: &str| it.next().cloned().ok_or(format!("{name} needs a value"));
                // --material and --process are read here, not in `check_option`: a metal is
                // checked against the process row by `process_and_material` below.
                match a.as_str() {
                    "--material" => {
                        material = Some(val("--material")?);
                        continue;
                    }
                    "--process" => {
                        process = Some(val("--process")?);
                        continue;
                    }
                    _ => {}
                }
                if check_option(a, &mut it, &mut s)? {
                    continue;
                }
                let mut val =
                    |name: &str| it.next().cloned().ok_or(format!("{name} needs a value"));
                match a.as_str() {
                    "--format" => format = Some(val("--format")?),
                    "--draft-script" => script = Some(val("--draft-script")?),
                    f if !f.starts_with("--") && file.is_none() => file = Some(f.to_string()),
                    other => return Err(format!("unknown argument {other}\n{USAGE}")),
                }
            }
            let (p, m) =
                mold::settings::process_and_material(process.as_deref(), material.as_deref())?;
            s.process = p;
            s.material = m;
            let file = file.ok_or(USAGE)?;
            let c = check_file(&file, &s)?;
            if let Some(path) = script {
                let body = match &c.draft_script {
                    Some(v) => serde_json::to_string_pretty(v).map_err(|e| e.to_string())?,
                    None => {
                        return Err("no draft finding, so there is no draft script to write".into());
                    }
                };
                std::fs::write(&path, body + "\n").map_err(|e| format!("{path}: {e}"))?;
            }
            match format.as_deref().unwrap_or("text") {
                "json" => println!(
                    "{}",
                    serde_json::to_string_pretty(&c).map_err(|e| e.to_string())?
                ),
                "markdown" => {
                    print!(
                        "{}\n\n{}",
                        c.rating.text,
                        findings::render_markdown(&c.report.findings)
                    );
                    if !c.hints.is_empty() {
                        println!("\n## Hints (advice only, from a fill estimate)\n");
                        print!("{}", findings::render_markdown(&c.hints));
                    }
                }
                "report" => print!(
                    "{}",
                    mold::shop::report(&c, &mold::shop::face_numbers(&c)).to_markdown()
                ),
                "text" => {
                    let wall = c
                        .nominal_wall
                        .map(|t| format!("{t:.2} mm"))
                        .unwrap_or_else(|| "not measured".into());
                    println!(
                        "{file}: pull {}, parting plane at {:.2} mm, material {}, nominal wall {wall}, {} finding(s)",
                        c.pull_label,
                        c.parting,
                        c.material,
                        c.report.findings.len()
                    );
                    println!("{}", c.rating.text);
                    for f in &c.report.findings {
                        println!("{}", findings::render_text(f));
                    }
                    if !c.hints.is_empty() {
                        println!(
                            "{} hint(s), advice only, from a fill estimate (not a flow simulation):",
                            c.hints.len()
                        );
                        for f in &c.hints {
                            println!("{}", findings::render_text(f));
                        }
                    }
                }
                other => return Err(format!("unknown format {other}")),
            }
            Ok(())
        }
        _ => Err(format!(
            "{USAGE}{}\n{}",
            mold::make_cli::USAGE,
            mold::render_cli::USAGE
        )),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("mold: {e}");
            ExitCode::from(2)
        }
    }
}
