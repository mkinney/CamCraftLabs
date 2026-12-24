//! MOLD-WALL-VAR (CamCraftLabs#1100): a ledge on the inside of a part is no main wall. The part goes
//! on past three of its sides too, as past the floor of a notch: the wall behind it and the walls it
//! runs into at its ends.
//! Provenance: our own test geometry, after the review of CamCraftLabs#1118 at a65341d1.
#[allow(dead_code)] // The rims and beads are for `wall_var_rim.rs`.
mod rim_parts;

use machinability::brep::Brep;
use mold::Settings;
use rim_parts::{ledged_box, shouldered_cup};

/// The runs of `part` that give a MOLD-WALL-VAR finding, each with its measured text.
fn findings(name: &str, part: &Brep) -> Vec<String> {
    let mut found = Vec::new();
    for material in ["pp", "abs"] {
        for spacing in [1.0, 0.5] {
            let s = Settings {
                material: material.into(),
                spacing,
                ..Settings::default()
            };
            let c = mold::check("part", part, &s).expect("check");
            let of_rule = c.report.findings.iter();
            for f in of_rule.filter(|f| f.rule_id == "MOLD-WALL-VAR") {
                let text = f.why.measured.clone().unwrap_or_default();
                found.push(format!("{name}, {material} at {spacing}: {text}"));
            }
        }
    }
    found
}

/// `part` turned about the pull.
fn turned(mut part: Brep, degrees: f64) -> Brep {
    let (s, c) = degrees.to_radians().sin_cos();
    let turn = |v: [f64; 3]| [c * v[0] - s * v[1], s * v[0] + c * v[1], v[2]];
    for f in &mut part.faces {
        f.normal = turn(f.normal);
        for v in &mut f.vertices {
            *v = turn(*v);
        }
    }
    part
}

#[test]
fn a_ledge_round_the_inside_of_a_box_is_not_a_wall() {
    // Walls and floor 2 mm. The version at a65341d1 gave 40.0 % (1.20 to 2.00 mm) and 50.0 % (2.00
    // to 3.00 mm).
    let mut found = Vec::new();
    for ledge in [[1.2, 1.2, 3.0], [1.8, 3.0, 3.0]] {
        let part = ledged_box([30.0, 16.0, 2.0], Some(2.0), ledge);
        found.extend(findings(&format!("{ledge:?}"), &part));
        found.extend(findings(&format!("{ledge:?} turned"), &turned(part, 7.5)));
    }
    assert!(found.is_empty(), "{found:#?}");
}

#[test]
fn a_shoulder_in_a_cup_is_not_a_wall() {
    // The version at a65341d1 gave 40.1 % and 50.1 %.
    let mut found = Vec::new();
    for shoulder in [[1.2, 1.2, 4.0], [1.8, 3.0, 4.0]] {
        let part = shouldered_cup([20.0, 12.0, 2.0], shoulder);
        found.extend(findings(&format!("{shoulder:?}"), &part));
    }
    assert!(found.is_empty(), "{found:#?}");
}

#[test]
fn a_lip_at_the_foot_of_a_frame_is_not_a_wall() {
    // A frame with walls of 3 mm, open below, and a lip inside its foot that a pane rests on. The
    // face under the lip is the whole foot of the frame, wider than the wall.
    let mut found = Vec::new();
    for lip in [[1.2, 1.2, 0.0], [1.8, 1.5, 0.0], [1.8, 4.0, 0.0]] {
        let part = ledged_box([30.0, 12.0, 3.0], None, lip);
        found.extend(findings(&format!("{lip:?}"), &part));
        found.extend(findings(&format!("{lip:?} turned"), &turned(part, 7.5)));
    }
    assert!(found.is_empty(), "{found:#?}");
}
