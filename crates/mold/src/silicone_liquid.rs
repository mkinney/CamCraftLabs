//! The liquids of a silicone mold check (CamCraftLabs#961): the values of the mold silicone and of
//! the casting material from the table or from the user, and the bubble estimate of each
//! (`bubbles`) as sentences for the panel. A missing value is named and never taken from another
//! product.
//! Provenance: our own code; the formulas and their sources are in `bubbles`.

use crate::bubbles::{Degassed, Estimate, Liquid, degassed, estimate, gap_under, in_open_air};
use crate::catalog::{f1, f2, t, tr};
use crate::data::{Row, Value};
use crate::rules::Rules;
use crate::silicone_ask::{SiliconeAsk, Typed};
use serde::Serialize;

const MIN_PER_H: f64 = 60.0;
/// Under this a size gets a third decimal, mm.
const FINE_MM: f64 = 0.1;
/// The data sheets give their values for this temperature, C, and a room this far from it is
/// said to be colder or warmer (our own cut).
pub const SHEET_C: f64 = 23.0;
/// Siraya gives the pot life of its Defiant grades at this temperature, C (materials.json, the
/// `conditions` of those rows).
const DEFIANT_C: f64 = 25.0;
const NEAR_C: f64 = 3.0;

/// One liquid with what is known of it and what follows from that.
#[derive(Debug, Clone, Default, Serialize)]
pub struct LiquidFacts {
    pub name: String,
    pub viscosity_cp: Option<f64>,
    pub pot_life_min: Option<f64>,
    pub density_g_cm3: Option<f64>,
    /// Where the values come from: data sheets with their pages, the user, the label.
    pub sources: Vec<String>,
    /// The values that are not known: `viscosity`, `pot_life`, `density`.
    pub missing: Vec<String>,
    /// How deep the liquid stands, mm.
    pub depth_mm: f64,
    pub estimate: Option<Estimate>,
    /// The narrowest gap of the part's height that fills under the layer over the part, mm.
    pub gap_under_mm: Option<f64>,
    pub degassed: Option<Degassed>,
}

/// Each value as (the end of its range that keeps more bubbles, the other end).
type Ends = (f64, f64);

fn cite(rules: &Rules, v: &Value) -> String {
    let sheet = v.src.as_deref().and_then(|id| rules.sources.get(id));
    let parts = [sheet.map(|s| s.cite.as_str()), v.page.as_deref()];
    parts.into_iter().flatten().collect::<Vec<_>>().join(", ")
}

fn viscosity(v: &Value) -> Option<Ends> {
    let cp = v.unit.as_deref() == Some("cP");
    cp.then_some((v.max.or(v.min)?, v.min.or(v.max)?))
}

fn pot_life(v: &Value) -> Option<Ends> {
    let per = match v.unit.as_deref() {
        Some("min") => 1.0,
        Some("h") => MIN_PER_H,
        _ => return None,
    };
    Some((v.min.or(v.max)? * per, v.max.or(v.min)? * per))
}

fn density(v: &Value) -> Option<Ends> {
    Some((v.min.or(v.max)?, v.max.or(v.min)?))
}

/// The density of a label: its net weight over its volume.
fn label(typed: &Typed) -> Option<f64> {
    let (g, ml) = (typed.net_weight_g?, typed.net_volume_ml?);
    (g > 0.0 && ml > 0.0).then_some(g / ml)
}

/// What is known of the liquid `name`: `typed` first, then the row of the table.
/// A value of the user's with the id of its source.
type Own<'a> = Option<(f64, &'a str)>;

pub fn known(rules: &Rules, name: &str, row: Option<&Row>, typed: &Typed) -> (LiquidFacts, Ends3) {
    let mut facts = LiquidFacts {
        name: name.to_string(),
        ..LiquidFacts::default()
    };
    // `own` is what the user typed, and `last` what stands in when the table has no value.
    let mut take =
        |(own, last): (Own, Own), key: &str, id: &str, read: fn(&Value) -> Option<Ends>| {
            let table = || {
                let value = row?.values.get(key).filter(|v| v.checked)?;
                Some((read(value)?, cite(rules, value)))
            };
            let one = |(x, source): (f64, &str)| ((x, x), t(source_id(source)).to_string());
            let Some((ends, source)) = own.map(one).or_else(table).or(last.map(one)) else {
                facts.missing.push(id.to_string());
                return None;
            };
            if !facts.sources.contains(&source) {
                facts.sources.push(source);
            }
            Some(ends)
        };
    let typed_value = |x: Option<f64>| x.map(|x| (x, "typed"));
    let viscosity = take(
        (typed_value(typed.viscosity_cp), None),
        "mixed_viscosity",
        "viscosity",
        viscosity,
    );
    let pot = take(
        (typed_value(typed.pot_life_min), None),
        "pot_life",
        "pot_life",
        pot_life,
    );
    // The label gives the density when no other is known.
    let own_density = (
        typed_value(typed.density_g_cm3),
        label(typed).map(|x| (x, "label")),
    );
    let dense = take(own_density, "specific_gravity", "density", density);
    facts.viscosity_cp = viscosity.map(|e| e.0);
    facts.pot_life_min = pot.map(|e| e.0);
    facts.density_g_cm3 = dense.map(|e| e.0);
    (facts, Ends3(viscosity, pot, dense))
}

fn source_id(source: &str) -> &'static str {
    if source == "label" {
        "silicone.check.source.label"
    } else {
        "cli.stretch.typed"
    }
}

/// The ends of the three values, when each is known.
pub struct Ends3(Option<Ends>, Option<Ends>, Option<Ends>);

impl Ends3 {
    /// The liquid at the thick ends and at the thin ends of its ranges.
    fn liquids(&self) -> Option<(Liquid, Liquid)> {
        let (v, p, d) = (self.0?, self.1?, self.2?);
        let liquid = |viscosity_cp, pot_life_min, density_g_cm3| Liquid {
            viscosity_cp,
            pot_life_min,
            density_g_cm3,
        };
        Some((liquid(v.0, p.0, d.0), liquid(v.1, p.1, d.1)))
    }
}

/// Fills in what follows from the values: the bubbles that stay in `depth_mm` of the liquid, the
/// gap under a layer of `over_mm`, and what a vacuum before the pour takes out.
pub fn worked(
    facts: &mut LiquidFacts,
    ends: &Ends3,
    depth_mm: f64,
    over_mm: f64,
    ask: &SiliconeAsk,
) {
    facts.depth_mm = depth_mm;
    let Some((thick, thin)) = ends.liquids() else {
        return;
    };
    let (Some(mut e), Some(floor)) = (estimate(&thick, depth_mm), estimate(&thin, depth_mm)) else {
        return;
    };
    // What surely stays is worked out from the thin end of a range.
    e.stays_under_mm = floor.stays_under_mm;
    facts.estimate = Some(e);
    if over_mm > 0.0 && over_mm < depth_mm {
        facts.gap_under_mm = gap_under(&thick, depth_mm - over_mm, over_mm);
    }
    if let (Some(mbar), Some(min), false) = (ask.vacuum_mbar, ask.vacuum_min, ask.vacuum_in_box) {
        // The vacuum works no longer than the liquid stays liquid.
        facts.degassed = degassed(&thick, depth_mm, min.min(thick.pot_life_min), mbar);
    }
}

pub(crate) fn size(mm: f64) -> String {
    if mm < FINE_MM {
        format!("{mm:.3}")
    } else {
        f2(mm)
    }
}

/// The name of a missing value, as a reader knows it.
pub fn value_name(id: &str) -> &'static str {
    match id {
        "viscosity" => t("silicone.check.value.viscosity"),
        "pot_life" => t("silicone.check.value.pot_life"),
        _ => t("silicone.check.value.density"),
    }
}

/// The sentences of one liquid: its values, the bubbles, the gap, pressure and vacuum.
pub fn sentences(f: &LiquidFacts, over_mm: f64, ask: &SiliconeAsk) -> Vec<String> {
    if !f.missing.is_empty() {
        let names: Vec<&str> = f.missing.iter().map(|m| value_name(m)).collect();
        return vec![tr!(
            "silicone.check.missing",
            liquid = f.name,
            values = names.join(", ")
        )];
    }
    let (Some(v), Some(p), Some(d)) = (f.viscosity_cp, f.pot_life_min, f.density_g_cm3) else {
        return Vec::new();
    };
    let mut out = vec![tr!(
        "cli.bubbles.liquid",
        liquid = f.name,
        viscosity = v,
        minutes = p,
        density = f2(d),
        source = f.sources.join("; "),
        depth = f1(f.depth_mm)
    )];
    let Some(e) = &f.estimate else {
        out.push(tr!("cli.bubbles.too_thin", liquid = f.name));
        return out;
    };
    out.push(tr!(
        "cli.bubbles.result",
        small = size(e.stays_under_mm),
        large = size(e.leaves_over_mm)
    ));
    if let Some(bar) = ask.pressure_bar.filter(|bar| *bar > 0.0) {
        out.push(tr!(
            "cli.bubbles.pressed",
            bar = bar,
            share = f2(crate::air::pressed(1.0, bar).cbrt()),
            small = size(in_open_air(e.stays_under_mm, bar)),
            large = size(in_open_air(e.leaves_over_mm, bar))
        ));
    }
    if let (Some(mbar), Some(min), Some(g)) = (ask.vacuum_mbar, ask.vacuum_min, &f.degassed) {
        let min = f.pot_life_min.map_or(min, |pot| min.min(pot));
        out.push(tr!(
            "cli.bubbles.vacuum",
            mbar = mbar,
            minutes = min,
            times = f2(g.wider),
            size = size(g.leaves_over_mm),
            depth = f1(f.depth_mm)
        ));
    }
    if let Some(gap) = f.gap_under_mm {
        out.push(tr!(
            "cli.bubbles.gap_under",
            over = f1(over_mm),
            length = f1(f.depth_mm - over_mm),
            gap = size(gap)
        ));
    }
    out
}

/// What the room does to the values of a data sheet, when it is not near the temperature of the
/// silicone's sheet; and that a typed pot life is taken as it is.
pub fn room(ask: &SiliconeAsk) -> Vec<String> {
    let Some(c) = ask.room_c else {
        return Vec::new();
    };
    // The sheet of the silicone and the sheet of its backing, when there is one.
    let sheet = |id: &Option<String>| match id {
        Some(id) if id.starts_with("siraya-defiant") => DEFIANT_C,
        _ => SHEET_C,
    };
    let (face, back) = (sheet(&ask.silicone), sheet(&ask.backing));
    let back = if ask.backing.is_some() { back } else { face };
    let (low, high) = (face.min(back), face.max(back));
    // Colder than the warmer sheet, or warmer than the colder one: the sheet that it is far from.
    let (id, sheet) = if c < high - NEAR_C {
        ("silicone.check.room.cold", high)
    } else if c > low + NEAR_C {
        ("silicone.check.room.warm", low)
    } else {
        return Vec::new();
    };
    let mut out = vec![tr!(id, room = f1(c), sheet = sheet)];
    if ask.typed.pot_life_min.is_some() || ask.cast.pot_life_min.is_some() {
        out.push(t("silicone.check.room.typed").to_string());
    }
    out
}
