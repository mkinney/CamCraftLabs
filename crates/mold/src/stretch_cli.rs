//! `mold stretch <part> [options]` (CamCraftLabs#961): the stretch that lets a part out of a
//! one-piece silicone mold, beside the elongation at break of its silicone, or of its face coat
//! and its backing.
//! Provenance: our own CLI.

use crate::catalog::{f1, t, tr};
use crate::data::{self, Row, Table};
use crate::render_cli::{needs_value, unknown_argument};
use crate::rules::{self, Rules};
use crate::settings::{label, parse_pull};
use crate::stretch::{Silicone, Stretch, StretchSettings, stretch};
use crate::stretch_layers::PSI_TO_MPA;

/// The kind of the silicone rows and the keys of their values in materials.json.
const KIND: &str = "silicone";
const ELONGATION: &str = "elongation_break";
const MODULUS: &str = "modulus_100";
const TEAR: &str = "tear_die_b";

/// The checked value `key` of a row: its lower end (its upper end with `upper`), its unit, and
/// its source with the page. A source that the rules do not know leaves the page alone.
fn value(rules: &Rules, row: &Row, key: &str, upper: bool) -> Option<(f64, String, String)> {
    let v = row.values.get(key).filter(|v| v.checked)?;
    let x = if upper {
        v.max.or(v.min)
    } else {
        v.min.or(v.max)
    };
    let x = x.filter(|x| x.is_finite() && *x > 0.0)?;
    let known = v.src.as_deref().and_then(|src| rules.sources.get(src));
    let cited = [known.map(|k| k.cite.as_str()), v.page.as_deref()];
    let cited: Vec<&str> = cited.into_iter().flatten().collect();
    Some((x, v.unit.clone().unwrap_or_default(), cited.join(", ")))
}

/// The silicone `id` of the material table. A row without an elongation gives None for it: the
/// finding then says that the value is missing. A value in a unit that is not the expected one
/// (per cent, psi or MPa, pli) is left out, not read as if it were.
pub fn silicone(rules: &Rules, id: &str) -> Result<Silicone, String> {
    silicone_in(rules, &data::materials()?, id)
}

/// The same from a material table that the caller has read.
pub fn silicone_in(rules: &Rules, table: &Table, id: &str) -> Result<Silicone, String> {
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
    // The lower end of a range: the silicone may break or tear there.
    let lower = |key: &str, unit: &str| {
        let (x, _, source) = value(rules, row, key, false).filter(|(_, u, _)| u == unit)?;
        Some((x, source))
    };
    // The upper end of the stress: the stress at a smaller stretch is said to be under it.
    let modulus = value(rules, row, MODULUS, true).and_then(|(x, unit, source)| match &*unit {
        "psi" => Some((x, source)),
        "MPa" => Some((x / PSI_TO_MPA, source)),
        _ => None,
    });
    let (breaks, tear) = (lower(ELONGATION, "%"), lower(TEAR, "pli"));
    let part =
        |v: &Option<(f64, String)>| (v.as_ref().map(|v| v.0), v.clone().unwrap_or_default().1);
    let ((elongation_pct, source), (modulus_100_psi, modulus_source)) =
        (part(&breaks), part(&modulus));
    let (tear_die_b_pli, tear_source) = part(&tear);
    Ok(Silicone {
        name: row.name.clone(),
        elongation_pct,
        source,
        modulus_100_psi,
        modulus_source,
        tear_die_b_pli,
        tear_source,
    })
}

/// What the user typed for one layer of the mold.
#[derive(Default)]
struct Typed {
    id: Option<String>,
    elongation_pct: Option<f64>,
    modulus_psi: Option<f64>,
}

impl Typed {
    /// The layer: the row of the table, with the typed values in place of its own. `own` is the
    /// name of a silicone that has no row.
    fn layer(self, rules: &Rules, own: &'static str) -> Result<Option<Silicone>, String> {
        let mut layer = self.id.map(|id| silicone(rules, &id)).transpose()?;
        if self.elongation_pct.is_none() && self.modulus_psi.is_none() {
            return Ok(layer);
        }
        let k = layer.get_or_insert_with(|| Silicone {
            name: t(own).into(),
            ..Default::default()
        });
        if let Some(pct) = self.elongation_pct {
            (k.elongation_pct, k.source) = (Some(pct), t("cli.stretch.typed").into());
        }
        if let Some(psi) = self.modulus_psi {
            (k.modulus_100_psi, k.modulus_source) = (Some(psi), t("cli.stretch.typed").into());
        }
        Ok(layer)
    }
}

/// A typed number above 0, or the refusal that names its option.
fn positive(option: &str, text: &str) -> Result<f64, String> {
    let x = text.trim().parse().ok();
    let x = x.filter(|x: &f64| x.is_finite() && *x > 0.0);
    x.ok_or_else(|| match option {
        "--elongation" => t("cli.stretch.elongation").into(),
        _ => tr!("cli.stretch.positive", option = option),
    })
}

/// Runs `mold stretch` and gives what it prints.
pub fn run(args: &[String]) -> Result<String, String> {
    let mut s = StretchSettings::default();
    let (mut file, mut format) = (None, None);
    let (mut face, mut backing) = (Typed::default(), Typed::default());
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut val = |name: &str| it.next().cloned().ok_or_else(|| needs_value(name));
        match a.as_str() {
            "--out" => s.out = parse_pull(&val(a)?)?,
            "--silicone" => face.id = Some(val(a)?),
            "--elongation" => face.elongation_pct = Some(positive(a, &val(a)?)?),
            "--modulus" => face.modulus_psi = Some(positive(a, &val(a)?)?),
            "--backing" => backing.id = Some(val(a)?),
            "--backing-elongation" => backing.elongation_pct = Some(positive(a, &val(a)?)?),
            "--backing-modulus" => backing.modulus_psi = Some(positive(a, &val(a)?)?),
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
    s.silicone = face.layer(&rules, "cli.stretch.your_silicone")?;
    s.backing = backing.layer(&rules, "cli.stretch.your_backing")?;
    if s.silicone.is_none() && s.backing.is_some() {
        return Err(t("cli.stretch.backing_alone").into());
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

/// The line of one layer: its name, and its tear strength when the data sheet has one.
fn layer_line(layer: &'static str, k: &Silicone) -> String {
    let source = match k.tear_source.trim() {
        "" => t("stretch.source.none"),
        named => named,
    };
    match k.tear_die_b_pli {
        Some(pli) => tr!(
            "cli.stretch.line.tear",
            layer = t(layer),
            silicone = k.name,
            pli = f1(pli),
            source = source
        ),
        None => tr!("cli.stretch.line", layer = t(layer), silicone = k.name),
    }
}

fn text(file: &str, r: &Stretch) -> String {
    let summary = if r.measured {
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
    match (&r.silicone, &r.backing) {
        (Some(face), Some(backing)) => {
            lines.push(layer_line("cli.stretch.layer.face", face));
            lines.push(layer_line("cli.stretch.layer.backing", backing));
        }
        (Some(k), None) | (None, Some(k)) => lines.push(layer_line("cli.stretch.layer.one", k)),
        (None, None) => {}
    }
    lines.extend(r.report.findings.iter().map(findings::render_text));
    lines.push(t("cli.stretch.limits").to_string());
    lines.join("\n") + "\n"
}
