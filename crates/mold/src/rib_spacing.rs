//! Rib spacing (MOLD-RIB, CamCraftLabs#568): two neighbouring parallel ribs on one level whose
//! lengths overlap are compared, centre to centre, with 2 and 3 x the nominal wall.
//! Provenance: our own geometry; the limits are in data/mold/rules.json (MOLD-RIB, Malloy
//! Figure 4.33: ribs 2-3 x the wall apart).

use crate::hit::{Hit, HitSpec, face_list, hit, p3};
use crate::ribs::Rib;
use crate::rules::Rules;
use crate::topo::middle;
use findings::{Confidence, Severity, Suggestion};
use machinability::brep::Brep;
use machinability::geom::{V, dot, sub};

/// The span of face `f` along `d`.
fn span(brep: &Brep, f: usize, d: V) -> (f64, f64) {
    brep.faces.get(f).map_or((0.0, 0.0), |f| {
        f.vertices.iter().fold((f64::MAX, f64::MIN), |(a, b), v| {
            (a.min(dot(*v, d)), b.max(dot(*v, d)))
        })
    })
}

/// True when the bases of two ribs lie in one plane (one face, or a face split in two).
fn same_level(brep: &Brep, a: usize, b: usize) -> bool {
    match (brep.faces.get(a), brep.faces.get(b)) {
        (Some(a), Some(b)) => {
            dot(a.normal, b.normal) > 0.999
                && dot(sub(brep.centre(a), brep.centre(b)), a.normal).abs() < 1e-3
        }
        _ => false,
    }
}

/// The offset of rib `o`'s middle plane from rib `r`'s along `r`'s side normal, when the two
/// are parallel, stand on one level and overlap along their length.
fn beside(brep: &Brep, r: &Rib, o: &Rib) -> Option<f64> {
    if dot(r.normal, o.normal).abs() < 0.999 || !same_level(brep, r.base, o.base) {
        return None;
    }
    let (a, b) = (
        span(brep, r.sides[0], r.along),
        span(brep, o.sides[0], r.along),
    );
    (a.1.min(b.1) - a.0.max(b.0) > 1e-6).then(|| dot(sub(o.at, r.at), r.normal))
}

/// Neighbouring ribs closer than 3 x the wall: under 2 x is costly (the rule's severity), from
/// 2 to 3 x a note. Which end of Malloy's 2-3 x range is which is our own choice.
pub fn check(rules: &Rules, brep: &Brep, ribs: &[Rib], nominal: f64) -> Result<Vec<Hit>, String> {
    let least = rules.limit("MOLD-RIB", "spacing_ratio")?;
    let note = rules.limit("MOLD-RIB", "spacing_note_ratio")?;
    let mut out = Vec::new();
    for (i, r) in ribs.iter().enumerate() {
        for o in &ribs[i + 1..] {
            let Some(d) = beside(brep, r, o) else {
                continue;
            };
            // only neighbours: no rib in between
            let between = ribs.iter().any(|k| {
                beside(brep, r, k).is_some_and(|e| e * d > 0.0 && e.abs() < d.abs() - 1e-6)
            });
            let d = d.abs();
            if between || d >= note * nominal - 1e-6 {
                continue;
            }
            let (severity, ratio) = if d < least * nominal - 1e-6 {
                (None, least)
            } else {
                (Some(Severity::Note), note)
            };
            let faces = vec![r.sides[0], r.sides[1], o.sides[0], o.sides[1]];
            let at = middle(&[r.at, o.at]);
            out.push(hit(
                rules,
                HitSpec {
                    rule: "MOLD-RIB",
                    severity,
                    what: format!(
                        "ribs {} and {} are {d:.2} mm apart, centre to centre",
                        face_list(&r.sides),
                        face_list(&o.sides)
                    ),
                    detail: format!("faces {} near {}", face_list(&faces), p3(at)),
                    measure: Some((
                        format!("centre distance {d:.2} mm"),
                        format!("at least {:.2} mm ({ratio} x the wall)", ratio * nominal),
                    )),
                    extra: format!(
                        "Malloy puts parallel ribs 2 to 3 x the nominal wall apart, centre to centre (Figure 4.33). Under {least} x is reported as costly and from {least} to {note} x as a note: that split is our own choice. The ribs are {:.2} and {:.2} mm thick; the nominal wall is {nominal:.2} mm.",
                        r.thickness, o.thickness
                    ),
                    first_fix: Some(Suggestion {
                        fix: format!(
                            "Space the ribs at least {:.2} mm apart centre to centre ({note} x the wall), or use fewer ribs.",
                            note * nominal
                        ),
                        trade_off: "Fewer or wider-spaced ribs stiffen the part less.".into(),
                        confidence: Confidence::Sure,
                    }),
                    faces,
                    at,
                },
            ));
        }
    }
    Ok(out)
}
