//! The jaw script (CamCraftLabs#1085): the commands the plugin runs, in order, with the names,
//! the cuts and the turns the geometry asks for. The placement itself is tested in tests/jaws.rs.
//! Provenance: our own tests.

use super::*;
use crate::jaws_geo::Frame;

fn sizes() -> Sizes {
    Sizes::load().expect("the 4 in jaw sizes")
}

/// A pair of jaws in the identity frame at (10, 20, 30): the fixed jaw against y = 0, the movable
/// one across a 12 mm gap, the movable one with a step cut and a relief groove.
fn jaws(kind: JawType) -> Jaws {
    let s = sizes();
    let hw = s.jaw_w / 2.0;
    let movable = match kind {
        JawType::V => Solid::blank([-hw, -61.6, 0.0], [hw, -23.5, s.jaw_h])
            .cut(Cut::Wedge {
                apex: [0.0, -36.2, 0.0],
                axis: [0.0, 0.0, 1.0],
                half: std::f64::consts::FRAC_PI_4,
            })
            .cut(Cut::Cyl {
                base: [0.0, -36.2, -1.0],
                axis: [0.0, 0.0, 1.0],
                radius: s.v_relief_r,
                height: s.jaw_h + 2.0,
            }),
        JawType::Step => Solid::blank([-hw, -50.0, -38.1], [hw, -12.0 + 6.35, 6.35])
            .cut(Cut::Box {
                lo: [-hw - 1.0, -12.0, 0.0],
                hi: [hw + 1.0, -12.0 + 6.35 + 1.0, 6.35 + 1.0],
            })
            .cut(Cut::Cyl {
                base: [-hw - 1.0, -12.0, 0.0],
                axis: [1.0, 0.0, 0.0],
                radius: s.relief_r,
                height: s.jaw_w + 2.0,
            }),
        JawType::Plain | JawType::Soft => Solid::blank([-hw, -50.0, 0.0], [hw, -12.0, s.jaw_h]),
    };
    Jaws {
        kind,
        frame: Frame {
            origin: [10.0, 20.0, 30.0],
            x: [1.0, 0.0, 0.0],
            y: [0.0, 1.0, 0.0],
            z: [0.0, 0.0, 1.0],
        },
        fixed: if kind == JawType::Step {
            Solid::blank([-hw, -6.35, -38.1], [hw, s.jaw_t - 6.35, 6.35])
                .cut(Cut::Box {
                    lo: [-hw - 1.0, -6.35 - 1.0, 0.0],
                    hi: [hw + 1.0, 0.0, 6.35 + 1.0],
                })
                .cut(Cut::Cyl {
                    base: [-hw - 1.0, 0.0, 0.0],
                    axis: [1.0, 0.0, 0.0],
                    radius: s.relief_r,
                    height: s.jaw_w + 2.0,
                })
        } else {
            Solid::blank([-hw, 0.0, 0.0], [hw, s.jaw_t, s.jaw_h])
        },
        movable,
        side: "top".into(),
        faces: vec![0, 1],
        grip_height: 20.0,
        grip_length: 60.0,
    }
}

fn commands_of(kind: JawType, old: &[&str]) -> Script {
    let old: Vec<String> = old.iter().map(|s| s.to_string()).collect();
    commands(&jaws(kind), &sizes(), &old)
}

#[test]
fn a_plain_pair_is_two_blanks_two_moves_and_a_colour() {
    let script = commands_of(JawType::Plain, &[]);
    let cmds: Vec<&str> = script.iter().map(|(c, _)| c.as_str()).collect();
    assert_eq!(
        cmds,
        [
            "solid.box",
            "solid.move",
            "solid.box",
            "solid.move",
            "appearance.assign"
        ]
    );
    let (box0, p0) = &script[0];
    let _ = box0;
    assert_eq!(p0["body_name"], fixed_jaw());
    assert_eq!(p0["length"], 101.6);
    assert_eq!(p0["corner"], json!([-50.8, 0.0, 0.0]));
    let (_, p1) = &script[1];
    assert_eq!(p1["bodies"], json!([fixed_jaw()]));
    assert_eq!(p1["translate"], json!([10.0, 20.0, 30.0]));
    assert!(p1.get("axis").is_none(), "the identity frame does not turn");
    let (_, p4) = &script[4];
    assert_eq!(p4["bodies"], json!([fixed_jaw(), movable_jaw()]));
    assert_eq!(p4["color"], sizes().color);
    assert_eq!(p4["opacity"], sizes().opacity);
}

#[test]
fn the_old_fixtures_go_first_and_the_v_jaw_is_named() {
    let script = commands_of(JawType::V, &["Fixture: fixed jaw", "Fixture: V jaw"]);
    assert_eq!(script[0].0, "solid.remove");
    assert_eq!(
        script[0].1["bodies"],
        json!(["Fixture: fixed jaw", "Fixture: V jaw"])
    );
    let movable = script
        .iter()
        .find(|(c, p)| c == "solid.box" && p["body_name"] == "Fixture: movable jaw");
    assert!(movable.is_none(), "the V jaw is not called the movable jaw");
    let names: Vec<String> = script
        .iter()
        .filter(|(c, _)| c == "solid.box")
        .filter_map(|(_, p)| p["body_name"].as_str().map(String::from))
        .collect();
    assert!(names.contains(&v_jaw().to_string()), "{names:?}");
}

#[test]
fn a_turned_frame_turns_the_body() {
    let s = sizes();
    let mut j = jaws(JawType::Plain);
    j.frame = Frame {
        origin: [0.0, 0.0, 0.0],
        x: [0.0, 1.0, 0.0],
        y: [-1.0, 0.0, 0.0],
        z: [0.0, 0.0, 1.0],
    };
    let script = commands(&j, &s, &[]);
    let (_, p) = &script[1];
    let angle = p["angle"].as_f64().expect("the angle");
    assert!((angle.abs() - 90.0).abs() < 1e-6, "{angle}");
    let axis = p["axis"].as_array().expect("the axis");
    assert!((axis[2].as_f64().expect("z").abs() - 1.0).abs() < 1e-6);
}

#[test]
fn the_step_jaws_cut_a_step_and_a_relief_out_of_each_jaw() {
    let script = commands_of(JawType::Step, &[]);
    let cuts: Vec<&Value> = script
        .iter()
        .filter(|(c, _)| c == "solid.box")
        .map(|(_, p)| p)
        .filter(|p| p["operation"] == "cut")
        .collect();
    assert_eq!(cuts.len(), 2, "one step cut per jaw");
    let cyls: Vec<&Value> = script
        .iter()
        .filter(|(c, _)| c == "solid.cylinder")
        .map(|(_, p)| p)
        .collect();
    assert_eq!(cyls.len(), 2, "one relief groove per jaw");
    assert_eq!(cyls[0]["radius"], sizes().relief_r);
    assert_eq!(cyls[0]["operation"], "cut");
    assert_eq!(cyls[0]["targets"], json!([fixed_jaw()]));
}

#[test]
fn the_v_groove_is_two_turned_boxes_an_intersect_and_a_cut() {
    let script = commands_of(JawType::V, &[]);
    let wedges: Vec<&(String, Value)> = script
        .iter()
        .filter(|(c, _)| c == "solid.combine")
        .collect();
    assert_eq!(wedges.len(), 2);
    assert_eq!(wedges[0].1["operation"], "intersect");
    assert_eq!(wedges[0].1["target"], "Fixture: V jaw wedge 1");
    assert_eq!(wedges[0].1["tools"], json!(["Fixture: V jaw wedge 2"]));
    assert_eq!(wedges[1].1["operation"], "cut");
    assert_eq!(wedges[1].1["target"], v_jaw());
    // The two boxes turn onto the groove's sides: +- (90 - half angle) about the groove's axis.
    let turns: Vec<&Value> = script
        .iter()
        .filter(|(c, p)| c == "solid.move" && p["name"] == "Fixture: V jaw wedge 1 turn")
        .map(|(_, p)| p)
        .chain(
            script
                .iter()
                .filter(|(c, p)| c == "solid.move" && p["name"] == "Fixture: V jaw wedge 2 turn")
                .map(|(_, p)| p),
        )
        .collect();
    assert_eq!(turns.len(), 2);
    let angles: Vec<f64> = turns
        .iter()
        .map(|p| p["angle"].as_f64().expect("angle"))
        .collect();
    assert!(angles[0] > 0.0 && angles[1] < 0.0, "{angles:?}");
    assert!((angles[0].abs() - 45.0).abs() < 1e-6, "{angles:?}");
    assert_eq!(turns[0]["translate"], json!([0.0, -36.2, 0.0]));
    assert_eq!(turns[0]["origin"], json!([0.0, 0.0, 0.0]));
    // The boxes cover the whole blank around the apex.
    let side = script
        .iter()
        .find(|(c, p)| c == "solid.box" && p["body_name"] == "Fixture: V jaw wedge 1")
        .map(|(_, p)| p["length"].as_f64().expect("side"))
        .expect("the wedge box");
    let s = sizes();
    assert!(side > 2.0 * (s.jaw_w / 2.0 + s.jaw_t + s.jaw_h), "{side}");
    // The relief groove at the bottom of the V.
    let relief = script
        .iter()
        .find(|(c, _)| c == "solid.cylinder")
        .map(|(_, p)| p)
        .expect("the V relief");
    assert_eq!(relief["radius"], s.v_relief_r);
    assert_eq!(relief["targets"], json!([v_jaw()]));
}

#[test]
fn the_soft_jaws_are_two_blanks_like_a_plain_pair() {
    // The soft jaws are the blocks the shop mills to the part's outline (CamCraftLabs#1294): the
    // script draws two blanks and colours them, as a plain pair, with no cut of its own.
    let script = commands_of(JawType::Soft, &[]);
    let cmds: Vec<&str> = script.iter().map(|(c, _)| c.as_str()).collect();
    assert_eq!(
        cmds,
        [
            "solid.box",
            "solid.move",
            "solid.box",
            "solid.move",
            "appearance.assign"
        ]
    );
    assert_eq!(script[0].1["body_name"], fixed_jaw());
    let movable = script
        .iter()
        .find(|(c, p)| c == "solid.box" && p["body_name"] == movable_jaw())
        .map(|(_, p)| p)
        .expect("the movable jaw");
    assert_eq!(movable["height"], sizes().jaw_h);
}

#[test]
fn named_swaps_the_body_names_and_keeps_the_feature_names() {
    let mut names = Names::new();
    names.insert("Fixture: fixed jaw".into(), "Fixture: fixed jaw (2)".into());
    let params = json!({"body_name": "Fixture: fixed jaw",
        "targets": ["Fixture: fixed jaw", "Other"],
        "bodies": ["Fixture: fixed jaw"],
        "name": "Fixture: fixed jaw blank",
        "length": 10.0});
    let (cmd, out) = named("solid.box", &params, &names);
    assert_eq!(cmd, "solid.box");
    assert_eq!(out["body_name"], "Fixture: fixed jaw (2)");
    assert_eq!(out["targets"], json!(["Fixture: fixed jaw (2)", "Other"]));
    assert_eq!(out["bodies"], json!(["Fixture: fixed jaw (2)"]));
    assert_eq!(out["name"], "Fixture: fixed jaw blank");
    assert_eq!(out["length"], 10.0);
}
