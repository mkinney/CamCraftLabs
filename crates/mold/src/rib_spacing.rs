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

/// The stretch along `r` that ribs `r` and `o` share, when they are parallel, stand on one
/// level and overlap along their length.
fn shared(brep: &Brep, r: &Rib, o: &Rib) -> Option<(f64, f64)> {
    if dot(r.normal, o.normal).abs() < 0.999 || !same_level(brep, r.base, o.base) {
        return None;
    }
    let (a, b) = (
        span(brep, r.sides[0], r.along),
        span(brep, o.sides[0], r.along),
    );
    let (lo, hi) = (a.0.max(b.0), a.1.min(b.1));
    (hi - lo > 1e-6).then_some((lo, hi))
}

/// The offset of rib `o`'s middle plane from rib `r`'s along `r`'s side normal.
fn offset(r: &Rib, o: &Rib) -> f64 {
    dot(sub(o.at, r.at), r.normal)
}

/// True when the stretches `k` together cover the whole stretch `(lo, hi)`.
fn covers(mut k: Vec<(f64, f64)>, (lo, hi): (f64, f64)) -> bool {
    k.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut at = lo;
    for (a, b) in k {
        if a > at + 1e-6 {
            return false;
        }
        at = at.max(b);
    }
    at >= hi - 1e-6
}

/// Neighbouring ribs closer than 3 x the wall: under 2 x is costly (the rule's severity), from
/// 2 to 3 x a note. Which end of Malloy's 2-3 x range is which is our own choice.
pub fn check(rules: &Rules, brep: &Brep, ribs: &[Rib], nominal: f64) -> Result<Vec<Hit>, String> {
    let least = rules.limit("MOLD-RIB", "spacing_ratio")?;
    let note = rules.limit("MOLD-RIB", "spacing_note_ratio")?;
    let mut out = Vec::new();
    for (i, r) in ribs.iter().enumerate() {
        for o in &ribs[i + 1..] {
            let Some(run) = shared(brep, r, o) else {
                continue;
            };
            let d = offset(r, o);
            // only neighbours: ribs in between must stand over the whole shared stretch
            let between = covers(
                ribs.iter()
                    .filter_map(|k| {
                        let e = offset(r, k);
                        let (a, b) = shared(brep, r, k)?;
                        let (a, b) = (a.max(run.0), b.min(run.1));
                        // a rib outside the shared stretch clips to nothing: leave it out
                        (e * d > 0.0 && e.abs() < d.abs() - 1e-6 && b - a > 1e-6).then_some((a, b))
                    })
                    .collect(),
                run,
            );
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

#[cfg(test)]
mod tests {
    use super::*;
    use machinability::brep::Face;

    fn face(id: usize, normal: V, xs: (f64, f64)) -> Face {
        Face {
            id,
            kind: "plane".into(),
            area: 1.0,
            normal,
            origin: None,
            axis: None,
            radius: None,
            concave: None,
            vertices: vec![[xs.0, 0.0, 0.0], [xs.1, 0.0, 0.0]],
            triangles: vec![],
        }
    }

    /// Ribs as (y, x-range) along x on one base face; returns the number of findings.
    fn count(spec: &[(f64, (f64, f64))]) -> usize {
        let rules = crate::rules::rules().expect("rules");
        let mut faces = vec![face(0, [0.0, 0.0, 1.0], (-50.0, 50.0))];
        let mut ribs = Vec::new();
        for (i, (y, xs)) in spec.iter().enumerate() {
            faces.push(face(i + 1, [0.0, 1.0, 0.0], *xs));
            ribs.push(Rib {
                sides: [i + 1, i + 1],
                base: 0,
                bases: vec![0],
                thickness: 1.0,
                height: 5.0,
                length: xs.1 - xs.0,
                at: [(xs.0 + xs.1) / 2.0, *y, 0.0],
                normal: [0.0, 1.0, 0.0],
                along: [1.0, 0.0, 0.0],
            });
        }
        let brep = Brep {
            volume: 1.0,
            faces,
            edges: vec![],
        };
        check(&rules, &brep, &ribs, 2.0).expect("check").len()
    }

    #[test]
    fn a_rib_over_the_whole_shared_stretch_hides_the_far_pair() {
        let full = (-15.0, 15.0);
        // r/k and k/o only: r/o has k between
        assert_eq!(count(&[(0.0, full), (3.0, full), (1.5, full)]), 2);
    }

    #[test]
    fn a_staggered_rib_outside_the_shared_stretch_hides_nothing() {
        // k stands at x 5..15, r and o share x -15..-5: r/o stays
        let n = count(&[
            (0.0, (-15.0, 15.0)),
            (3.0, (-15.0, -5.0)),
            (1.5, (5.0, 15.0)),
        ]);
        assert_eq!(n, 2);
    }

    #[test]
    fn a_rib_over_part_of_the_stretch_leaves_the_rest_exposed() {
        let n = count(&[
            (0.0, (-15.0, 15.0)),
            (3.0, (-15.0, 15.0)),
            (1.5, (-15.0, 0.0)),
        ]);
        assert_eq!(n, 3);
    }

    #[test]
    fn a_rib_outside_the_stretch_does_not_undo_a_full_cover() {
        // k covers r/o's shared stretch x -15..-5; q (x 5..15) is outside it
        let n = count(&[
            (0.0, (-15.0, 15.0)),
            (3.0, (-15.0, -5.0)),
            (1.0, (-15.0, -5.0)),
            (2.0, (5.0, 15.0)),
        ]);
        // r/k, k/o and r/q; never r/o
        assert_eq!(n, 3);
    }
}
