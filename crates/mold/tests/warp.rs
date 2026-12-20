//! MOLD-SHRINK-ANISO (CamCraftLabs#645): the two examples of the issue on a 120 x 40 x 2 plate,
//! and the gate places that make the flow one way or not.

use findings::{Finding, Severity};
use machinability::brep::Brep;
use mold::{Settings, check};

/// A closed box from the origin, `size` in mm.
fn plate(size: [f64; 3]) -> Brep {
    let faces: Vec<serde_json::Value> = (0..6)
        .map(|i| {
            let (k, top) = (i / 2, i % 2 == 1);
            let (a, b) = ((k + 1) % 3, (k + 2) % 3);
            let mut corners = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
            if !top {
                corners.reverse();
            }
            let v: Vec<[f64; 3]> = corners
                .iter()
                .map(|c| {
                    let mut p = [0.0; 3];
                    p[k] = if top { size[k] } else { 0.0 };
                    p[a] = c[0] * size[a];
                    p[b] = c[1] * size[b];
                    p
                })
                .collect();
            let mut n = [0.0; 3];
            n[k] = if top { 1.0 } else { -1.0 };
            serde_json::json!({
                "id": i + 1, "kind": "plane", "area": size[a] * size[b], "normal": n, "vertices": v,
                "triangles": [[0, 1, 2], [0, 2, 3]]
            })
        })
        .collect();
    serde_json::from_value(
        serde_json::json!({ "faces": faces, "edges": [], "volume": size[0] * size[1] * size[2] }),
    )
    .expect("plate")
}

fn warp(material: &str, size: [f64; 3], gates: &[[f64; 3]]) -> Option<Finding> {
    let s = Settings {
        material: material.into(),
        gates: gates.to_vec(),
        ..Settings::default()
    };
    let c = check("plate", &plate(size), &s).expect("check");
    c.report
        .findings
        .into_iter()
        .find(|f| f.rule_id == "MOLD-SHRINK-ANISO")
}

const PLATE: [f64; 3] = [120.0, 40.0, 2.0];

#[test]
fn an_end_gated_glass_filled_plate_is_costly_and_the_same_plate_in_pp_is_not() {
    let f = warp("pa66-gf", PLATE, &[[0.0, 20.0, 0.0]]).expect("finding");
    assert_eq!(f.severity, Severity::Costly);
    assert_eq!(f.why.measured.as_deref(), Some("flow 120.0 mm"));
    assert!(f.why.text.contains("less along the flow"), "{}", f.why.text);
    assert!(warp("pp", PLATE, &[[0.0, 20.0, 0.0]]).is_none());
    // The other end, and no gate set at all.
    let far = warp("pa6-gf", PLATE, &[[120.0, 20.0, 0.0]]).expect("finding");
    assert_eq!(far.severity, Severity::Costly);
}

#[test]
fn with_no_gate_set_the_suggested_gate_decides() {
    let s = Settings {
        material: "pa66-gf".into(),
        ..Settings::default()
    };
    let c = check("plate", &plate(PLATE), &s).expect("check");
    // The plate is uniform, so the suggested gate is near its middle: not a one-way flow.
    let hint = c.hints.iter().find(|f| f.rule_id == "MOLD-GATE");
    assert!(hint.is_some_and(|h| h.what.contains("suggested gate")));
    let f = warp("pa66-gf", PLATE, &[]).expect("finding");
    assert_eq!(f.severity, Severity::Note);
    assert!(f.why.text.contains("No gate is set"), "{}", f.why.text);
}

#[test]
fn a_chunky_block_and_an_l_shaped_part_give_a_note() {
    let block = warp("pa66-gf", [60.0, 40.0, 30.0], &[[0.0, 20.0, 0.0]]).expect("finding");
    assert_eq!(block.severity, Severity::Note);
    // An L of two 10 mm arms: two thin plates, taken as one surface.
    let mut l = plate([120.0, 10.0, 2.0]);
    let mut arm = plate([10.0, 120.0, 2.0]);
    for f in &mut arm.faces {
        f.id += 6;
    }
    l.faces.append(&mut arm.faces);
    let s = Settings {
        material: "pa66-gf".into(),
        gates: vec![[120.0, 5.0, 0.0]],
        ..Settings::default()
    };
    let c = check("l", &l, &s).expect("check");
    let f = c
        .report
        .findings
        .iter()
        .find(|f| f.rule_id == "MOLD-SHRINK-ANISO")
        .expect("finding");
    assert_eq!(f.severity, Severity::Note);
    assert!(f.what.contains("box-like"), "{}", f.what);
}

#[test]
fn a_one_way_flow_shows_both_scale_factors_with_the_cited_shares() {
    // CamCraftLabs#645: the shares along the flow are cited from Beaumont, PDF p. 42.
    for (material, gate) in [("pa66-gf", 0.0), ("pa6-gf", 120.0)] {
        let f = warp(material, PLATE, &[[gate, 20.0, 0.0]]).expect("finding");
        let t = &f.why.text;
        for part in [
            "(1 + s) across the flow and (1 + f s) along it",
            "commonly about 0.2, and in some cases of strongly linear flow under 0.06",
            "Beaumont, Runner and Gating Design Handbook (Hanser), PDF p. 42",
            "with the resin maker or a trial",
        ] {
            assert!(t.contains(part), "{material}: no '{part}' in {t}");
        }
    }
}

#[test]
fn no_scale_factor_is_given_where_the_flow_is_not_one_way() {
    let middle = warp("pa66-gf", PLATE, &[[60.0, 0.0, 0.0]]);
    let two = warp("pa66-gf", PLATE, &[[0.0, 20.0, 0.0], [120.0, 20.0, 0.0]]);
    let suggested = warp("pa66-gf", PLATE, &[]);
    let chunky = warp("pa66-gf", [60.0, 40.0, 30.0], &[[0.0, 20.0, 0.0]]);
    for f in [middle, two, suggested, chunky] {
        let f = f.expect("finding");
        assert_eq!(f.severity, Severity::Note);
        assert!(!f.why.text.contains("(1 + "), "{}", f.why.text);
        assert!(f.why.text.contains("OPEN-RESIN-SHRINK"), "{}", f.why.text);
    }
}

#[test]
fn a_middle_gate_or_two_gates_give_a_note_and_a_short_part_nothing() {
    let middle = warp("pa66-gf", PLATE, &[[60.0, 0.0, 0.0]]).expect("finding");
    assert_eq!(middle.severity, Severity::Note);
    assert!(middle.what.contains("fill study"), "{}", middle.what);
    let two = warp("pa66-gf", PLATE, &[[0.0, 20.0, 0.0], [120.0, 20.0, 0.0]]).expect("finding");
    assert_eq!(two.severity, Severity::Note);
    assert!(warp("pa66-gf", [45.0, 30.0, 2.0], &[]).is_none());
}
