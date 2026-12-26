//! The CAST-* rules of the casting part check (CamCraftLabs#235): draft by length of draw
//! (CAST-DRAFT, Batesville p. 4 with ASM 15's workable 3 deg; CAST-DRAFT-SAND, US Navy PDF
//! p. 28), cored holes (CAST-CORED-HOLE), the wall against the metal's minimum for the process
//! (CAST-WALL), and the notes on shrinkage, machining stock, coating and the dry, preheated mold
//! with the pour temperature (CAST-SHRINK, CAST-MACHINING, CAST-COAT, CAST-DRY).
//! Provenance: our own code; the numbers and their sources are in data/mold/rules.json and
//! materials.json.

use crate::catalog::{f1, f2, faces_near, sentences, t, tr};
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
        .map_or(t("cast_part.no_source"), |s| s.cite.as_str());
    let page = v.page.as_deref().unwrap_or("").trim();
    if is_web(c) || page.starts_with("PDF") {
        tr!("cast_part.cite.raw", cite = c, page = page)
    } else if page.contains(['-', ',']) {
        tr!("cast_part.cite.pages", cite = c, page = page)
    } else {
        tr!("cast_part.cite.page", cite = c, page = page)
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
        Some("under") => tr!("cast_part.under", value = n),
        Some("about") => tr!("cast_part.about", value = n),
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

/// The most draft of the general range for an inside face, 2 to 5 deg (eFunda, Permanent Mold
/// Casting, https://www.efunda.com/processes/metal_processing/permanent_mold.cfm, read 2026-12-26).
const INSIDE_MOST_DEG: f64 = 5.0;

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
        let Some(a) = face_draft(brep, field, &idx, s.pull, parting) else {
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
            t("cast_part.inside")
        } else {
            t("cast_part.outside")
        };
        let at = middle(&points);
        hits.push(hit(
            rules,
            HitSpec {
                rule,
                severity: None,
                what: tr!(
                    "cast_part.draft.what",
                    side = side,
                    faces = face_list(&faces),
                    least = f2(least),
                    pull = label(s.pull)
                ),
                detail: faces_near(&faces, at),
                measure: Some((
                    tr!("cast_part.deg", value = f2(least)),
                    tr!("cast_part.draft.limit", need = need, draw = f1(draw)),
                )),
                extra: if sand {
                    t("cast_part.draft.sand").into()
                } else {
                    let table = tr!("cast_part.draft.why", draw = f1(draw), need = need);
                    // Above this the table already asks for the most that the range gives.
                    let grips = core && need <= INSIDE_MOST_DEG;
                    let grip = if grips { t("cast_part.draft.grip") } else { "" };
                    sentences(&[table, grip.to_string()])
                },
                first_fix: Some(Suggestion {
                    fix: crate::catalog::draft_fix(need, &step),
                    trade_off: t("cast_part.draft.cost").into(),
                    confidence: Confidence::Sure,
                }),
                faces,
                at,
            },
        ));
        if core
            && !sand
            && need <= INSIDE_MOST_DEG
            && let Some(h) = hits.last_mut()
        {
            also_from(rules, h, "w-efunda-permanent-mold");
        }
        steps.push(step);
    }
    Ok((hits, steps))
}

/// CAST-CORED-HOLE: a hole under 1/4 in is drilled, not cored (ASM 15); a cored hole needs the
/// draft of Batesville's table for its size (p. 5), the next size at or above its diameter.
pub fn cored_holes(
    rules: &Rules,
    brep: &Brep,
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
        let place = faces_near(&g.faces, g.centre);
        if d_in < least - 1e-9 {
            out.push(hit(
                rules,
                HitSpec {
                    rule: "CAST-CORED-HOLE",
                    severity: None,
                    what: tr!(
                        "cast_part.hole.small",
                        d = f2(d),
                        faces = face_list(&g.faces)
                    ),
                    detail: place,
                    measure: Some((
                        tr!("cast_part.hole.diameter", d = f2(d)),
                        tr!(
                            "cast_part.hole.minimum",
                            mm = f1(least * MM_PER_IN),
                            inches = least
                        ),
                    )),
                    extra: t("cast_part.hole.drill").into(),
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
        let Some(a) = face_draft(brep, field, &idx, s.pull, parting) else {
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
                what: tr!(
                    "cast_part.hole.draft",
                    d = f2(d),
                    faces = face_list(&g.faces),
                    angle = f2(a)
                ),
                detail: place,
                measure: Some((
                    tr!("cast_part.deg", value = f2(a)),
                    tr!("cast_part.hole.limit", need = need, inches = f2(d_in)),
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
                what: tr!(
                    "cast_part.wall.unknown",
                    material = row.name,
                    process = process,
                    open = open,
                    wall = f2(t)
                ),
                detail: tr!("place.part", at = p3(centre)),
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
            what: tr!(
                "cast_part.wall.what",
                faces = face_list(&faces),
                wall = f2(t),
                limit = f2(lim),
                material = row.name,
                process = process
            ),
            detail: faces_near(&faces, at),
            measure: Some((
                tr!("cast_part.wall.measure", wall = f2(t)),
                tr!(
                    "cast_part.wall.limit",
                    limit = f2(lim),
                    cite = cite(rules, v)
                ),
            )),
            extra: String::new(),
            first_fix: None,
            faces,
            at,
        },
    )]
}

pub use crate::cast_notes::{also_from, machining_stock_in, notes};
