//! `mold make <part> --machine ID --out mold.json [options]` (CamCraftLabs#234), with
//! `--process epoxy-tooling` (the same mold cast in epoxy) and `--process resin-silicone|
//! pewter-silicone` (a silicone mold) of CamCraftLabs#236, and `mold make <part> --process
//! gravity-permanent|zamak-gravity --material METAL ...` (CamCraftLabs#235), and `--cavities 2|4`
//! (CamCraftLabs#579).
//! Provenance: our own CLI.

use crate::catalog::{f1, f2, t, tr};
use crate::gate_place::GateChoice;
use crate::make::MakeSettings;
use crate::make_gate::GateKind;
use crate::make_script::{part_script, script};
use crate::render_cli::{needs_value, unknown_argument};
use crate::settings::{Settings, parse_pull, process_and_material, process_id};

/// The text `id` with the usage of `mold make` after it.
fn with_usage(id: &'static str) -> String {
    format!("{}\n{}", t(id), t("cli.make.usage"))
}

fn f3(x: f64) -> String {
    format!("{x:.3}")
}

fn write_json(path: &str, v: &serde_json::Value) -> Result<(), String> {
    let body = serde_json::to_string_pretty(v).map_err(|e| e.to_string())?;
    std::fs::write(path, body + "\n").map_err(|e| format!("{path}: {e}"))
}

/// Reads face ids as `F1,F3` or `1,3`.
fn faces(text: &str) -> Result<Vec<usize>, String> {
    text.split(',')
        .map(|x| x.trim().trim_start_matches(['F', 'f']).parse::<usize>())
        .collect::<Result<_, _>>()
        .map_err(|_| tr!("cli.make.cosmetic", text = text))
}

fn number(a: &str, v: &str) -> Result<f64, String> {
    v.parse()
        .ok()
        .filter(|x: &f64| x.is_finite())
        .ok_or_else(|| tr!("cli.make.number", option = a))
}

pub fn run(args: &[String]) -> Result<(), String> {
    let mut s = Settings::default();
    let (mut file, mut machine, mut out, mut part_out, mut body, mut format) =
        (None, None, None, None, None, None);
    let (mut shrink, mut add_draft, mut open_mold) = (None, false, false);
    let (mut process, mut material, mut mold_material) = (None, None, None);
    let (mut crucible, mut crucible_cm3, mut gate) = (None, None, None);
    let (mut gate_at, mut cosmetic_faces) = (None, Vec::new());
    let (mut runner, mut runner_half) = (None, None);
    let mut cavities = 1;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut val = |name: &str| it.next().cloned().ok_or_else(|| needs_value(name));
        match a.as_str() {
            "--machine" => machine = Some(val("--machine")?),
            "--out" => out = Some(val("--out")?),
            "--part-out" => part_out = Some(val("--part-out")?),
            "--part-body" => body = Some(val("--part-body")?),
            "--format" => format = Some(val("--format")?),
            "--pull" => s.pull = parse_pull(&val("--pull")?)?,
            "--material" => material = Some(val("--material")?),
            "--process" => process = Some(process_id(&val("--process")?)?),
            "--mold-material" => mold_material = Some(val("--mold-material")?),
            "--crucible" => crucible = Some(val("--crucible")?),
            "--crucible-cm3" => crucible_cm3 = Some(number(a, &val(a)?)?),
            "--parting" => s.parting = Some(number(a, &val(a)?)?),
            "--shrink" => shrink = Some(number(a, &val(a)?)?),
            "--add-draft" => add_draft = true,
            "--open-mold" => open_mold = true,
            "--gate" => gate = Some(GateKind::parse(&val(a)?).map_err(|e| format!("--{e}"))?),
            "--gate-at" => gate_at = Some(GateChoice::parse(&val(a)?)?),
            "--cosmetic" => cosmetic_faces = faces(&val(a)?)?,
            "--measured-ratio" => s.measured_ratio = Some(number(a, &val(a)?)?),
            "--runner" => runner = Some(val("--runner")?),
            "--runner-half" => runner_half = Some(val("--runner-half")?),
            "--cavities" => {
                cavities = val(a)?
                    .trim()
                    .parse()
                    .map_err(|_| t("cli.make.cavities").to_string())?
            }
            f if !f.starts_with("--") && file.is_none() => file = Some(f.to_string()),
            other => return Err(unknown_argument(other, "cli.make.usage")),
        }
    }
    let format = format.unwrap_or_else(|| "text".into());
    if format != "text" && format != "json" {
        return Err(tr!("cli.format.unknown", format = format));
    }
    let process = process.unwrap_or_else(|| "injection".into());
    crate::rotational::refuse_make(&process)?;
    crate::rubber::refuse_make(&process)?;
    crate::make_cavities::valid(cavities, &process)
        .map_err(|e| tr!("cli.make.cavities.error", error = e))?;
    let silicone = crate::silicone::is_silicone(&process);
    if open_mold && !silicone {
        return Err(t("cli.make.open_mold.process").into());
    }
    // A gravity casting process (CamCraftLabs#235): the part check runs its CAST-* rules.
    let gravity = crate::cast::is_casting(&process);
    if !silicone && !gravity && process != "injection" && process != crate::epoxy::PROCESS {
        let [gravity, zamak] = crate::cast::MAKE;
        return Err(tr!(
            "cli.make.process",
            process = process,
            silicone = crate::silicone::PROCESSES.join(", "),
            gravity = gravity,
            zamak = zamak
        ));
    }
    if !gravity && (crucible.is_some() || crucible_cm3.is_some()) {
        return Err(t("cli.make.crucible").into());
    }
    if (silicone || gravity) && gate.is_some() {
        return Err(t("cli.make.gate").into());
    }
    if (silicone || gravity) && (runner.is_some() || runner_half.is_some()) {
        return Err(t("cli.make.runner").into());
    }
    if s.measured_ratio.is_some() && process != "injection" {
        return Err(t("cli.make.measured").into());
    }
    let run = crate::make_runner_shape::Runner::parse(runner.as_deref(), runner_half.as_deref())?;
    if gravity && mold_material.is_some() {
        return Err(t("cli.make.mold_material").into());
    }
    s.material = match (silicone, material) {
        // A silicone mold takes a casting resin or a metal; empty: the process's first.
        (true, m) => m.unwrap_or_default(),
        (false, m) => {
            // An epoxy tool's part is checked as for injection; a gravity process takes a metal.
            let checked = if gravity {
                process.as_str()
            } else {
                "injection"
            };
            let (p, id) = process_and_material(Some(checked), m.as_deref())?;
            s.process = p;
            id
        }
    };
    let file = file.ok_or(t("cli.make.usage"))?;
    let machine = match (silicone || gravity, machine) {
        (false, Some(m)) => m,
        (false, None) => return Err(with_usage("cli.make.no_machine")),
        (true, Some(_)) if gravity => return Err(t("cli.make.machine.gravity").into()),
        (true, Some(_)) => return Err(t("cli.make.machine.silicone").into()),
        (true, None) => String::new(),
    };
    let out = out.ok_or_else(|| with_usage("cli.make.no_out"))?;
    let lower = file.to_ascii_lowercase();
    let part_body = match body {
        Some(b) if !b.trim().is_empty() => b,
        Some(_) => return Err(t("cli.make.part_body").into()),
        None if lower.ends_with(".step") || lower.ends_with(".stp") => {
            let text = std::fs::read_to_string(&file).map_err(|e| format!("{file}: {e}"))?;
            crate::step_body_name(&text).ok_or_else(|| tr!("cli.make.no_solid", file = file))?
        }
        None => return Err(t("cli.make.no_body").into()),
    };
    let ms = MakeSettings {
        check: s,
        process,
        mold_material,
        machine,
        crucible,
        crucible_cm3,
        add_draft,
        shrink_pct: shrink,
        part_body,
        gate_at,
        cosmetic_faces,
        gate: gate.unwrap_or_default(),
        cavities,
        open_mold,
    };
    if (silicone || gravity) && (ms.gate_at.is_some() || !ms.cosmetic_faces.is_empty()) {
        return Err(t("cli.make.gate_at").into());
    }
    if silicone {
        return run_silicone(&file, &ms, &out, part_out.as_deref(), &format);
    }
    let made = crate::make_file_with(&file, &ms, &run)?;
    let draft = match (add_draft, &made.check.draft_script) {
        (true, Some(d)) => Some(d),
        (true, None) => return Err(t("cli.make.no_draft").into()),
        (false, _) => None,
    };
    write_json(&out, &script(&made.plan, draft))?;
    if let Some(po) = &part_out {
        write_json(po, &part_script(&made.plan, draft))?;
    }
    match format.as_str() {
        "json" => println!(
            "{}",
            serde_json::to_string_pretty(&made).map_err(|e| e.to_string())?
        ),
        _ => {
            let p = &made.plan;
            let size = |k: usize| p.block_max[k] - p.block_min[k];
            let (material, machine) = (&p.material, &p.machine);
            let mold = match &p.mold_material {
                _ if machine.is_empty() => tr!(
                    "cli.make.mold.gravity",
                    process = p.process,
                    material = material
                ),
                Some(epoxy) => tr!(
                    "cli.make.mold.epoxy",
                    machine = machine,
                    material = material,
                    epoxy = epoxy
                ),
                None => tr!("cli.make.mold", machine = machine, material = material),
            };
            println!(
                "{}",
                tr!(
                    "cli.make.summary",
                    file = file,
                    mold = mold,
                    percent = f2(p.shrink_pct),
                    x = f1(size(0)),
                    y = f1(size(1)),
                    z = f1(size(2)),
                    height = f3(p.parting),
                    cuts = p.cuts.len(),
                    n = made.report.findings.len()
                )
            );
            if let Some(three) = &p.three_plate {
                println!(
                    "{}",
                    tr!(
                        "cli.make.three_plates",
                        sprue = f1(three.sprue_plate_mm),
                        floating = f1(three.floating_plate_mm),
                        moving = f1(three.moving_plate_mm),
                        parting_stroke = f1(three.parting_stroke_mm),
                        height = f3(three.runner_plane),
                        runner_stroke = f1(three.runner_stroke_mm)
                    )
                );
            }
            if let Some(l) = &p.layout {
                let flow = l.flow_mm.iter().map(|f| format!("{f:.1}"));
                let runner = l.runner_mm.iter().map(|d| format!("{d:.2}"));
                println!(
                    "{}",
                    tr!(
                        "cli.make.layout",
                        n = l.cavities,
                        kind = l.kind,
                        x = f1(l.sprue[0]),
                        y = f1(l.sprue[1]),
                        runner = runner.collect::<Vec<_>>().join(" / "),
                        flow = flow.collect::<Vec<_>>().join(" / ")
                    )
                );
            }
            print_tail(&out, &p.notes, &made.report);
        }
    }
    Ok(())
}

fn print_tail(out: &str, notes: &[String], report: &findings::Report) {
    println!("{}", tr!("cli.make.script", out = out));
    for n in notes {
        println!("{}", tr!("cli.make.note", note = n));
    }
    for f in &report.findings {
        println!("{}", findings::render_text(f));
    }
}

fn run_silicone(
    file: &str,
    ms: &MakeSettings,
    out: &str,
    part_out: Option<&str>,
    format: &str,
) -> Result<(), String> {
    let made = crate::make_silicone_file(file, ms)?;
    write_json(out, &crate::silicone_script::script(&made.plan))?;
    if let Some(po) = part_out {
        write_json(po, &crate::silicone_script::part_script(&made.plan))?;
    }
    if format == "json" {
        println!(
            "{}",
            serde_json::to_string_pretty(&made).map_err(|e| e.to_string())?
        );
        return Ok(());
    }
    let p = &made.plan;
    let size = |k: usize| p.block_max[k] - p.block_min[k];
    if p.open_mold {
        println!(
            "{}",
            tr!(
                "cli.make.summary.silicone.open",
                file = file,
                process = p.process,
                material = p.material,
                silicone = p.mold_material,
                percent = f2(p.shrink_pct),
                d = f1(2.0 * p.block_radius.unwrap_or(0.0)),
                h = f1(size(2)),
                z = f3(p.parting),
                n = made.report.findings.len()
            )
        );
    } else {
        println!(
            "{}",
            tr!(
                "cli.make.summary.silicone",
                file = file,
                process = p.process,
                material = p.material,
                silicone = p.mold_material,
                percent = f2(p.shrink_pct),
                x = f1(size(0)),
                y = f1(size(1)),
                z = f1(size(2)),
                height = f3(p.parting),
                keys = p.keys.len(),
                cuts = p.cuts.len(),
                n = made.report.findings.len()
            )
        );
    }
    print_tail(out, &p.notes, &made.report);
    Ok(())
}
