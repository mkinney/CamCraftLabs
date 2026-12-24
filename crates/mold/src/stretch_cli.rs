//! `mold stretch <part> [options]` (CamCraftLabs#961): the stretch that lets a part out of a
//! one-piece silicone mold, beside the silicone's elongation at break.
//! Provenance: our own CLI.

use crate::catalog::{f1, t, tr};
use crate::data;
use crate::render_cli::{needs_value, unknown_argument};
use crate::rules::{self, Rules};
use crate::settings::{label, parse_pull};
use crate::stretch::{Silicone, Stretch, StretchSettings, stretch};

/// The kind of the silicone rows and the key of their elongation in materials.json.
const KIND: &str = "silicone";
const ELONGATION: &str = "elongation_break";

/// The silicone `id` of the material table. A row without an elongation gives None for it: the
/// finding then says that the value is missing.
pub fn silicone(rules: &Rules, id: &str) -> Result<Silicone, String> {
    let table = data::materials()?;
    let id = id.trim().to_ascii_lowercase();
    let Some(row) = table.rows.get(&id).filter(|r| r.kind == KIND) else {
        let known: Vec<&str> = table
            .rows
            .iter()
            .filter(|(_, r)| r.kind == KIND)
            .map(|(id, _)| id.as_str())
            .collect();
        return Err(tr!(
            "cli.stretch.silicone",
            id = id,
            list = known.join(", ")
        ));
    };
    let value = row.values.get(ELONGATION).filter(|v| v.checked);
    let source = value.and_then(|v| {
        let cite = &rules.sources.get(v.src.as_deref()?)?.cite;
        Some(format!("{cite}, {}", v.page.as_deref()?))
    });
    Ok(Silicone {
        name: row.name.clone(),
        // The lower end of a range: the silicone may break there.
        elongation_pct: value.and_then(|v| v.min.or(v.max)),
        source: source.unwrap_or_default(),
    })
}

/// Runs `mold stretch` and gives what it prints.
pub fn run(args: &[String]) -> Result<String, String> {
    let mut s = StretchSettings::default();
    let (mut file, mut format, mut id, mut typed) = (None, None, None, None);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut val = |name: &str| it.next().cloned().ok_or_else(|| needs_value(name));
        match a.as_str() {
            "--out" => s.out = parse_pull(&val(a)?)?,
            "--silicone" => id = Some(val(a)?),
            "--elongation" => {
                let pct = val(a)?.trim().parse().ok();
                let pct = pct.filter(|x: &f64| x.is_finite() && *x > 0.0);
                typed = Some(pct.ok_or(t("cli.stretch.elongation"))?);
            }
            "--format" => format = Some(val(a)?),
            f if !f.starts_with("--") && file.is_none() => file = Some(f.to_string()),
            other => return Err(unknown_argument(other, "cli.stretch.usage")),
        }
    }
    let format = format.unwrap_or_else(|| "text".into());
    if format != "text" && format != "json" {
        return Err(tr!("cli.format.unknown", format = format));
    }
    let file = file.ok_or(t("cli.stretch.usage"))?;
    let rules = rules::rules()?;
    s.silicone = id.map(|id| silicone(&rules, &id)).transpose()?;
    if let Some(pct) = typed {
        let k = s.silicone.get_or_insert_with(|| Silicone {
            name: t("cli.stretch.your_silicone").into(),
            ..Default::default()
        });
        k.elongation_pct = Some(pct);
        k.source = t("cli.stretch.typed").into();
    }
    let brep = machinability::reader::load(&file)?;
    let mut r = stretch(&rules, &brep, &s)?;
    for f in &mut r.report.findings {
        f.location.file = Some(file.clone());
    }
    if format == "json" {
        return serde_json::to_string_pretty(&r)
            .map(|text| text + "\n")
            .map_err(|e| e.to_string());
    }
    Ok(text(&file, &r))
}

fn text(file: &str, r: &Stretch) -> String {
    let summary = if r.square || r.necks.is_empty() {
        let most = r.necks.iter().map(|n| n.stretch_pct).fold(0.0, f64::max);
        tr!(
            "cli.stretch.summary",
            file = file,
            out = label(r.out),
            n = r.necks.len(),
            pct = f1(most)
        )
    } else {
        tr!(
            "cli.stretch.summary.unsquare",
            file = file,
            out = label(r.out)
        )
    };
    let mut lines = vec![summary];
    lines.extend(r.report.findings.iter().map(findings::render_text));
    lines.push(t("cli.stretch.limits").to_string());
    lines.join("\n") + "\n"
}
