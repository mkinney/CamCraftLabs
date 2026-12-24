//! `mold air <part> [options]` (CamCraftLabs#961): the air that a silicone mold traps.
//! Provenance: our own CLI.

use crate::air::{Air, AirSettings, Pour, air, volume_text};
use crate::catalog::{f2, t, tr};
use crate::hit::p3;
use crate::render_cli::{needs_value, unknown_argument};
use crate::rules;
use crate::settings::{label, parse_pull};

/// Runs `mold air` and gives what it prints.
pub fn run(args: &[String]) -> Result<String, String> {
    let mut s = AirSettings::default();
    let (mut file, mut format) = (None, None);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut val = |name: &str| it.next().cloned().ok_or_else(|| needs_value(name));
        match a.as_str() {
            "--silicone-up" => s.silicone_up = parse_pull(&val(a)?)?,
            "--fill-up" => s.fill_up = Some(parse_pull(&val(a)?)?),
            "--pressure" => {
                let bar = val(a)?.trim().parse().ok();
                let bar = bar.filter(|x: &f64| x.is_finite() && *x >= 0.0);
                s.pressure_bar = Some(bar.ok_or(t("cli.air.pressure"))?);
            }
            "--format" => format = Some(val(a)?),
            f if !f.starts_with("--") && file.is_none() => file = Some(f.to_string()),
            other => return Err(unknown_argument(other, "cli.air.usage")),
        }
    }
    let format = format.unwrap_or_else(|| "text".into());
    if format != "text" && format != "json" {
        return Err(tr!("cli.format.unknown", format = format));
    }
    let file = file.ok_or(t("cli.air.usage"))?;
    let brep = machinability::reader::load(&file)?;
    let mut a = air(&rules::rules()?, &brep, &s)?;
    for f in &mut a.report.findings {
        f.location.file = Some(file.clone());
    }
    if format == "json" {
        return serde_json::to_string_pretty(&a)
            .map(|text| text + "\n")
            .map_err(|e| e.to_string());
    }
    Ok(text(&file, &a))
}

fn text(file: &str, a: &Air) -> String {
    let mut lines = vec![
        summary("cli.air.silicone", file, &a.silicone),
        summary("cli.air.fill", file, &a.fill),
    ];
    lines.extend(a.report.findings.iter().map(findings::render_text));
    for p in [&a.silicone, &a.fill] {
        if let Some(first) = p.small.first() {
            lines.push(tr!(
                "cli.air.small",
                up = label(p.up),
                n = p.small.len(),
                step = f2(p.step_mm),
                at = p3(*first)
            ));
        }
    }
    let shut = [
        ("cli.air.closed.silicone", &a.silicone),
        ("cli.air.closed.fill", &a.fill),
    ];
    for (id, p) in shut {
        if p.closed_cm3 > 0.0 {
            lines.push(tr!(id, volume = volume_text(p.closed_cm3)));
        }
    }
    let step = a.silicone.step_mm.max(a.fill.step_mm);
    lines.push(tr!("cli.air.limits", step = f2(step)));
    lines.join("\n") + "\n"
}

fn summary(id: &'static str, file: &str, p: &Pour) -> String {
    let sum = p.pockets.iter().fold(0.0, |s, k| s + k.volume_cm3);
    tr!(
        id,
        file = file,
        up = label(p.up),
        n = p.pockets.len(),
        volume = volume_text(sum)
    )
}
