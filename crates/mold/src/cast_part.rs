//! The CAST-* rules of the casting part check (CamCraftLabs#235): draft by length of draw
//! (CAST-DRAFT, Batesville p. 4 with ASM 15's workable 3 deg; CAST-DRAFT-SAND, US Navy PDF
//! p. 28), cored holes (CAST-CORED-HOLE), the wall against the metal's minimum for the process
//! (CAST-WALL), and the notes on shrinkage, machining stock, coating and the dry, preheated mold
//! with the pour temperature (CAST-SHRINK, CAST-MACHINING, CAST-COAT, CAST-DRY).
//! Provenance: our own code; the numbers and their sources are in data/mold/rules.json and
//! materials.json.

use crate::data::{Row, Value};
use crate::draft::{draft_step, face_draft, is_inside};
use crate::fit::{MM_PER_IN, known, mm};
use crate::hit::{Hit, HitSpec, face_list, hit, p3};
use crate::rules::{Rules, is_web};
use crate::sample::Field;
use crate::settings::{Settings, label};
use crate::topo::middle;
use crate::walls::face_wall;
use findings::{Confidence, Severity, Suggestion};
use machinability::brep::Brep;
use machinability::cyl::CylGroup;
use machinability::geom::{Mesh, V, add, scale};
use serde_json::Value as Json;
use std::collections::BTreeMap;

/// A value's source as a finding shows it: cite, then page.
pub fn cite(rules: &Rules, v: &Value) -> String {
    let c = v
        .src
        .as_ref()
        .and_then(|s| rules.sources.get(s))
        .map_or("no source", |s| s.cite.as_str());
    let page = v.page.as_deref().unwrap_or("").trim();
    if is_web(c) || page.starts_with("PDF") {
        format!("{c}, {page}")
    } else if page.contains(['-', ',']) {
        format!("{c}, pp. {page}")
    } else {
        format!("{c}, p. {page}")
    }
}

/// A value as words: `675-790 C`, `under 930 F`.
pub fn show(v: &Value) -> String {
    let u = v.unit.as_deref().unwrap_or("");
    let n = match (v.min, v.max) {
        (Some(a), Some(b)) => format!("{a}-{b} {u}"),
        (Some(a), None) | (None, Some(a)) => format!("{a} {u}"),
        (None, None) => String::new(),
    };
    match v.text.as_deref() {
        Some("under") | Some("about") => format!("{} {n}", v.text.as_deref().unwrap_or("")),
        Some(t) if !n.is_empty() => format!("{n} ({t})"),
        Some(t) => t.to_string(),
        None => n,
    }
}

/// The metal's shrinkage in per cent (the middle of its range), from `%`, `in/in` or `in/ft`.
pub fn shrink_pct(row: &Row) -> Option<(f64, &Value)> {
    let v = known(row, "shrink")?;
    let (lo, hi) = (v.min.or(v.max)?, v.max.or(v.min)?);
    let f = match v.unit.as_deref()? {
        "%" => 1.0,
        "in/in" => 100.0,
        "in/ft" => 100.0 / 12.0,
        _ => return None,
    };
    Some(((lo + hi) / 2.0 * f, v))
}

/// The least draft for a face with this length of draw: Batesville's table (p. 4), at least the
/// workable figure of ASM 15, for a permanent mold; 1/8 in per foot for a sand pattern.
pub fn draft_need(rules: &Rules, draw_mm: f64, sand: bool) -> Result<f64, String> {
    if sand {
        let r = rules.limit("CAST-DRAFT-SAND", "in_per_ft")?;
        return Ok((r / 12.0).atan().to_degrees());
    }
    let l = |k: &str| rules.limit("CAST-DRAFT", k);
    let d = draw_mm / MM_PER_IN;
    let table = [
        (0.125, l("draw_0_125in_deg")?),
        (0.5, l("draw_0_5in_deg")?),
        (1.0, l("draw_1in_deg")?),
        (5.0, l("draw_5in_deg")?),
    ];
    let by_draw = table
        .iter()
        .find(|(up_to, _)| d <= up_to + 1e-9)
        .map_or(l("draw_12in_deg")?, |(_, deg)| *deg);
    Ok(by_draw.max(l("workable_deg")?))
}

type Group = (Vec<usize>, f64, Vec<V>, f64);

/// CAST-DRAFT or CAST-DRAFT-SAND: each face's draft (as the injection check measures it)
/// against the need for its length of draw. Faces with the same need and side are one finding
/// with one `solid.draft` step.
#[allow(clippy::too_many_arguments)]
pub fn draft(
    rules: &Rules,
    brep: &Brep,
    mesh: &Mesh,
    field: &Field,
    skip: &[usize],
    s: &Settings,
    parting: f64,
    sand: bool,
) -> Result<(Vec<Hit>, Vec<Json>), String> {
    let rule = if sand {
        "CAST-DRAFT-SAND"
    } else {
        "CAST-DRAFT"
    };
    let mut groups: BTreeMap<(i64, bool), Group> = BTreeMap::new();
    for f in &brep.faces {
        if skip.contains(&f.id) {
            continue;
        }
        let idx = field.of_face(f.id);
        let Some(a) = face_draft(field, &idx, s.pull, parting) else {
            continue;
        };
        let draw = brep.extent(f, s.pull);
        let need = draft_need(rules, draw, sand)?;
        if a >= need - 1e-6 {
            continue;
        }
        let core = is_inside(mesh, field, &idx, s.pull);
        let g = groups
            .entry(((need * 1000.0).round() as i64, core))
            .or_insert((Vec::new(), f64::MAX, Vec::new(), 0.0));
        g.0.push(f.id);
        g.1 = g.1.min(a);
        g.2.push(brep.centre(f));
        g.3 = g.3.max(draw);
    }
    let (mut hits, mut steps) = (Vec::new(), Vec::new());
    for ((need, core), (faces, least, points, draw)) in groups {
        let need = need as f64 / 1000.0;
        let step = draft_step(brep, &faces, need, s.pull, parting);
        let side = if core {
            "inside (core)"
        } else {
            "outside (cavity)"
        };
        let at = middle(&points);
        hits.push(hit(
            rules,
            HitSpec {
                rule,
                severity: None,
                what: format!(
                    "{side} faces {} have {least:.2} deg of draft along {}",
                    face_list(&faces),
                    label(s.pull)
                ),
                detail: format!("faces {} near {}", face_list(&faces), p3(at)),
                measure: Some((
                    format!("{least:.2} deg"),
                    format!("at least {need} deg for a draw of {draw:.1} mm"),
                )),
                extra: if sand {
                    "1/8 in per foot of draw.".into()
                } else {
                    format!("For a draw of {draw:.1} mm the table gives {need} deg, at least the 3 deg that ASM 15 calls workable; the larger figure is taken for inside and outside faces alike.")
                },
                first_fix: Some(Suggestion {
                    fix: format!(
                        "Add draft to {need} deg about the parting plane; SolidCraft step: {step}"
                    ),
                    trade_off: "The faces lean by the draft angle; a face that must stay square is machined after casting.".into(),
                    confidence: Confidence::Sure,
                }),
                faces,
                at,
            },
        ));
        steps.push(step);
    }
    Ok((hits, steps))
}

/// CAST-CORED-HOLE: a hole under 1/4 in is drilled, not cored (ASM 15); a cored hole needs the
/// draft of Batesville's table for its size (p. 5), the next size at or above its diameter.
pub fn cored_holes(
    rules: &Rules,
    field: &Field,
    holes: &[CylGroup],
    s: &Settings,
    parting: f64,
) -> Result<Vec<Hit>, String> {
    let l = |k: &str| rules.limit("CAST-CORED-HOLE", k);
    let least = l("min_dia_in")?;
    let table = [
        (0.25, l("dia_0_25in_deg")?),
        (0.5, l("dia_0_5in_deg")?),
        (1.0, l("dia_1in_deg")?),
    ];
    let big = l("dia_2in_deg")?;
    let mut out = Vec::new();
    for g in holes {
        let d = 2.0 * g.radius;
        let d_in = d / MM_PER_IN;
        let place = format!("faces {} near {}", face_list(&g.faces), p3(g.centre));
        if d_in < least - 1e-9 {
            out.push(hit(
                rules,
                HitSpec {
                    rule: "CAST-CORED-HOLE",
                    severity: None,
                    what: format!(
                        "the hole of {d:.2} mm at faces {} is too small to core",
                        face_list(&g.faces)
                    ),
                    detail: place,
                    measure: Some((
                        format!("diameter {d:.2} mm"),
                        format!("at least {:.1} mm ({least} in)", least * MM_PER_IN),
                    )),
                    extra: "Drill it after casting, or core it at 1/4 in and machine it to size."
                        .into(),
                    first_fix: None,
                    faces: g.faces.clone(),
                    at: g.centre,
                },
            ));
            continue;
        }
        let need = table
            .iter()
            .find(|(up_to, _)| d_in <= up_to + 1e-9)
            .map_or(big, |(_, deg)| *deg);
        let idx: Vec<usize> = g.faces.iter().flat_map(|f| field.of_face(*f)).collect();
        let Some(a) = face_draft(field, &idx, s.pull, parting) else {
            continue;
        };
        if a >= need - 1e-6 {
            continue;
        }
        out.push(hit(
            rules,
            HitSpec {
                rule: "CAST-CORED-HOLE",
                severity: None,
                what: format!(
                    "the cored hole of {d:.2} mm at faces {} has {a:.2} deg of draft",
                    face_list(&g.faces)
                ),
                detail: place,
                measure: Some((
                    format!("{a:.2} deg"),
                    format!("at least {need} deg for a hole of {d_in:.2} in"),
                )),
                extra: String::new(),
                first_fix: None,
                faces: g.faces.clone(),
                at: g.centre,
            },
        ));
    }
    Ok(out)
}

/// The wall limits of a process, thinnest first: (materials.json key, severity below it).
fn wall_keys(process: &str) -> &'static [(&'static str, Severity)] {
    match process {
        "gravity-permanent" => &[
            ("wall_permanent_asm", Severity::WillFail),
            ("wall_permanent", Severity::Costly),
        ],
        "gravity-sand" => &[("wall_sand", Severity::Costly)],
        "gravity-plaster" => &[("wall_plaster", Severity::Costly)],
        _ => &[("wall_gravity", Severity::Costly)],
    }
}

/// CAST-WALL: the thinnest face wall against the metal's minimum for the process. Below the
/// smallest limit the severity is that limit's; with no limit from a source, a note says so.
pub fn wall(
    rules: &Rules,
    brep: &Brep,
    field: &Field,
    process: &str,
    row: &Row,
    thinnest: Option<f64>,
) -> Vec<Hit> {
    let Some(t) = thinnest else {
        return Vec::new();
    };
    let keys = wall_keys(process);
    let mut lims: Vec<(f64, Severity, &Value)> = keys
        .iter()
        .filter_map(|(k, sev)| known(row, k).and_then(|v| mm(v).map(|x| (x, *sev, v))))
        .collect();
    lims.sort_by(|a, b| a.0.total_cmp(&b.0));
    let (lo, hi) = brep.bbox();
    let centre = scale(add(lo, hi), 0.5);
    if lims.is_empty() {
        let open = keys
            .first()
            .and_then(|(k, _)| row.values.get(*k))
            .and_then(|v| v.open.clone())
            .map_or(String::new(), |q| format!(" ({q})"));
        return vec![hit(
            rules,
            HitSpec {
                rule: "CAST-WALL",
                severity: Some(Severity::Note),
                what: format!(
                    "not known: no source gives the least wall of {} for {process}{open}; the thinnest wall is {t:.2} mm, so a trial pour decides",
                    row.name
                ),
                detail: format!("whole part, centre {}", p3(centre)),
                measure: None,
                extra: String::new(),
                first_fix: None,
                faces: Vec::new(),
                at: centre,
            },
        )];
    }
    let Some((lim, sev, v)) = lims.into_iter().find(|(l, ..)| t < l - 1e-6) else {
        return Vec::new();
    };
    let faces: Vec<usize> = brep
        .faces
        .iter()
        .filter(|f| face_wall(field, f.id).is_some_and(|w| w < lim - 1e-6))
        .map(|f| f.id)
        .collect();
    let at = middle(
        &faces
            .iter()
            .filter_map(|f| brep.faces.get(*f))
            .map(|f| brep.centre(f))
            .collect::<Vec<_>>(),
    );
    vec![hit(
        rules,
        HitSpec {
            rule: "CAST-WALL",
            severity: Some(sev),
            what: format!(
                "faces {} are {t:.2} mm thick, under the {lim:.2} mm that {} needs for {process}",
                face_list(&faces),
                row.name
            ),
            detail: format!("faces {} near {}", face_list(&faces), p3(at)),
            measure: Some((
                format!("wall {t:.2} mm"),
                format!("at least {lim:.2} mm ({})", cite(rules, v)),
            )),
            extra: String::new(),
            first_fix: None,
            faces,
            at,
        },
    )]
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

pub use crate::cast_notes::notes;
