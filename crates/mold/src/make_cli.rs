//! `mold make <part> --machine ID --out mold.json [options]` (CamCraftLabs#234), with
//! `--process epoxy-tooling` (the same mold cast in epoxy) and `--process resin-silicone|
//! pewter-silicone` (a silicone mold) of CamCraftLabs#236. Provenance: our own CLI.

use crate::make::MakeSettings;
use crate::make_script::{part_script, script};
use crate::settings::{Settings, parse_pull};

pub const USAGE: &str = "  mold make <part.step|part.solidcraft|part.sc|part.json> --machine morgan-g100t|tormach|pim-150a
             --out MOLD.json [--part-out PART.json] [--material pp|hdpe|ldpe|ps|abs]
             [--parting MM] [--pull +z] [--shrink PCT] [--add-draft] [--part-body NAME]
             [--process injection|epoxy-tooling] [--mold-material EPOXY] [--format text|json]
      Writes a two-plate injection mold with a flat parting plane as a SolidCraft command
      script: run it with solidcraft-cli run MOLD.json --in <part.step> --out halves.step.
      --part-out writes the part as the cavity takes it (draft and shrinkage only).
      --part-body is the part's body name in SolidCraft (default: the solid's name in a STEP).
      --process epoxy-tooling casts the mold in an epoxy (sika-ec415 by default, or
      --mold-material sika-ec433|sika-ec439|epoxacast655): the cavity takes the plastic's and
      the epoxy's cure shrinkage, and the epoxy's limits are findings (EPOXY-LIMITS).
  mold make <part> --process resin-silicone|pewter-silicone --out MOLD.json
             [--material smooth-cast-300|pewter-low-melt|METAL] [--mold-material SILICONE]
             [--part-out PART.json] [--parting MM] [--shrink PCT] [--part-body NAME] [--format ...]
      Writes a silicone mold: a block with a 1/2 in wall (RESIN-BOX), split at the parting
      plane, keys, a pour spout down to a gate on the parting plane, and vents at the high points.
      A metal goes into silicone only below the silicone's rating: Zamak is refused.";

fn write_json(path: &str, v: &serde_json::Value) -> Result<(), String> {
    let body = serde_json::to_string_pretty(v).map_err(|e| e.to_string())?;
    std::fs::write(path, body + "\n").map_err(|e| format!("{path}: {e}"))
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
            "--parting" => s.parting = Some(number(a, &val(a)?)?),
            "--shrink" => shrink = Some(number(a, &val(a)?)?),
            "--add-draft" => add_draft = true,
            f if !f.starts_with("--") && file.is_none() => file = Some(f.to_string()),
            other => return Err(format!("unknown argument {other}\n{USAGE}")),
        }
    }
    let format = format.unwrap_or_else(|| "text".into());
    if format != "text" && format != "json" {
        return Err(format!("unknown format {format}"));
    }
    let process = process.unwrap_or_else(|| "injection".into());
    let silicone = crate::silicone::is_silicone(&process);
    if !silicone && process != "injection" && process != crate::epoxy::PROCESS {
        return Err(format!(
            "--process {process}: use injection, epoxy-tooling, {}",
            crate::silicone::PROCESSES.join(" or ")
        ));
    }
    s.material = match (silicone, material) {
        // A silicone mold takes a casting resin or a metal; empty: the process's first.
        (true, m) => m.unwrap_or_default().trim().to_ascii_lowercase(),
        (false, m) => {
            let (id, _) =
                crate::material::lookup(m.as_deref().unwrap_or(crate::material::DEFAULT))?;
            id
        }
    };
    let file = file.ok_or(USAGE)?;
    let machine = match (silicone, machine) {
        (false, Some(m)) => m,
        (false, None) => {
            return Err(format!(
                "--machine is needed: machines.json has no default machine (the owner's choice)\n{USAGE}"
            ));
        }
        (true, Some(_)) => {
            return Err("--machine is for an injection mold, not a silicone mold".into());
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
        add_draft,
        shrink_pct: shrink,
        part_body,
    };
    if silicone {
        return run_silicone(&file, &ms, &out, part_out.as_deref(), &format);
    }
    let made = crate::make_file(&file, &ms)?;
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
            let cast = p
                .mold_material
                .as_ref()
                .map_or(String::new(), |e| format!(", cast in {e}"));
            println!(
                "{file}: mold for the {} in {}{cast}, shrinkage {:.2} %, block {:.1} x {:.1} x {:.1} mm, parting plane at Z {:.3}, {} cuts, {} finding(s)",
                p.machine,
                p.material,
                p.shrink_pct,
                size(0),
                size(1),
                size(2),
                p.parting,
                p.cuts.len(),
                made.report.findings.len()
            );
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
