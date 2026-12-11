//! The notes of the casting part check (CamCraftLabs#235): the shrinkage the cavity takes
//! (CAST-SHRINK), the machining stock for the part's size (CAST-MACHINING), the coating
//! (CAST-COAT), and the dry, preheated mold with the metal's pour temperature and preheat
//! (CAST-DRY). A value that no source gives, such as the gravity pour temperature and mold
//! preheat of the Zamak alloys (OPEN-ZAMAK-GRAVITY), is reported as not known with its open
//! question. Provenance: our own code; the values and sources are in data/mold/.

use crate::cast_part::{cite, machining_stock_in, show, shrink_pct};
use crate::data::Row;
use crate::fit::MM_PER_IN;
use crate::hit::{Hit, HitSpec, hit, p3};
use crate::rules::Rules;
use findings::Severity;
use machinability::brep::Brep;
use machinability::geom::{add, scale};

/// The value of `keys` (first present) as words with its source, or why it is not known.
pub fn value_or_unknown(rules: &Rules, row: &Row, keys: &[&str]) -> (String, bool) {
    for k in keys {
        let Some(v) = row.values.get(*k) else {
            continue;
        };
        if v.checked && v.is_known() {
            return (format!("{} ({})", show(v), cite(rules, v)), true);
        }
        if let Some(q) = &v.open {
            return (format!("not known ({q})"), false);
        }
    }
    (
        "not known (no source in data/mold/materials.json)".into(),
        false,
    )
}

/// The pour temperature keys of a metal row for a process, most specific first.
pub fn pour_keys(process: &str) -> &'static [&'static str] {
    match process {
        "gravity-sand" => &["pour_sand", "pour"],
        // No source here gives a pour temperature for plaster; the permanent-mold and sand
        // figures are not taken for it.
        "gravity-plaster" => &["pour_plaster"],
        _ => &["pour_permanent", "pour"],
    }
}

fn note(rules: &Rules, rule: &'static str, what: String, at: [f64; 3]) -> Hit {
    hit(
        rules,
        HitSpec {
            rule,
            severity: Some(Severity::Note),
            what,
            detail: format!("whole part, centre {}", p3(at)),
            measure: None,
            extra: String::new(),
            first_fix: None,
            faces: Vec::new(),
            at,
        },
    )
}

pub fn notes(
    rules: &Rules,
    brep: &Brep,
    process: &str,
    prow: &Row,
    metal: (&str, &Row),
) -> Result<Vec<Hit>, String> {
    let (_, row) = metal;
    let on = |r: &str| prow.rules.iter().any(|x| x == r);
    let (lo, hi) = brep.bbox();
    let at = scale(add(lo, hi), 0.5);
    let mut out = Vec::new();
    if on("CAST-SHRINK") {
        let what = match shrink_pct(row) {
            Some((s, v)) => format!(
                "the cavity is the part scaled by {s:.3} % for {} ({})",
                row.name,
                cite(rules, v)
            ),
            None => format!(
                "not known: no shrinkage for {} in materials.json, so the cavity is not scaled",
                row.name
            ),
        };
        out.push(note(rules, "CAST-SHRINK", what, at));
    }
    if on("CAST-MACHINING") {
        let largest = (0..3).map(|k| hi[k] - lo[k]).fold(0.0, f64::max);
        let what = match machining_stock_in(rules, largest)? {
            Some(x) => format!(
                "a face to be machined after casting needs {x} in ({:.2} mm) of stock; the part's largest size is {largest:.1} mm",
                x * MM_PER_IN
            ),
            None => format!(
                "the part's largest size, {largest:.1} mm, is past the 24 in of the stock table; ask the foundry"
            ),
        };
        out.push(note(rules, "CAST-MACHINING", what, at));
    }
    if on("CAST-COAT") {
        let numbers = rules
            .rules
            .get("CAST-COAT")
            .map_or(String::new(), |r| r.numbers.clone());
        out.push(note(
            rules,
            "CAST-COAT",
            format!("coat the mold before the pour: {numbers}"),
            at,
        ));
    }
    if on("CAST-DRY") {
        let (pour, _) = value_or_unknown(rules, row, pour_keys(process));
        let mut what = format!(
            "dry the mold, coating and tools and preheat them before the pour; pour temperature of {}: {pour}",
            row.name
        );
        if ["gravity-permanent", "zamak-gravity"].contains(&process) {
            let (pre, _) = value_or_unknown(rules, row, &["preheat"]);
            what.push_str(&format!("; mold preheat: {pre}"));
        }
        if let Some(m) = row.values.get("melting").filter(|v| v.is_known()) {
            what.push_str(&format!("; it melts over {} ({})", show(m), cite(rules, m)));
        }
        out.push(note(rules, "CAST-DRY", what, at));
    }
    Ok(out)
}
