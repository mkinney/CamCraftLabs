//! The second look at the known answers of the example parts (CamCraftLabs#970): the volumes of
//! six of them worked out from the numbers of their scripts alone, and the stretch of the silicone
//! parts as stored in data/mold/examples/expected.json. Provenance: our own sums.

mod common;

use common::data;
use mold::settings::parse_pull;
use mold::stretch::{StretchSettings, stretch};
use serde_json::Value;
use std::f64::consts::PI;

fn expected() -> Value {
    let text = std::fs::read_to_string(data("examples/expected.json")).expect("expected.json");
    serde_json::from_str(&text).expect("expected.json parses")
}

/// What a round of radius `r` takes off the outside edge of a cylinder of radius `big`, mm3: the
/// corner's area (1 - pi / 4) r2, turned about the axis at the distance of its centroid (Pappus).
fn rounded_off(big: f64, r: f64) -> f64 {
    let centroid = r * (10.0 - 3.0 * PI) / (12.0 - 3.0 * PI);
    (1.0 - PI / 4.0) * r * r * 2.0 * PI * (big - centroid)
}

#[test]
fn the_stored_volumes_are_the_ones_worked_out_by_hand() {
    let disc = |r: f64, h: f64| PI * r * r * h;
    let medallion = disc(30.0, 4.0) + disc(30.0, 2.0) - disc(27.0, 2.0) + disc(12.0, 1.6)
        - rounded_off(30.0, 0.8)
        - rounded_off(12.0, 1.0);
    let pipe =
        disc(15.0, 44.0) + 2.0 * disc(27.0, 8.0) - disc(8.0, 60.0) - 4.0 * disc(2.75, 2.0 * 8.0);
    let float = disc(25.0, 80.0) - 2.0 * rounded_off(25.0, 18.0);
    let housing = 60.0 * 40.0 * 20.0 - (4.0 - PI) * 25.0 * 20.0 - 56.0 * 36.0 * 18.0;
    let by_hand = [
        ("medallion", medallion),
        ("flanged-pipe", pipe),
        ("float", float),
        ("housing-side-hole", housing - disc(4.0, 2.0)),
        ("grooved-ring", disc(20.0, 22.0) + disc(16.0, 8.0)),
        ("blind-pocket", 50.0 * 40.0 * 30.0 - 20.0 * 15.0 * 12.0),
    ];
    let exp = expected();
    for (name, mm3) in by_hand {
        let stored = exp["parts"][name]["volume_cm3"].as_f64().expect("volume");
        // The stored values have two decimals.
        assert!(
            (stored - mm3 / 1000.0).abs() < 0.0051,
            "{name}: stored {stored} cm3, by hand {} cm3",
            mm3 / 1000.0
        );
    }
}

/// `stretch` of a part in expected.json: the way out, the least stretch in per cent, the depth in
/// mm and the faces of each undercut, and the faces whose stretch is not measured.
#[test]
fn the_silicone_parts_stretch_their_molds_as_stored() {
    let rules = mold::rules::rules().expect("rules");
    let exp = expected();
    let mut checked = Vec::new();
    for (name, part) in exp["parts"].as_object().expect("parts") {
        let Some(want) = part.get("stretch") else {
            continue;
        };
        let brep =
            machinability::reader::load(&data(&format!("examples/{name}.brep.json"))).expect("b");
        let out = parse_pull(want["out"].as_str().expect("out")).expect("a direction");
        let s = StretchSettings {
            out,
            silicone: None,
            backing: None,
            board: true,
        };
        let got = stretch(&rules, &brep, &s).expect("stretch");
        let necks = want["undercuts"].as_array().expect("undercuts");
        assert_eq!(got.necks.len(), necks.len(), "{name}: {:?}", got.necks);
        for (g, w) in got.necks.iter().zip(necks) {
            let number = |key: &str| w[key].as_f64().expect("a number");
            let pct = number("stretch_pct");
            assert!((g.stretch_pct - pct).abs() < 0.3, "{name}: {g:?}, not {w}");
            let depth = number("depth_mm");
            assert!((g.depth_mm - depth).abs() < 0.1, "{name}: {g:?}, not {w}");
            let faces: Vec<usize> = serde_json::from_value(w["faces"].clone()).expect("faces");
            assert_eq!(g.faces, faces, "{name}");
        }
        assert!(got.not_measured.is_empty(), "{name}: {got:?}");
        checked.push(name.as_str());
    }
    checked.sort_unstable();
    assert_eq!(checked, ["fluted-cup", "grooved-ring", "medallion"]);
}
