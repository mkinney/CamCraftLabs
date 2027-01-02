//! Bored-hole reach and axial chip room; provenance: Bralla, Design for Manufacturability Handbook,
//! 2nd ed., pp. 4.47, 4.52-4.53 (read in CamCraftLabs#589); our own geometry and severity choices.

use crate::brep::Brep;
use crate::cyl::CylGroup;
use crate::geom::{Mesh, dot, len, scale, sub};
use crate::rules::{Hit, HitSpec, Rules, THROUGH_HOLE, hit_with, p3};
use crate::text::{f2, sentences, tr};
use crate::{holes, settings::Settings, through};
use findings::Severity;

pub const RULE: &str = "MACH-HOLE-BORE";
/// Largest drill in holes::common_sizes, mm; the half-mm series ends at 32 mm.
pub const LARGEST_DRILL: f64 = 32.0;
const REACH: f64 = 5.0;
const ROOM: f64 = 0.25;
const EPS: f64 = 1e-4;

pub fn applies(g: &CylGroup, s: &Settings) -> bool {
    let d = 2.0 * g.radius;
    d > LARGEST_DRILL || !holes::is_common_size(d) || declared(g, s)
}

fn declared(g: &CylGroup, s: &Settings) -> bool {
    g.faces.iter().any(|id| s.bored_holes.contains(id))
}

pub fn validate(b: &Brep, s: &Settings) -> Result<(), String> {
    let groups = crate::cyl::groups(b);
    for id in &s.bored_holes {
        if !groups.iter().any(|g| g.is_hole() && g.faces.contains(id)) {
            return Err(tr!("bore.not_a_hole", face = id));
        }
    }
    Ok(())
}

/// End faces that close the full-diameter wall: an inward-facing floor/shoulder or a
/// coaxial cone that narrows towards its tip. An opening countersink is not a bottom.
fn bottoms(b: &Brep, g: &CylGroup) -> Vec<(usize, f64)> {
    let mut out = Vec::new();
    for e in &b.edges {
        let [a, c] = e.faces.as_slice() else {
            continue;
        };
        let other = match (g.faces.contains(a), g.faces.contains(c)) {
            (true, false) => *c,
            (false, true) => *a,
            _ => continue,
        };
        let Some(f) = b.faces.get(other) else {
            continue;
        };
        let t = dot(sub(e.mid, g.centre), g.axis);
        if (t.abs() - g.depth / 2.0).abs() > 1e-3 * (1.0 + g.depth) {
            continue;
        }
        let sign = t.signum();
        let closes = match f.kind.as_str() {
            "plane" => dot(f.normal, g.axis) * sign < -0.9999,
            "cone" => {
                f.axis.is_some_and(|a| dot(a, g.axis).abs() > 0.9999)
                    && f.vertices.iter().any(|v| {
                        let d = sub(*v, g.centre);
                        let r = len(sub(d, scale(g.axis, dot(d, g.axis))));
                        r < g.radius - EPS && dot(d, g.axis) * sign > g.depth / 2.0
                    })
            }
            _ => false,
        };
        if closes && !out.contains(&(other, sign)) {
            out.push((other, sign));
        }
    }
    out
}

/// True when the finding offers the rule's through-hole fix: the check found a square exit for it.
/// The fix is known by its condition, and its words are read in the user's language, as the
/// finding has them.
pub fn offers_through(f: &findings::Finding) -> Result<bool, String> {
    offers_through_in(&crate::data_texts::RULE, crate::text::language(), f)
}

/// [`offers_through`] for a finding whose texts are in `language` of `texts`' catalogs.
pub fn offers_through_in(
    texts: &findings::data_text::DataTexts,
    language: &str,
    f: &findings::Finding,
) -> Result<bool, String> {
    let Some((_, json)) = crate::collected::RULES.iter().find(|(id, _)| *id == RULE) else {
        return Ok(false);
    };
    let rule: crate::rules::Rule = texts
        .parse(language, RULE, json)
        .map_err(|e| tr!("data.rule", rule = RULE, error = e))?;
    Ok(rule
        .suggestions
        .iter()
        .filter(|g| g.when.as_deref() == Some(THROUGH_HOLE))
        .any(|g| f.suggestions.iter().any(|s| s.fix == g.fix)))
}

pub fn check(r: &Rules, b: &Brep, mesh: &Mesh, g: &CylGroup, s: &Settings) -> Vec<Hit> {
    let d = 2.0 * g.radius;
    if !applies(g, s) {
        return Vec::new();
    }
    let mut out = Vec::new();
    let spec = |severity, what, measure, extra, faces| HitSpec {
        rule: RULE,
        severity: Some(severity),
        what,
        detail: tr!("hole.at", d = f2(d), at = p3(g.centre)),
        measure: Some(measure),
        extra,
        faces,
        at: g.centre,
    };
    if g.depth > REACH * d + EPS {
        out.push(hit_with(
            r,
            spec(
                Severity::Costly,
                tr!("bore.long.what", d = f2(d), length = f2(g.depth)),
                (format!("{:.2} x D", g.depth / d), "5 x D".into()),
                tr!("bore.long.why"),
                g.faces.clone(),
            ),
            &[],
        ));
    }
    for (floor, sign) in bottoms(b, g) {
        // First material on the axis, starting in the hole: flat floor gives zero, a cone
        // gives its tip depth, a smaller coaxial pilot gives the room below the shoulder.
        // Starting at the centre avoids jumping through thin floors with an epsilon.
        let direction = scale(g.axis, sign);
        let room = mesh
            .hit(g.centre, direction)
            .map(|(t, _)| (t - g.depth / 2.0).max(0.0));
        // A ray along the axis that meets nothing leaves the part through an opening: the
        // hole is open below its floor, as a counterbore over a smaller through hole is,
        // and the boring has its chip room however small the hole at the floor is
        // (CamCraftLabs#1640). Only a mesh that carries the floor face can show this:
        // an empty mesh proves nothing and keeps the "could not be measured" finding.
        if room.is_none() && mesh.tris.iter().any(|t| t.face == floor) {
            continue;
        }
        if room.is_some_and(|room| room + EPS >= ROOM * d) {
            continue;
        }
        let exit = (b.faces[floor].kind == "plane")
            .then(|| through::exit(b, mesh, g, floor))
            .flatten()
            .filter(|e| e.floor < s.max_through_floor_ratio * d);
        let met = if exit.is_some() {
            vec![THROUGH_HOLE]
        } else {
            vec![]
        };
        let measured = room.map_or_else(
            || tr!("bore.blind.no_measure"),
            |x| tr!("bore.blind.measure", room = f2(x)),
        );
        let extra = exit.map_or_else(String::new, |e| {
            tr!("bore.through", face = e.face, floor = f2(e.floor))
        });
        out.push(hit_with(
            r,
            spec(
                if declared(g, s) {
                    Severity::Costly
                } else {
                    Severity::Note
                },
                tr!("bore.blind.what", d = f2(d)),
                (measured, tr!("bore.blind.limit", room = f2(ROOM * d))),
                sentences(&[tr!("bore.blind.why"), extra]),
                g.faces.iter().copied().chain([floor]).collect(),
            ),
            &met,
        ));
    }
    out
}
