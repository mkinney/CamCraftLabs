//! What the settings change, and the draft step that a finding offers.

mod common;

use common::{counts, data};
use machinability::brep::Brep;
use mold::settings::{parse_pull, parse_texture};
use mold::{Settings, check};
use serde_json::{Value, json};

fn part(name: &str) -> Brep {
    machinability::reader::load(&data(&format!("parts/{name}.brep.json"))).expect("part")
}

fn run(name: &str, s: &Settings) -> mold::Check {
    check(name, &part(name), s).expect("check")
}

fn n(c: &mold::Check, rule: &str) -> u64 {
    counts(c).get(rule).copied().unwrap_or(0)
}

/// The inside of the open box is a core of the half below, through the parting plane at the rim
/// (CamCraftLabs#1670).
#[test]
fn pulling_the_open_box_the_other_way_makes_its_inside_a_core() {
    let s = Settings {
        pull: parse_pull("-z").expect("pull"),
        ..Settings::default()
    };
    let c = run("draft", &s);
    assert_eq!(c.pull_label, "-Z");
    assert!(
        (c.parting + 20.0).abs() < 1e-6,
        "lowest point along -Z is the top: {}",
        c.parting
    );
    assert_eq!(n(&c, "MOLD-UNDERCUT"), 0, "{:?}", counts(&c));
    assert_eq!(c.core_faces, [5, 6, 7, 8, 10]);
}

#[test]
fn a_parting_plane_through_the_bead_frees_it() {
    let at_bottom = run("strip", &Settings::default());
    assert_eq!(n(&at_bottom, "MOLD-STRIP"), 1);
    let through = Settings {
        parting: Some(15.0),
        ..Settings::default()
    };
    let c = run("strip", &through);
    assert_eq!(
        n(&c, "MOLD-STRIP") + n(&c, "MOLD-UNDERCUT"),
        0,
        "{:?}",
        counts(&c)
    );
}

#[test]
fn the_material_sets_the_strip_limit() {
    // 1.5 % strips off PP (under 2 %) but not PS (under 0.5 %).
    let ps = Settings {
        material: "ps".into(),
        ..Settings::default()
    };
    let c = run("strip", &ps);
    assert_eq!(
        (n(&c, "MOLD-STRIP"), n(&c, "MOLD-UNDERCUT")),
        (0, 1),
        "{:?}",
        counts(&c)
    );
    let ldpe = Settings {
        material: "ldpe".into(),
        ..Settings::default()
    };
    assert_eq!(
        n(&run("undercut", &ldpe), "MOLD-UNDERCUT"),
        1,
        "5 % is more than LDPE's 5 % limit allows"
    );
}

#[test]
fn the_material_sets_the_wall_range() {
    // ABS: 0.76 to 3.2 mm; the 0.5 mm box is too thin for every material of the table.
    for m in ["pp", "hdpe", "ldpe", "ps", "abs"] {
        let s = Settings {
            material: m.into(),
            ..Settings::default()
        };
        assert_eq!(n(&run("wall", &s), "MOLD-WALL"), 1, "{m}");
        assert_eq!(n(&run("draft", &s), "MOLD-WALL"), 0, "{m}");
    }
    assert!(mold::material::lookup("nylon").is_err());
}

#[test]
fn only_the_named_faces_carry_the_texture() {
    let s = Settings {
        texture_depth: Some(0.05),
        texture_faces: vec![2],
        ..Settings::default()
    };
    let c = run("clean", &s);
    assert_eq!(n(&c, "MOLD-DRAFT-TEXTURE"), 1);
    assert_eq!(c.marks[0].faces, vec![2]);
    // A shallow texture needs less: 0.5 + 1.5 x 0.01 / 0.025 = 1.1 deg, under the 2 deg there.
    let shallow = Settings {
        texture_depth: Some(0.01),
        ..Settings::default()
    };
    assert_eq!(n(&run("clean", &shallow), "MOLD-DRAFT-TEXTURE"), 0);
}

#[test]
fn a_texture_too_deep_for_any_draft_is_refused_not_a_crash() {
    // 1 + 1.5 x depth / 0.025 deg: 1.48 mm asks for 89.8 deg, 1.5 mm for 91.
    let textured = |depth: f64| Settings {
        texture_depth: Some(depth),
        ..Settings::default()
    };
    // Its walls along the pull are measured by MOLD-WALL-VAR, where 91 deg stopped the program.
    let name = "boss-pim";
    let b = machinability::reader::load(&data("make/boss-pim.halves.brep.json")).expect("part");
    assert!(check(name, &b, &textured(1.48)).is_ok());
    for (depth, deg) in [(1.5, "91 deg"), (3.0, "181 deg"), (25.0, "1501 deg")] {
        let e = check(name, &b, &textured(depth)).expect_err("refused");
        assert!(e.contains(deg) && e.contains("at most 1.48"), "{e}");
    }
    // A depth so large that the draft is not a finite number.
    assert!(check(name, &b, &textured(1e308)).is_err());
}

#[test]
fn the_draft_finding_offers_a_solid_draft_step_on_its_faces() {
    let b = part("draft");
    let c = check("draft", &b, &Settings::default()).expect("check");
    let script = c.draft_script.expect("a draft script");
    let steps = script["commands"].as_array().expect("commands");
    assert_eq!(steps.len(), 2);
    let drafts: Vec<&findings::Finding> = c
        .report
        .findings
        .iter()
        .filter(|f| f.rule_id == "MOLD-DRAFT")
        .collect();
    let mut angles = Vec::new();
    for (step, f) in steps.iter().zip(&drafts) {
        assert_eq!(step["command"], "solid.draft");
        let p = &step["params"];
        assert_eq!(p["pull"], json!([0.0, 0.0, 1.0]));
        assert_eq!(
            p["neutral"],
            json!({ "origin": [0.0, 0.0, 0.0], "normal": [0.0, 0.0, 1.0] })
        );
        angles.push(p["angle"].as_str().expect("angle").to_string());
        // the step is the finding's first fix
        assert!(
            f.suggestions[0].fix.contains(&step.to_string()),
            "{}",
            f.suggestions[0].fix
        );
        // every point lies on a face of the finding
        let mark = &c.marks[c
            .report
            .findings
            .iter()
            .position(|x| x == *f)
            .expect("finding")];
        for pt in p["faces"].as_array().expect("faces") {
            let q: Vec<f64> = pt
                .as_array()
                .expect("point")
                .iter()
                .map(|x| x.as_f64().expect("x"))
                .collect();
            let on = mark.faces.iter().any(|id| {
                let face = &b.faces[*id];
                let o = face.origin.expect("origin");
                let d: f64 = (0..3).map(|k| (q[k] - o[k]) * face.normal[k]).sum();
                d.abs() < 1e-3
            });
            assert!(on, "{q:?} is on no face of {:?}", mark.faces);
        }
    }
    angles.sort();
    assert_eq!(
        angles,
        vec!["0.5 deg", "1 deg"],
        "outside and inside limits"
    );
}

#[test]
fn a_part_without_draft_findings_offers_no_script() {
    assert!(run("clean", &Settings::default()).draft_script.is_none());
}

#[test]
fn an_inside_radius_below_the_limit_is_a_corner_finding() {
    // A concave quarter cylinder R0.5, 10 long: an inside fillet below 0.8 mm.
    let (r, l) = (0.5, 10.0);
    let verts: Vec<[f64; 3]> = (0..=4)
        .flat_map(|i| {
            let a = std::f64::consts::FRAC_PI_2 * i as f64 / 4.0;
            [
                [r * a.cos(), r * a.sin(), 0.0],
                [r * a.cos(), r * a.sin(), l],
            ]
        })
        .collect();
    let tris: Vec<[usize; 3]> = (0..4)
        .flat_map(|i| {
            [
                [2 * i, 2 * i + 2, 2 * i + 1],
                [2 * i + 1, 2 * i + 2, 2 * i + 3],
            ]
        })
        .collect();
    let b: Brep = serde_json::from_value(json!({
        "volume": 1.0,
        "faces": [{ "id": 0, "kind": "cylinder", "area": std::f64::consts::FRAC_PI_2 * r * l, "normal": [1.0, 0.0, 0.0],
            "origin": [0.0, 0.0, 0.0], "axis": [0.0, 0.0, 1.0], "radius": r, "concave": true,
            "vertices": verts, "triangles": tris }],
        "edges": []
    }))
    .expect("brep");
    let rules = mold::rules::rules().expect("rules");
    let hits = mold::corners::check(&rules, &b, Some(1.0), &[]).expect("corners");
    assert_eq!(hits.len(), 1);
    assert_eq!(
        hits[0].finding.why.measured.as_deref(),
        Some("inside radius 0.50 mm")
    );
    assert_eq!(
        hits[0].finding.why.limit.as_deref(),
        Some("inside radius at least 0.80 mm")
    );
    // half of a 2 mm wall is 1 mm, above the 0.8 mm floor
    assert!((mold::corners::radius_limit(&rules, Some(2.0)).expect("limit") - 1.0).abs() < 1e-9);
}

#[test]
fn pull_and_texture_are_read_and_checked() {
    assert_eq!(parse_pull("+x").expect("x"), [1.0, 0.0, 0.0]);
    assert_eq!(parse_pull("Y").expect("y"), [0.0, 1.0, 0.0]);
    let d = parse_pull("0,3,4").expect("vector");
    assert!((d[1] - 0.6).abs() < 1e-12 && (d[2] - 0.8).abs() < 1e-12);
    // The square of such a number is infinite; the direction is still plain.
    assert_eq!(parse_pull("0,0,-1e308").expect("long"), [0.0, 0.0, -1.0]);
    let d = parse_pull("0,3e200,4e200").expect("long");
    assert!((d[1] - 0.6).abs() < 1e-12 && (d[2] - 0.8).abs() < 1e-12);
    for bad in [
        "",
        "w",
        "0,0,0",
        "1,2",
        "+q",
        "0,0,inf",
        "nan,0,1",
        "0,0,1e999",
    ] {
        assert!(parse_pull(bad).is_err(), "{bad}");
    }
    assert_eq!(parse_texture("0.05").expect("t"), (0.05, vec![]));
    assert_eq!(parse_texture("0.05:F2,7").expect("t"), (0.05, vec![2, 7]));
    for bad in ["0", "-1", "x", "0.05:a"] {
        assert!(parse_texture(bad).is_err(), "{bad}");
    }
    let zero = Settings {
        pull: [0.0; 3],
        ..Settings::default()
    };
    assert!(check("draft", &part("draft"), &zero).is_err());
}

#[test]
fn the_check_names_the_file_in_every_finding() {
    let c = run("undercut", &Settings::default());
    assert!(
        c.report
            .findings
            .iter()
            .all(|f| f.location.file.as_deref() == Some("undercut"))
    );
    // will fail first
    assert_eq!(c.report.findings[0].rule_id, "MOLD-UNDERCUT");
    let v: Value = serde_json::to_value(&c).expect("json");
    assert_eq!(v["report"]["schema_version"], 1);
}
