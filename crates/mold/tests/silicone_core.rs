//! The silicone core at the parting plane and the one-piece open mold (CamCraftLabs#966): the
//! cup of the issue, mouth down, refuses a split mold whose core would stand loose, and takes
//! the open mold; the same cup, mouth up, keeps its core on the upper half and takes both.
//! Provenance: our own tests; the part is the issue's own synthetic cup
//! (data/mold/parts/cup.step and cup-down.step).

mod make_common;

use machinability::brep::{Brep, Face};
use make_common::{part, silicone_settings};
use mold::make::MakeSettings;
use mold::silicone;
use mold::silicone_core::{cavity_at_parting, flat_base};
use mold::silicone_script;

fn set(name: &str, open: bool) -> MakeSettings {
    let mut s = silicone_settings(name, "resin-silicone", "smooth-cast-300", "mold-star");
    s.open_mold = open;
    s
}

#[test]
fn the_cup_mouth_down_refuses_a_split_mold() {
    let b = part("cup-down");
    let (lo, _) = b.bbox();
    // The cavity meets the parting plane at the mouth: the split would cut its silicone off
    // from the mold, and the core would stand loose on the lower half.
    assert!(cavity_at_parting(&b, lo[2]).is_some());
    let e = silicone::make("cup-down.brep.json", &b, &set("cup-down", false))
        .expect_err("the loose core is refused");
    assert!(e.contains("parting plane"), "{e}");
    assert!(e.contains("--open-mold"), "{e}");
}

#[test]
fn the_cup_mouth_up_keeps_its_core_on_the_upper_half() {
    let b = part("cup");
    let (lo, _) = b.bbox();
    assert!(cavity_at_parting(&b, lo[2]).is_none());
    let m = silicone::make("cup.brep.json", &b, &set("cup", false)).expect("make");
    assert!(!m.plan.open_mold);
    assert_eq!(m.plan.keys.len(), 3);
}

#[test]
fn the_open_mold_is_one_piece_for_both_ways_up() {
    for name in ["cup-down", "cup"] {
        let b = part(name);
        let m = silicone::make(&format!("{name}.brep.json"), &b, &set(name, true))
            .unwrap_or_else(|e| panic!("{name}: {e}"));
        assert!(m.plan.open_mold, "{name}");
        assert!(m.plan.block_radius.is_some(), "{name}");
        assert!(m.plan.cuts.is_empty(), "{name}");
        assert!(m.plan.keys.is_empty(), "{name}");
        let script = silicone_script::script(&m.plan);
        let text = script.to_string();
        assert!(!text.contains("solid.split_body"), "{name}: {text}");
        assert!(!text.contains("solid.sphere"), "{name}: {text}");
        let cmds = script["commands"].as_array().expect("commands");
        let names: Vec<&str> = cmds.iter().filter_map(|c| c["command"].as_str()).collect();
        assert_eq!(
            names,
            ["solid.scale", "solid.cylinder", "solid.combine"],
            "{name}"
        );
    }
}

#[test]
fn the_open_mold_refuses_a_parting_plane_and_a_part_without_a_flat_base() {
    let b = part("cup");
    let mut s = set("cup", true);
    s.check.parting = Some(10.0);
    let e = silicone::make("cup.brep.json", &b, &s).expect_err("refused");
    assert!(e.contains("--open-mold"), "{e}");
    // A part with no flat face at its lowest point: a cylinder standing on its round side.
    let round = Face {
        id: 0,
        kind: "cylinder".into(),
        area: 10.0,
        normal: [0.0, 0.0, 1.0],
        origin: None,
        axis: Some([0.0, 0.0, 1.0]),
        radius: Some(5.0),
        concave: None,
        vertices: vec![
            [5.0, 0.0, 0.0],
            [-5.0, 0.0, 0.0],
            [0.0, 5.0, 0.0],
            [0.0, -5.0, 0.0],
        ],
        triangles: vec![],
    };
    let b = Brep {
        volume: 1.0,
        faces: vec![round],
        edges: vec![],
    };
    let e = silicone::make("round.brep.json", &b, &set("round", true)).expect_err("refused");
    assert!(e.contains("flat"), "{e}");
}

fn face(kind: &str, normal: [f64; 3], z: f64) -> Face {
    Face {
        id: 0,
        kind: kind.into(),
        area: 100.0,
        normal,
        origin: Some([0.0, 0.0, z]),
        axis: None,
        radius: None,
        concave: None,
        vertices: vec![[-5.0, 0.0, z], [5.0, 0.0, z], [5.0, 5.0, z], [-5.0, 5.0, z]],
        triangles: vec![],
    }
}

#[test]
fn flat_base_reads_the_part_s_flat_faces() {
    let b = Brep {
        volume: 1.0,
        faces: vec![face("plane", [0.0, 0.0, -1.0], 0.0)],
        edges: vec![],
    };
    assert!(flat_base(&b, 0.0));
    assert!(!flat_base(&b, 5.0));
    // A face whose normal is not along the pull is not a flat base.
    let b = Brep {
        volume: 1.0,
        faces: vec![face("plane", [0.0, 0.5, 0.866], 0.0)],
        edges: vec![],
    };
    assert!(!flat_base(&b, 0.0));
    // A plane above the parting plane is not a flat base at it.
    let b = Brep {
        volume: 1.0,
        faces: vec![face("plane", [0.0, 0.0, -1.0], 5.0)],
        edges: vec![],
    };
    assert!(!flat_base(&b, 0.0));
}
