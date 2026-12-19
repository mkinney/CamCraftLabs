//! `mold make <part> --machine ID --out mold.json [options]` (CamCraftLabs#234), with
//! `--process epoxy-tooling` (the same mold cast in epoxy) and `--process resin-silicone|
//! pewter-silicone` (a silicone mold) of CamCraftLabs#236, and `mold make <part> --process
//! gravity-permanent|zamak-gravity --material METAL ...` (CamCraftLabs#235), and `--cavities 2|4`
//! (CamCraftLabs#579).
//! Provenance: our own CLI.

use crate::gate_place::GateChoice;
use crate::make::MakeSettings;
use crate::make_gate::GateKind;
use crate::make_script::{part_script, script};
use crate::settings::{Settings, parse_pull, process_and_material};

pub const USAGE: &str = "  mold make <part.step|part.solidcraft|part.sc|part.json> --machine morgan-g100t|tormach|pim-150a
             --out MOLD.json [--part-out PART.json] [--material pp|hdpe|ldpe|ps|abs]
             [--parting MM] [--pull +z] [--shrink PCT] [--add-draft] [--part-body NAME]
             [--process injection|epoxy-tooling] [--mold-material EPOXY] [--format text|json]
             [--gate edge|fan|tab|tunnel|pin] [--gate-at -x|+x|-y|+y|X,Y] [--cosmetic F1,F2]
             [--cavities 1|2|4] [--runner full-round|trapezoid|half-round]
             [--runner-half fixed|moving]
      Writes a two-plate injection mold with a flat parting plane as a SolidCraft command
      script: run it with solidcraft-cli run MOLD.json --in <part.step> --out halves.step.
      The gate goes where the part says: into the thickest wall at the parting line, at an
      end of the long axis, with the shortest flow path, never on a face named by --cosmetic;
      --gate-at puts it on a side or at a point of the outline. The plan says where and why.
      --runner trapezoid|half-round cuts the runner in one half only (--runner-half: fixed is
      the sprue side, moving the ejector side), sized for the flow of the full-round runner.
      --cavities 2 lays two cavities in line, 4 as an H, on a runner with the same length to
      each gate and the sprue in the middle (default 1); a layout whose shot, clamp or block
      does not fit the machine is refused.
      --part-out writes the part as the cavity takes it (draft and shrinkage only).
      --part-body is the part's body name in SolidCraft (default: the solid's name in a STEP).
      --process epoxy-tooling casts the mold in an epoxy (sika-ec415 by default, or
      --mold-material sika-ec433|sika-ec439|epoxacast655): the cavity takes the plastic's and
      the epoxy's cure shrinkage, and the epoxy's limits are findings (EPOXY-LIMITS).
      --gate picks the gate (CamCraftLabs#577): edge (the default), fan, tab or tunnel (submarine),
      each sized by its rule (MOLD-GATE, MOLD-GATE-FAN, -TAB, -TUNNEL), or pin (pinpoint):
      a three-plate mold (CamCraftLabs#608) with the runner between a sprue plate and a
      floating plate and a pin gate under each cavity (MOLD-GATE-PIN); --gate-at X,Y places
      it. The plan says how far each plane must open.
  mold make <part> --process resin-silicone|pewter-silicone --out MOLD.json
             [--material smooth-cast-300|pewter-low-melt|METAL] [--mold-material SILICONE]
             [--part-out PART.json] [--parting MM] [--shrink PCT] [--part-body NAME] [--format ...]
      Writes a silicone mold: a block with a 1/2 in wall (RESIN-BOX), split at the parting
      plane, keys, a pour spout down to a gate on the parting plane, and vents at the high points.
      A metal goes into silicone only below the silicone's rating: Zamak is refused.
  mold make <part> --process gravity-permanent|zamak-gravity --material METAL --out MOLD.json
             [--crucible no-20 | --crucible-cm3 N] [the injection options but --machine]
      Writes a permanent mold for gravity pouring: basin, tapered sprue, well, runner, ingates,
      runner extensions, risers and vents sized by the CAST-* rules and the metal's shrinkage,
      and checks the melt against the crucible (CAST-MELT).";

fn write_json(path: &str, v: &serde_json::Value) -> Result<(), String> {
    let body = serde_json::to_string_pretty(v).map_err(|e| e.to_string())?;
    std::fs::write(path, body + "\n").map_err(|e| format!("{path}: {e}"))
}

/// Reads face ids as `F1,F3` or `1,3`.
fn faces(text: &str) -> Result<Vec<usize>, String> {
    text.split(',')
        .map(|x| x.trim().trim_start_matches(['F', 'f']).parse::<usize>())
        .collect::<Result<_, _>>()
        .map_err(|_| format!("--cosmetic '{text}': faces are numbers, as F3,F7 or 3,7"))
}

fn number(a: &str, v: &str) -> Result<f64, String> {
    v.parse()
        .ok()
        .filter(|x: &f64| x.is_finite())
        .ok_or(format!("{a}: a number"))
}

pub fn run(args: &[String]) -> Result<(), String> {
    let mut s = Settings::default();
    let (mut file, mut machine, mut out, mut part_out, mut body, mut format) =
        (None, None, None, None, None, None);
    let (mut shrink, mut add_draft) = (None, false);
    let (mut process, mut material, mut mold_material) = (None, None, None);
    let (mut crucible, mut crucible_cm3, mut gate) = (None, None, None);
    let (mut gate_at, mut cosmetic_faces) = (None, Vec::new());
    let (mut runner, mut runner_half) = (None, None);
    let mut cavities = 1;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut val = |name: &str| it.next().cloned().ok_or(format!("{name} needs a value"));
        match a.as_str() {
            "--machine" => machine = Some(val("--machine")?),
            "--out" => out = Some(val("--out")?),
            "--part-out" => part_out = Some(val("--part-out")?),
            "--part-body" => body = Some(val("--part-body")?),
            "--format" => format = Some(val("--format")?),
            "--pull" => s.pull = parse_pull(&val("--pull")?)?,
            "--material" => material = Some(val("--material")?),
            "--process" => process = Some(val("--process")?.trim().to_ascii_lowercase()),
            "--mold-material" => mold_material = Some(val("--mold-material")?),
            "--crucible" => crucible = Some(val("--crucible")?),
            "--crucible-cm3" => crucible_cm3 = Some(number(a, &val(a)?)?),
            "--parting" => s.parting = Some(number(a, &val(a)?)?),
            "--shrink" => shrink = Some(number(a, &val(a)?)?),
            "--add-draft" => add_draft = true,
            "--gate" => gate = Some(GateKind::parse(&val(a)?).map_err(|e| format!("--{e}"))?),
            "--gate-at" => gate_at = Some(GateChoice::parse(&val(a)?)?),
            "--cosmetic" => cosmetic_faces = faces(&val(a)?)?,
            "--runner" => runner = Some(val("--runner")?),
            "--runner-half" => runner_half = Some(val("--runner-half")?),
            "--cavities" => {
                cavities = val(a)?
                    .trim()
                    .parse()
                    .map_err(|_| "--cavities: 1, 2 or 4".to_string())?
            }
            f if !f.starts_with("--") && file.is_none() => file = Some(f.to_string()),
            other => return Err(format!("unknown argument {other}\n{USAGE}")),
        }
    }
    let format = format.unwrap_or_else(|| "text".into());
    if format != "text" && format != "json" {
        return Err(format!("unknown format {format}"));
    }
    let process = process.unwrap_or_else(|| "injection".into());
    crate::rotational::refuse_make(&process)?;
    crate::rubber::refuse_make(&process)?;
    crate::make_cavities::valid(cavities, &process).map_err(|e| format!("--cavities: {e}"))?;
    let silicone = crate::silicone::is_silicone(&process);
    // A gravity casting process (CamCraftLabs#235): the part check runs its CAST-* rules.
    let gravity = crate::cast::is_casting(&process);
    if !silicone && !gravity && process != "injection" && process != crate::epoxy::PROCESS {
        return Err(format!(
            "--process {process}: use injection, epoxy-tooling, {}, {}",
            crate::silicone::PROCESSES.join(", "),
            crate::cast::MAKE.join(" or ")
        ));
    }
    if !gravity && (crucible.is_some() || crucible_cm3.is_some()) {
        return Err("--crucible and --crucible-cm3 are for a gravity mold (--process)".into());
    }
    if (silicone || gravity) && gate.is_some() {
        return Err("--gate is for an injection mold (injection or epoxy-tooling)".into());
    }
    if (silicone || gravity) && (runner.is_some() || runner_half.is_some()) {
        return Err("--runner and --runner-half are for an injection mold".into());
    }
    let run = crate::make_runner_shape::Runner::parse(runner.as_deref(), runner_half.as_deref())?;
    if gravity && mold_material.is_some() {
        return Err("--mold-material is for an epoxy or silicone mold, not a gravity mold".into());
    }
    s.material = match (silicone, material) {
        // A silicone mold takes a casting resin or a metal; empty: the process's first.
        (true, m) => m.unwrap_or_default().trim().to_ascii_lowercase(),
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
    let file = file.ok_or(USAGE)?;
    let machine = match (silicone || gravity, machine) {
        (false, Some(m)) => m,
        (false, None) => {
            return Err(format!(
                "--machine is needed: machines.json has no default machine (the owner's choice)\n{USAGE}"
            ));
        }
        (true, Some(_)) => {
            let kind = if gravity { "gravity" } else { "silicone" };
            return Err(format!(
                "--machine is for an injection mold, not a {kind} mold"
            ));
        }
        (true, None) => String::new(),
    };
    let out = out.ok_or(format!("--out MOLD.json is needed\n{USAGE}"))?;
    let lower = file.to_ascii_lowercase();
    let part_body = match body {
        Some(b) if !b.trim().is_empty() => b,
        Some(_) => return Err("--part-body: a name".into()),
        None if lower.ends_with(".step") || lower.ends_with(".stp") => {
            let text = std::fs::read_to_string(&file).map_err(|e| format!("{file}: {e}"))?;
            crate::step_body_name(&text)
                .ok_or(format!("{file}: no named solid; give --part-body"))?
        }
        None => return Err("--part-body NAME is needed for a part that is not a STEP file".into()),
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
    };
    if (silicone || gravity) && (ms.gate_at.is_some() || !ms.cosmetic_faces.is_empty()) {
        return Err("--gate-at and --cosmetic are for an injection or epoxy mold".into());
    }
    if silicone {
        return run_silicone(&file, &ms, &out, part_out.as_deref(), &format);
    }
    let made = crate::make_file_with(&file, &ms, &run)?;
    let draft = match (add_draft, &made.check.draft_script) {
        (true, Some(d)) => Some(d),
        (true, None) => return Err("--add-draft: the part check offers no draft".into()),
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
            let what = if p.machine.is_empty() {
                format!("{} casting", p.process)
            } else {
                format!("the {}", p.machine)
            };
            let cast = p
                .mold_material
                .as_ref()
                .map_or(String::new(), |e| format!(", cast in {e}"));
            println!(
                "{file}: mold for {what} in {}{cast}, shrinkage {:.2} %, block {:.1} x {:.1} x {:.1} mm, parting plane at Z {:.3}, {} cuts, {} finding(s)",
                p.material,
                p.shrink_pct,
                size(0),
                size(1),
                size(2),
                p.parting,
                p.cuts.len(),
                made.report.findings.len()
            );
            if let Some(t) = &p.three_plate {
                println!(
                    "three plates: sprue plate {:.1}, floating plate {:.1}, moving half {:.1} mm; open the parting plane {:.1} mm, then the runner plane (Z {:.3}) {:.1} mm",
                    t.sprue_plate_mm,
                    t.floating_plate_mm,
                    t.moving_plate_mm,
                    t.parting_stroke_mm,
                    t.runner_plane,
                    t.runner_stroke_mm
                );
            }
            if let Some(l) = &p.layout {
                let flow = l.flow_mm.iter().map(|f| format!("{f:.1}"));
                let runner = l.runner_mm.iter().map(|d| format!("{d:.2}"));
                println!(
                    "cavities: {} ({}), sprue at ({:.1}, {:.1}), runner {} mm, flow to each gate {} mm",
                    l.cavities,
                    l.kind,
                    l.sprue[0],
                    l.sprue[1],
                    runner.collect::<Vec<_>>().join(" / "),
                    flow.collect::<Vec<_>>().join(" / ")
                );
            }
            print_tail(&out, &p.notes, &made.report);
        }
    }
    Ok(())
}

fn print_tail(out: &str, notes: &[String], report: &findings::Report) {
    println!("script: {out}; run: solidcraft-cli run {out} --in <part.step> --out halves.step");
    for n in notes {
        println!("note: {n}");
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
    println!(
        "{file}: {} mold for {} in {}, shrinkage {:.2} %, silicone block {:.1} x {:.1} x {:.1} mm, parting plane at Z {:.3}, {} keys, {} cuts, {} finding(s)",
        p.process,
        p.material,
        p.mold_material,
        p.shrink_pct,
        size(0),
        size(1),
        size(2),
        p.parting,
        p.keys.len(),
        p.cuts.len(),
        made.report.findings.len()
    );
    print_tail(out, &p.notes, &made.report);
    Ok(())
}
