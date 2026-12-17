//! The pull from a picked face or edge (CamCraftLabs#570): which calls pick, the direction each
//! gives, the refusals, and a check of a sample part with a tilted pull.

use moldability_plugin::options::{settings, settings_to_save};
use moldability_plugin::pick::{Pick, resolved, wanted};
use serde_json::{Value, json};

fn face(index: usize) -> Value {
    json!({"type": "face", "body": "Body1", "index": index, "point": [0.0, 0.0, 0.0]})
}

fn edge(index: usize) -> Value {
    json!({"type": "edge", "body": "Body1", "index": index})
}

fn pick(item: Value) -> Pick {
    wanted(&json!({"pull": "pick", "pull_pick": [item]}))
        .expect("taken")
        .expect("a pick")
}

#[test]
fn only_a_pick_is_looked_up() {
    for params in [json!({}), json!({"pull": "+x"}), json!({"pull_pick": []})] {
        assert_eq!(wanted(&params), Ok(None), "{params}");
    }
    let script = wanted(&json!({"pull_pick": [face(2)]}))
        .expect("taken")
        .expect("a pick");
    assert_eq!(script.command(), ("model.faces", json!({"body": "Body1"})));
    assert_eq!(pick(edge(1)).command().0, "model.edges");
    for params in [
        json!({"pull": "pick"}),
        json!({"pull": "pick", "pull_pick": []}),
        json!({"pull": "pick", "pull_pick": [face(0), face(1)]}),
        json!({"pull": "pick", "pull_pick": [{"type": "body", "name": "Body1"}]}),
        json!({"pull": "+z", "pull_pick": [face(0)]}),
    ] {
        let e = wanted(&params).expect_err("refused");
        assert!(e.starts_with("pull_pick"), "{params}: {e}");
    }
}

#[test]
fn a_flat_face_gives_its_outward_normal() {
    let reply = json!({"faces": [
        {"index": 0, "plane_normal": [0.0, 0.0, -1.0]},
        {"index": 1, "plane_normal": [0.6, 0.0, 0.8]},
        {"index": 2, "plane_normal": null},
    ]});
    assert_eq!(pick(face(0)).direction(&reply), Ok([0.0, 0.0, -1.0]));
    let tilted = pick(face(1)).direction(&reply).expect("tilted");
    assert!((tilted[0] - 0.6).abs() < 1e-9 && (tilted[2] - 0.8).abs() < 1e-9);
    let curved = pick(face(2)).direction(&reply).expect_err("curved");
    assert!(curved.contains("not flat"), "{curved}");
    let gone = pick(face(9)).direction(&reply).expect_err("gone");
    assert!(gone.contains("pick again"), "{gone}");
}

#[test]
fn a_straight_edge_gives_its_direction_upward() {
    let reply = json!({"edges": [
        {"index": 0, "start": [0.0, 0.0, 10.0], "end": [0.0, 0.0, 0.0], "length": 10.0},
        {"index": 1, "start": [5.0, 0.0, 0.0], "end": [0.0, 0.0, 0.0], "length": 5.0},
        {"index": 2, "start": [5.0, 0.0, 0.0], "end": [0.0, 5.0, 0.0], "length": 7.85398},
        {"index": 3, "start": [5.0, 0.0, 0.0], "end": [5.0, 0.0, 0.0], "length": 31.4159},
    ]});
    assert_eq!(pick(edge(0)).direction(&reply), Ok([0.0, 0.0, 1.0]));
    assert_eq!(pick(edge(1)).direction(&reply), Ok([1.0, 0.0, 0.0]));
    for i in [2, 3] {
        let e = pick(edge(i)).direction(&reply).expect_err("curved");
        assert!(e.contains("not straight"), "{e}");
    }
}

#[test]
fn a_resolved_pick_is_saved_as_typed_numbers() {
    let params = json!({"pull": "pick", "pull_pick": [face(1)], "material": "abs"});
    let half = std::f64::consts::FRAC_1_SQRT_2;
    let out = resolved(&params, [half, -0.0, half]);
    let want = json!({"pull": "xyz", "pull_xyz": "0.707107,0,0.707107", "material": "abs"});
    assert_eq!(out, want);
    assert_eq!(settings_to_save(&out), Some(want));
    let p = settings(&out).expect("settings").pull;
    assert!((p[0] - half).abs() < 1e-6 && (p[2] - half).abs() < 1e-6);
}

#[test]
fn a_tilted_pull_changes_the_check_of_the_clean_part() {
    let path = format!(
        "{}/../../data/mold/solidcraft/clean.step",
        env!("CARGO_MANIFEST_DIR")
    );
    let step = std::fs::read_to_string(&path).expect("clean.step");
    let check = |values: Value| {
        let s = settings(&values).expect("settings");
        moldability_plugin::check(&step, &s, &["Body1".to_string()], &[])
            .expect("check")
            .reply
    };
    assert_eq!(check(json!({}))["finding_count"], 0);
    let tilted = check(json!({"pull": "xyz", "pull_xyz": "1,0,1"}));
    assert_eq!(tilted["pull"], "(0.71, 0.00, 0.71)");
    assert!(tilted["finding_count"].as_u64().expect("count") > 0);
}
