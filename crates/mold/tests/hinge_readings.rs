//! The readings of a marked living hinge (MOLD-HINGE, CamCraftLabs#626): the land on a turned
//! part, the readings of a hinge that passes, two marks of one web, and the suggested gate, which
//! keeps away from a marked hinge. The parts are the strips of tests/hinges.rs.

mod common;

use common::data;
use machinability::brep::Brep;
use mold::{Check, Settings};

fn part(name: &str) -> Brep {
    let path = data(&format!("test-parts/{name}.brep.json"));
    let text = std::fs::read_to_string(path).expect("part");
    Brep::from_json(&text).expect("brep")
}

/// The flat floor of the groove, the one side of the web.
fn floor(b: &Brep) -> usize {
    let at = |v: &[f64; 3]| (v[1] - 0.4).abs() < 1e-6;
    let f = b
        .faces
        .iter()
        .find(|f| f.kind == "plane" && f.normal[1] > 0.99 && f.vertices.iter().all(at));
    f.expect("floor").id
}

/// The flat bottom of the strip, the other side of the web.
fn bottom(b: &Brep) -> usize {
    let f = b
        .faces
        .iter()
        .find(|f| f.kind == "plane" && f.normal[1] < -0.99);
    f.expect("bottom").id
}

fn marked(hinges: Vec<Vec<usize>>) -> Settings {
    Settings {
        hinges,
        ..Settings::default()
    }
}

fn count(c: &Check, rule: &str) -> usize {
    let of = c.report.findings.iter().filter(|f| f.rule_id == rule);
    of.count()
}

/// The part turned about Y, the normal of the web, by `deg`.
fn turned(mut b: Brep, deg: f64) -> Brep {
    let (s, c) = deg.to_radians().sin_cos();
    let turn = |v: &mut [f64; 3]| *v = [c * v[0] + s * v[2], v[1], c * v[2] - s * v[0]];
    for f in &mut b.faces {
        f.vertices.iter_mut().for_each(turn);
        turn(&mut f.normal);
        f.axis.iter_mut().for_each(turn);
        f.origin.iter_mut().for_each(turn);
    }
    b
}

#[test]
fn the_land_does_not_depend_on_how_the_part_is_turned() {
    // The reviews of #669: turned by 0.5 degrees, the land of 0.8 mm read as 1.32 mm and passed.
    for (name, land, findings) in [("hinge_short", "0.80 mm", 1), ("hinge_ok", "1.50 mm", 0)] {
        let s = marked(vec![vec![floor(&part(name))]]);
        for deg in [0.0, 0.5, 0.013, 12.3456, 45.0, 89.5] {
            let c = mold::check(name, &turned(part(name), deg), &s).expect("check");
            assert_eq!(c.hinges[0].readings[1].measured, land, "{name} {deg}");
            assert_eq!(count(&c, "MOLD-HINGE"), findings, "{name} {deg}");
        }
    }
}

#[test]
fn the_check_gives_the_readings_of_a_hinge_that_passes_too() {
    let b = part("hinge_ok");
    let mut s = marked(vec![vec![floor(&b)]]);
    s.gates.push([15.0, 0.0, 30.0]);
    let c = mold::check("hinge_ok", &b, &s).expect("check");
    // The flat face of the web alone is a whole mark: no wall finding is left.
    for rule in ["MOLD-HINGE", "MOLD-WALL", "MOLD-THICK"] {
        assert_eq!(count(&c, rule), 0, "{rule}");
    }
    let got: Vec<String> = c.hinges[0]
        .readings
        .iter()
        .map(|r| format!("{} {} ({})", r.what, r.measured, r.limit))
        .collect();
    assert_eq!(
        got,
        [
            "web 0.40 mm (0.38 to 0.51 mm)",
            "land 1.50 mm (at least 1.20 mm)",
            "shoulder radius 0.50 mm (at least 0.38 mm)",
            "gate distance 14.26 mm (at least 1.50 mm)",
        ]
    );
    // Without a mark the JSON of a check has no such field.
    let plain = mold::check("hinge_ok", &b, &Settings::default()).expect("check");
    let json = serde_json::to_value(&plain).expect("json");
    assert!(json.get("hinges").is_none());
}

#[test]
fn the_two_sides_of_one_web_are_one_hinge() {
    let b = part("hinge_short");
    let s = marked(vec![vec![floor(&b)], vec![bottom(&b)]]);
    let c = mold::check("hinge_short", &b, &s).expect("check");
    assert_eq!(c.hinges.len(), 1);
    assert_eq!(count(&c, "MOLD-HINGE"), 1);
}

/// The place of the suggested gate.
fn suggested(c: &Check) -> [f64; 3] {
    let i = c
        .hints
        .iter()
        .position(|h| h.rule_id == "MOLD-GATE" && h.what.contains("suggested gate"));
    c.hint_marks[i.expect("a suggested gate")].at
}

#[test]
fn the_suggested_gate_keeps_away_from_a_marked_hinge() {
    // The review of #669: the check suggested a gate on the web, and that gate failed the hinge.
    for name in ["hinge_ok", "hinge_short"] {
        let b = part(name);
        // either side of the web as the mark, and the marked side as a show face too
        for (mark, show) in [(floor(&b), false), (bottom(&b), false), (floor(&b), true)] {
            let mut s = marked(vec![vec![mark]]);
            if show {
                s.cosmetic_faces = vec![mark];
            }
            let free = mold::check(name, &b, &s).expect("check");
            let at = suggested(&free);
            // set as found, and as the hint prints it (to 0.1 mm)
            for gate in [at, at.map(|x| (x * 10.0).round() / 10.0)] {
                s.gates = vec![gate];
                let c = mold::check(name, &b, &s).expect("check");
                let hinge = |c: &Check| {
                    let of = c.report.findings.iter();
                    let of = of.filter(|f| f.rule_id == "MOLD-HINGE");
                    of.map(|f| f.what.clone()).collect::<Vec<_>>()
                };
                assert_eq!(hinge(&c), hinge(&free), "{name} F{mark} {gate:?}");
            }
        }
    }
}
