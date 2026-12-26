//! The notes of the casting part check (CamCraftLabs#235): the shrinkage the cavity takes
//! (CAST-SHRINK), the machining stock for the part's size (CAST-MACHINING), the coating
//! (CAST-COAT), and the dry, preheated mold with the metal's pour temperature and preheat
//! (CAST-DRY). A value that no source gives, such as the gravity pour temperature and mold
//! preheat of the Zamak alloys (OPEN-ZAMAK-GRAVITY), is reported as not known with its open
//! question. Provenance: our own code; the values and sources are in data/mold/.

use crate::cast_part::{cite, show, shrink_pct};
use crate::catalog::{f1, f2, tr};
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
            return (
                tr!("cast_note.value", value = show(v), source = cite(rules, v)),
                true,
            );
        }
        if let Some(q) = &v.open {
            return (tr!("cast_note.unknown", question = q), false);
        }
    }
    (tr!("cast_note.no_source"), false)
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
            detail: tr!("cast_note.place", at = p3(at)),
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
            Some((s, v)) => tr!(
                "cast_note.shrink",
                percent = format!("{s:.3}"),
                material = row.name,
                source = cite(rules, v)
            ),
            None => tr!("cast_note.no_shrink", material = row.name),
        };
        out.push(note(rules, "CAST-SHRINK", what, at));
    }
    if on("CAST-MACHINING") {
        let largest = (0..3).map(|k| hi[k] - lo[k]).fold(0.0, f64::max);
        let what = match machining_stock_in(rules, largest)? {
            Some(x) => tr!(
                "cast_note.machining",
                inches = x,
                mm = f2(x * MM_PER_IN),
                largest = f1(largest)
            ),
            None => tr!("cast_note.large", largest = f1(largest)),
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
            tr!("cast_note.coat", numbers = numbers),
            at,
        ));
    }
    if on("CAST-DRY") {
        let (pour, _) = value_or_unknown(rules, row, pour_keys(process));
        let mut what = tr!("cast_note.dry", material = row.name, pour = pour);
        if ["gravity-permanent", "zamak-gravity"].contains(&process) {
            let (pre, _) = value_or_unknown(rules, row, &["preheat"]);
            what.push_str(&tr!("cast_note.preheat", preheat = pre));
        }
        if let Some(m) = row.values.get("melting").filter(|v| v.is_known()) {
            what.push_str(&tr!(
                "cast_note.melting",
                value = show(m),
                source = cite(rules, m)
            ));
        }
        out.push(note(rules, "CAST-DRY", what, at));
    }
    Ok(out)
}

/// The stock per surface for the part's largest size (CAST-MACHINING, Batesville p. 9).
pub fn machining_stock_in(rules: &Rules, largest_mm: f64) -> Result<Option<f64>, String> {
    let l = |k: &str| rules.limit("CAST-MACHINING", k);
    let table = [
        (6.0, l("stock_to_6in")?),
        (12.0, l("stock_to_12in")?),
        (18.0, l("stock_to_18in")?),
        (24.0, l("stock_to_24in")?),
    ];
    let s = largest_mm / MM_PER_IN;
    Ok(table
        .iter()
        .find(|(up_to, _)| s <= up_to + 1e-9)
        .map(|(_, x)| *x))
}

/// Adds the source `id` of the registry to the sources of a finding.
pub fn also_from(rules: &Rules, h: &mut Hit, id: &str) {
    if let (Some(doc), Some(s)) = (&mut h.finding.why.source.document, rules.sources.get(id)) {
        doc.push_str("; ");
        doc.push_str(&s.cite);
    }
}
