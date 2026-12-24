//! MOLD-CORE-PIN (CamCraftLabs#610): a round hole along the pull is formed by a steel pin that
//! the melt pushes sideways. Its depth against its diameter, blind (pin held at one end) or
//! through (held at both ends), against the limits of data/mold/rules.json: Ticona TDM-1 p. 62
//! (blind 3 x, 2 x under 1/2 in; through about twice that) and Bayer, Part and Mold Design
//! p. 33 (blind 3:1, through typically 6:1).
//! Provenance: our own code; the numbers and their sources are in data/mold/rules.json.

use crate::catalog::{f1, f2, faces_near, tr};
use crate::hit::{Hit, HitSpec, face_list, hit};
use crate::rules::Rules;
use findings::Severity;
use machinability::brep::Brep;
use machinability::cyl::CylGroup;
use machinability::geom::{V, dot};

/// A hole counts as along the pull when its axis is within this cosine of the pull.
const ALONG: f64 = 0.9999;

/// The limits of MOLD-CORE-PIN, read from the rule table.
struct Limits {
    blind: f64,
    blind_small: f64,
    small_dia: f64,
    through: f64,
    through_note: f64,
}

fn limits(rules: &Rules) -> Result<Limits, String> {
    let l = |k: &str| rules.limit("MOLD-CORE-PIN", k);
    Ok(Limits {
        blind: l("blind_ratio")?,
        blind_small: l("blind_small_ratio")?,
        small_dia: l("small_dia_mm")?,
        through: l("through_ratio")?,
        through_note: l("through_small_note_ratio")?,
    })
}

/// What one hole gives: the severity and the limit it passes, or None within the limits.
fn judge(lim: &Limits, d: f64, ratio: f64, blind: bool) -> Option<(Severity, f64)> {
    let small = d < lim.small_dia - 1e-9;
    let over = |x: f64| ratio > x + 1e-6;
    if blind {
        let max = if small { lim.blind_small } else { lim.blind };
        return over(max).then_some((Severity::Costly, max));
    }
    if over(lim.through) {
        Some((Severity::Costly, lim.through))
    } else if small && over(lim.through_note) {
        Some((Severity::Note, lim.through_note))
    } else {
        None
    }
}

pub fn run(p: &crate::checks::Part) -> Result<Vec<Hit>, String> {
    let holes: Vec<CylGroup> = machinability::cyl::groups(p.brep)
        .into_iter()
        .filter(|g| g.is_hole())
        .collect();
    check(p.rules, p.brep, &holes, p.settings.pull)
}

/// MOLD-CORE-PIN for each hole along the pull. `holes` are the round holes of the part
/// (`cyl::groups` filtered by `is_hole`); a hole across the pull is a side action's core and is
/// not judged here.
pub fn check(rules: &Rules, brep: &Brep, holes: &[CylGroup], pull: V) -> Result<Vec<Hit>, String> {
    let lim = limits(rules)?;
    let mut out = Vec::new();
    for g in holes {
        let d = 2.0 * g.radius;
        if !(d.is_finite() && d > 0.0 && g.depth.is_finite()) || dot(g.axis, pull).abs() < ALONG {
            continue;
        }
        let ratio = g.depth / d;
        let blind = machinability::holes::is_blind(brep, g);
        let Some((severity, max)) = judge(&lim, d, ratio, blind) else {
            continue;
        };
        let size = if d < lim.small_dia - 1e-9 {
            tr!("core_pin.under", d = lim.small_dia)
        } else {
            tr!("core_pin.from", d = lim.small_dia)
        };
        let (what, limit) = if blind {
            ("core_pin.blind.what", "core_pin.blind.limit")
        } else {
            ("core_pin.through.what", "core_pin.through.limit")
        };
        let extra = if blind {
            tr!("core_pin.blind.why", size = size, max = max)
        } else if severity == Severity::Note {
            tr!(
                "core_pin.through.note",
                d = lim.small_dia,
                max = max,
                through = lim.through
            )
        } else {
            tr!("core_pin.through.why", max = max)
        };
        out.push(hit(
            rules,
            HitSpec {
                rule: "MOLD-CORE-PIN",
                severity: Some(severity),
                what: tr!(
                    what,
                    d = f2(d),
                    depth = f1(g.depth),
                    faces = face_list(&g.faces),
                    ratio = f1(ratio)
                ),
                detail: faces_near(&g.faces, g.centre),
                measure: Some((
                    tr!("core_pin.measure", ratio = f1(ratio)),
                    tr!(limit, max = max, size = size),
                )),
                extra,
                first_fix: None,
                faces: g.faces.clone(),
                at: g.centre,
            },
        ));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIM: Limits = Limits {
        blind: 3.0,
        blind_small: 2.0,
        small_dia: 12.7,
        through: 6.0,
        through_note: 4.0,
    };

    #[test]
    fn the_examples_of_the_issue_are_judged_as_it_says() {
        // Blind D4 x 12: 3 x, over the small limit of 2 x.
        assert_eq!(judge(&LIM, 4.0, 3.0, true), Some((Severity::Costly, 2.0)));
        // Blind D4 x 8 and D16 x 40 pass.
        assert_eq!(judge(&LIM, 4.0, 2.0, true), None);
        assert_eq!(judge(&LIM, 16.0, 2.5, true), None);
        // Through D3 x 24 (8 x) costs; D8 x 24 (3 x) passes.
        assert_eq!(judge(&LIM, 3.0, 8.0, false), Some((Severity::Costly, 6.0)));
        assert_eq!(judge(&LIM, 8.0, 3.0, false), None);
    }

    #[test]
    fn the_diameter_of_12_7_mm_takes_the_large_limits() {
        // "12.7 mm or more" (d == small_dia) is large; just under it is small.
        assert_eq!(judge(&LIM, 12.7, 3.5, true), Some((Severity::Costly, 3.0)));
        assert_eq!(judge(&LIM, 12.7, 2.5, true), None);
        assert_eq!(judge(&LIM, 12.69, 2.5, true), Some((Severity::Costly, 2.0)));
        assert_eq!(judge(&LIM, 12.7, 5.0, false), None);
        assert_eq!(judge(&LIM, 12.69, 5.0, false), Some((Severity::Note, 4.0)));
    }

    fn face(id: usize, kind: &str, normal: V, vertices: Vec<V>) -> machinability::brep::Face {
        machinability::brep::Face {
            tolerance: 0.0,
            id,
            kind: kind.into(),
            area: 1.0,
            normal,
            origin: None,
            axis: None,
            radius: None,
            concave: None,
            vertices,
            triangles: Vec::new(),
        }
    }

    fn edge(faces: Vec<usize>, mid: V) -> machinability::brep::Edge {
        machinability::brep::Edge {
            faces,
            line: false,
            a: mid,
            b: mid,
            mid,
            normals: None,
        }
    }

    /// A D4 hole along +Z from z = 0 (the floor) to z = 12 (the mouth), as one wall face (id 0).
    /// The floor is a torus fillet of 0.5 mm (id 2) and a flat disc of D3 (id 3); the mouth is
    /// the top (id 1). `through` replaces the floor with a bottom face that opens outward.
    fn filleted_hole(through: bool) -> (Brep, CylGroup) {
        let mut wall = face(
            0,
            "cylinder",
            [-1.0, 0.0, 0.0],
            vec![[2.0, 0.0, 0.0], [2.0, 0.0, 12.0]],
        );
        wall.axis = Some([0.0, 0.0, 1.0]);
        wall.origin = Some([0.0, 0.0, 0.0]);
        wall.radius = Some(2.0);
        wall.concave = Some(true);
        wall.area = 2.0 * std::f64::consts::PI * 12.0;
        let top = face(
            1,
            "plane",
            [0.0, 0.0, 1.0],
            vec![[2.0, 0.0, 12.0], [9.0, 0.0, 12.0]],
        );
        let mut faces = vec![wall, top];
        let mut edges = vec![edge(vec![0, 1], [-2.0, 0.0, 12.0])];
        if through {
            faces.push(face(
                2,
                "plane",
                [0.0, 0.0, -1.0],
                vec![[2.0, 0.0, 0.0], [9.0, 0.0, 0.0]],
            ));
        } else {
            faces.push(face(
                2,
                "torus",
                [0.0, 0.0, 1.0],
                vec![[2.0, 0.0, 0.5], [1.5, 0.0, 0.0]],
            ));
            faces.push(face(
                3,
                "plane",
                [0.0, 0.0, 1.0],
                vec![[1.5, 0.0, 0.0], [0.0, 0.0, 0.0]],
            ));
        }
        edges.push(edge(vec![0, 2], [-2.0, 0.0, 0.0]));
        let brep = Brep {
            volume: 1.0,
            faces,
            edges,
        };
        let g = machinability::cyl::groups(&brep).remove(0);
        (brep, g)
    }

    #[test]
    fn a_hole_with_a_filleted_floor_is_blind_and_a_through_hole_is_not() {
        // The issue's D4 x 12 with a 0.5 mm fillet: the flat part is 44 % short of the disc and
        // the fillet is not a plane or a cone. It must still read as blind (limit 2 x, 3 x deep).
        let (brep, g) = filleted_hole(false);
        assert!((g.depth - 12.0).abs() < 1e-9, "{}", g.depth);
        assert!(machinability::holes::is_blind(&brep, &g));
        let (brep, g) = filleted_hole(true);
        assert!(!machinability::holes::is_blind(&brep, &g));
    }

    #[test]
    fn a_small_through_hole_between_four_and_six_is_a_note_and_a_large_one_passes() {
        assert_eq!(judge(&LIM, 5.0, 5.0, false), Some((Severity::Note, 4.0)));
        assert_eq!(judge(&LIM, 13.0, 5.0, false), None);
        assert_eq!(judge(&LIM, 13.0, 3.5, true), Some((Severity::Costly, 3.0)));
    }
}
