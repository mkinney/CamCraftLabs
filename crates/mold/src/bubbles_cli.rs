//! `mold bubbles --depth MM [options]` (CamCraftLabs#961): the small bubbles that stay in a
//! silicone or a casting resin. Provenance: our own CLI.

use crate::air::pressed;
use crate::bubbles::{Degassed, Estimate, Liquid, degassed, estimate, gap_under, in_open_air};
use crate::catalog::{f2, t, tr};
use crate::data::{self, Row, Value};
use crate::render_cli::{needs_value, unknown_argument};
use crate::rules::{self, Rules};
use serde::Serialize;

const KIND: &str = "silicone";
const VISCOSITY: &str = "--viscosity";
const POT_LIFE: &str = "--pot-life";
const DENSITY: &str = "--density";
const VACUUM: &str = "--vacuum";
const VACUUM_TIME: &str = "--vacuum-time";
const MIN_PER_H: f64 = 60.0;
/// Under this a size gets a third decimal, mm.
const FINE_MM: f64 = 0.1;

/// What `--format json` prints.
#[derive(Debug, Serialize)]
struct Output {
    liquid: String,
    source: String,
    depth_mm: f64,
    pressure_bar: Option<f64>,
    #[serde(flatten)]
    values: Liquid,
    /// The sizes at `pressure_bar`. Of a range in the table, `stays_under_mm` is from its thin
    /// end and the others from its thick end, so that each is on its safe side.
    #[serde(flatten)]
    estimate: Estimate,
    /// The same two bubbles in open air, with `pressure_bar` above 0.
    open_air_stays_under_mm: Option<f64>,
    open_air_leaves_over_mm: Option<f64>,
    /// The layer of liquid over a gap, and the narrowest gap under it that fills.
    over_mm: Option<f64>,
    gap_under_mm: Option<f64>,
    /// The absolute pressure and the time of a vacuum before the pour, and what it takes out.
    vacuum_mbar: Option<f64>,
    vacuum_min: Option<f64>,
    degassed: Option<Degassed>,
}

/// Runs `mold bubbles` and gives what it prints.
pub fn run(args: &[String]) -> Result<String, String> {
    let (mut id, mut format, mut depth, mut bar) = (None, None, None, None);
    let (mut viscosity, mut minutes, mut density) = (None, None, None);
    let (mut over, mut vacuum, mut vacuum_min) = (None, None, None);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut val = |name: &str| it.next().cloned().ok_or_else(|| needs_value(name));
        match a.as_str() {
            "--silicone" => id = Some(val(a)?),
            "--depth" => depth = Some(positive(a, &val(a)?)?),
            VISCOSITY => viscosity = Some(positive(a, &val(a)?)?),
            POT_LIFE => minutes = Some(positive(a, &val(a)?)?),
            DENSITY => density = Some(positive(a, &val(a)?)?),
            "--over" => over = Some(positive(a, &val(a)?)?),
            VACUUM => vacuum = Some(positive(a, &val(a)?)?),
            VACUUM_TIME => vacuum_min = Some(positive(a, &val(a)?)?),
            "--pressure" => {
                let typed = val(a)?.trim().parse().ok();
                let typed = typed.filter(|x: &f64| x.is_finite() && *x >= 0.0);
                bar = Some(typed.ok_or(t("cli.air.pressure"))?);
            }
            "--format" => format = Some(val(a)?),
            other => return Err(unknown_argument(other, "cli.bubbles.usage")),
        }
    }
    let format = format.unwrap_or_else(|| "text".into());
    if format != "text" && format != "json" {
        return Err(tr!("cli.format.unknown", format = format));
    }
    let depth_mm = depth.ok_or(t("cli.bubbles.usage"))?;

    let rules = rules::rules()?;
    let row = id.map(|id| silicone(&id)).transpose()?;
    let liquid = row.as_ref().map(|r| r.name.clone());
    let liquid = liquid.unwrap_or_else(|| t("cli.bubbles.yours").into());
    let mut sources: Vec<String> = Vec::new();
    let mut missing: Vec<&str> = Vec::new();
    // Each value as (the end of its range that keeps more bubbles, the other end).
    type Ends = (f64, f64);
    let mut take = |typed: Option<f64>, option, key: &str, read: fn(&Value) -> Option<Ends>| {
        let table = || {
            let value = row.as_ref()?.values.get(key).filter(|v| v.checked)?;
            Some((read(value)?, cite(&rules, value)))
        };
        let own = typed.map(|x| ((x, x), t("cli.stretch.typed").to_string()));
        let Some((ends, source)) = own.or_else(table) else {
            missing.push(option);
            return (0.0, 0.0);
        };
        if !sources.contains(&source) {
            sources.push(source);
        }
        ends
    };
    let viscosity = take(viscosity, VISCOSITY, "mixed_viscosity", |v| {
        let cp = v.unit.as_deref() == Some("cP");
        cp.then_some((v.max.or(v.min)?, v.min.or(v.max)?))
    });
    let pot_life = take(minutes, POT_LIFE, "pot_life", |v| {
        let per = match v.unit.as_deref() {
            Some("min") => 1.0,
            Some("h") => MIN_PER_H,
            _ => return None,
        };
        Some((v.min.or(v.max)? * per, v.max.or(v.min)? * per))
    });
    let density = take(density, DENSITY, "specific_gravity", |v| {
        Some((v.min.or(v.max)?, v.max.or(v.min)?))
    });
    let values = Liquid {
        viscosity_cp: viscosity.0,
        pot_life_min: pot_life.0,
        density_g_cm3: density.0,
    };
    let thin = Liquid {
        viscosity_cp: viscosity.1,
        pot_life_min: pot_life.1,
        density_g_cm3: density.1,
    };
    if !missing.is_empty() {
        let options = missing.join(", ");
        return Err(tr!(
            "cli.bubbles.missing",
            liquid = liquid,
            options = options
        ));
    }
    let too_thin = || tr!("cli.bubbles.too_thin", liquid = liquid);
    let mut estimate = estimate(&values, depth_mm).ok_or_else(too_thin)?;
    // What surely stays is worked out from the thin end of a range.
    let floor = crate::bubbles::estimate(&thin, depth_mm).ok_or_else(too_thin)?;
    estimate.stays_under_mm = floor.stays_under_mm;
    let gap_under_mm = match over {
        Some(h) if h >= depth_mm => return Err(t("cli.bubbles.over").into()),
        Some(h) => gap_under(&values, depth_mm - h, h),
        None => None,
    };
    // The liquid is worked no longer than its pot life, under a vacuum too.
    let vacuum_min = vacuum_min.map(|min| min.min(values.pot_life_min));
    let degassed = match (vacuum, vacuum_min) {
        (Some(mbar), Some(min)) => {
            Some(degassed(&values, depth_mm, min, mbar).ok_or(t("cli.bubbles.vacuum.wrong"))?)
        }
        (None, None) => None,
        _ => return Err(t("cli.bubbles.vacuum.both").into()),
    };
    let pressure = bar.filter(|bar| *bar > 0.0);
    let out = Output {
        liquid,
        source: sources.join("; "),
        depth_mm,
        pressure_bar: bar,
        values,
        estimate,
        open_air_stays_under_mm: pressure.map(|bar| in_open_air(estimate.stays_under_mm, bar)),
        open_air_leaves_over_mm: pressure.map(|bar| in_open_air(estimate.leaves_over_mm, bar)),
        over_mm: over,
        gap_under_mm,
        vacuum_mbar: vacuum,
        vacuum_min,
        degassed,
    };
    if format == "json" {
        return serde_json::to_string_pretty(&out)
            .map(|text| text + "\n")
            .map_err(|e| e.to_string());
    }
    Ok(text(&out))
}

fn positive(option: &str, typed: &str) -> Result<f64, String> {
    let x = typed.trim().parse().ok();
    x.filter(|x: &f64| x.is_finite() && *x > 0.0)
        .ok_or_else(|| tr!("cli.bubbles.number", option = option))
}

fn silicone(id: &str) -> Result<Row, String> {
    let mut rows = data::materials()?.rows;
    rows.retain(|_, r| r.kind == KIND);
    let id = id.trim().to_ascii_lowercase();
    rows.remove(&id).ok_or_else(|| {
        let known: Vec<&str> = rows.keys().map(String::as_str).collect();
        tr!("cli.bubbles.silicone", id = id, list = known.join(", "))
    })
}

/// The data sheet and the page of a value.
fn cite(rules: &Rules, v: &Value) -> String {
    let sheet = v.src.as_deref().and_then(|id| rules.sources.get(id));
    let parts = [sheet.map(|s| s.cite.as_str()), v.page.as_deref()];
    parts.into_iter().flatten().collect::<Vec<_>>().join(", ")
}

fn size(mm: f64) -> String {
    if mm < FINE_MM {
        format!("{mm:.3}")
    } else {
        f2(mm)
    }
}

fn text(o: &Output) -> String {
    let (v, e) = (&o.values, &o.estimate);
    let mut lines = vec![
        tr!(
            "cli.bubbles.liquid",
            liquid = o.liquid,
            viscosity = v.viscosity_cp,
            minutes = v.pot_life_min,
            density = v.density_g_cm3,
            source = o.source,
            depth = o.depth_mm
        ),
        tr!(
            "cli.bubbles.result",
            small = size(e.stays_under_mm),
            large = size(e.leaves_over_mm)
        ),
    ];
    if let (Some(bar), Some(small), Some(large)) = (
        o.pressure_bar,
        o.open_air_stays_under_mm,
        o.open_air_leaves_over_mm,
    ) {
        lines.push(tr!(
            "cli.bubbles.pressed",
            bar = bar,
            share = f2(pressed(1.0, bar).cbrt()),
            small = size(small),
            large = size(large)
        ));
    }
    if let (Some(mbar), Some(minutes), Some(d)) = (o.vacuum_mbar, o.vacuum_min, &o.degassed) {
        lines.push(tr!(
            "cli.bubbles.vacuum",
            mbar = mbar,
            minutes = minutes,
            times = f2(d.wider),
            size = size(d.leaves_over_mm),
            depth = o.depth_mm
        ));
    }
    lines.push(tr!("cli.bubbles.gap", gap = size(e.gap_mm)));
    if let (Some(over), Some(gap)) = (o.over_mm, o.gap_under_mm) {
        lines.push(tr!(
            "cli.bubbles.gap_under",
            over = over,
            length = o.depth_mm - over,
            gap = size(gap)
        ));
    }
    lines.push(t("cli.bubbles.limits").to_string());
    lines.join("\n") + "\n"
}
