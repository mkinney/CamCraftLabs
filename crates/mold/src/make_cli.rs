//! `mold make <part> --machine ID --out mold.json [options]` (CamCraftLabs#234).
//! Provenance: our own CLI.

use crate::make::MakeSettings;
use crate::make_script::{part_script, script};
use crate::settings::{Settings, parse_pull};

pub const USAGE: &str = "  mold make <part.step|part.solidcraft|part.sc|part.json> --machine morgan-g100t|tormach|pim-150a
             --out MOLD.json [--part-out PART.json] [--material pp|hdpe|ldpe|ps|abs]
             [--parting MM] [--pull +z] [--shrink PCT] [--add-draft] [--part-body NAME]
             [--format text|json]
      Writes a two-plate injection mold with a flat parting plane as a SolidCraft command
      script: run it with solidcraft-cli run MOLD.json --in <part.step> --out halves.step.
      --part-out writes the part as the cavity takes it (draft and shrinkage only).
      --part-body is the part's body name in SolidCraft (default: the solid's name in a STEP).";

fn write_json(path: &str, v: &serde_json::Value) -> Result<(), String> {
    let body = serde_json::to_string_pretty(v).map_err(|e| e.to_string())?;
    std::fs::write(path, body + "\n").map_err(|e| format!("{path}: {e}"))
}

pub fn run(args: &[String]) -> Result<(), String> {
    let mut s = Settings::default();
    let (mut file, mut machine, mut out, mut part_out, mut body, mut format) =
        (None, None, None, None, None, None);
    let (mut shrink, mut add_draft) = (None, false);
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
            "--material" => {
                let m = val("--material")?;
                crate::material::lookup(&m)?;
                s.material = m.trim().to_ascii_lowercase();
            }
            "--parting" | "--shrink" => {
                let x: f64 = val(a)?
                    .parse()
                    .ok()
                    .filter(|x: &f64| x.is_finite())
                    .ok_or(format!("{a}: a number"))?;
                if a == "--parting" {
                    s.parting = Some(x);
                } else {
                    shrink = Some(x);
                }
            }
            "--add-draft" => add_draft = true,
            f if !f.starts_with("--") && file.is_none() => file = Some(f.to_string()),
            other => return Err(format!("unknown argument {other}\n{USAGE}")),
        }
    }
    let format = format.unwrap_or_else(|| "text".into());
    if format != "text" && format != "json" {
        return Err(format!("unknown format {format}"));
    }
    let file = file.ok_or(USAGE)?;
    let machine = machine.ok_or(format!(
        "--machine is needed: machines.json has no default machine (the owner's choice)\n{USAGE}"
    ))?;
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
            println!(
                "{file}: mold for the {} in {}, shrinkage {:.2} %, block {:.1} x {:.1} x {:.1} mm, parting plane at Z {:.3}, {} cuts, {} finding(s)",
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
