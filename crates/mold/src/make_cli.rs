//! `mold make <part> --machine ID --out mold.json [options]` (CamCraftLabs#234), and
//! `mold make <part> --process gravity-permanent|zamak-gravity --material METAL ...`
//! (CamCraftLabs#235). Provenance: our own CLI.

use crate::make::MakeSettings;
use crate::make_script::{part_script, script};
use crate::settings::{Settings, parse_pull, process_and_material};

pub const USAGE: &str = "  mold make <part.step|part.solidcraft|part.sc|part.json> --machine morgan-g100t|tormach|pim-150a
             --out MOLD.json [--part-out PART.json] [--material pp|hdpe|ldpe|ps|abs]
             [--parting MM] [--pull +z] [--shrink PCT] [--add-draft] [--part-body NAME]
             [--format text|json]
      Writes a two-plate injection mold with a flat parting plane as a SolidCraft command
      script: run it with solidcraft-cli run MOLD.json --in <part.step> --out halves.step.
      --part-out writes the part as the cavity takes it (draft and shrinkage only).
      --part-body is the part's body name in SolidCraft (default: the solid's name in a STEP).
  mold make <part> --process gravity-permanent|zamak-gravity --material METAL --out MOLD.json
             [--crucible no-20 | --crucible-cm3 N] [the options above but --machine]
      Writes a permanent mold for gravity pouring: basin, tapered sprue, well, runner, ingates,
      runner extensions, risers and vents sized by the CAST-* rules and the metal's shrinkage,
      and checks the melt against the crucible (CAST-MELT).";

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
    let (mut process, mut material, mut crucible, mut crucible_cm3) = (None, None, None, None);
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
            "--process" => process = Some(val("--process")?),
            "--crucible" => crucible = Some(val("--crucible")?),
            "--crucible-cm3" => crucible_cm3 = Some(number(a, &val(a)?)?),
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
    let (p, m) = process_and_material(process.as_deref(), material.as_deref())?;
    let casting = p != "injection";
    s.process = p;
    s.material = m;
    let file = file.ok_or(USAGE)?;
    let machine = match (casting, machine) {
        (false, Some(m)) => m,
        (false, None) => {
            return Err(format!(
                "--machine is needed: machines.json has no default machine (the owner's choice)\n{USAGE}"
            ));
        }
        (true, Some(_)) => {
            return Err("--machine is for an injection mold, not a gravity mold".into());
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
        machine,
        crucible,
        crucible_cm3,
        add_draft,
        shrink_pct: shrink,
        part_body,
    };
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
        "text" => {
            let p = &made.plan;
            let size = |k: usize| p.block_max[k] - p.block_min[k];
            let what = if p.machine.is_empty() {
                format!("{} casting", p.process)
            } else {
                format!("the {}", p.machine)
            };
            println!(
                "{file}: mold for {what} in {}, shrinkage {:.2} %, block {:.1} x {:.1} x {:.1} mm, parting plane at Z {:.3}, {} cuts, {} finding(s)",
                p.material,
                p.shrink_pct,
                size(0),
                size(1),
                size(2),
                p.parting,
                p.cuts.len(),
                made.report.findings.len()
            );
            println!(
                "script: {out}; run: solidcraft-cli run {out} --in <part.step> --out halves.step"
            );
            for n in &p.notes {
                println!("note: {n}");
            }
            for f in &made.report.findings {
                println!("{}", findings::render_text(f));
            }
        }
        other => return Err(format!("unknown format {other}")),
    }
    Ok(())
}
