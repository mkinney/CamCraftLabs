//! The silicone core at the parting plane and the one-piece open mold (CamCraftLabs#966): the
//! cup of the issue, mouth down, refuses a split mold whose core would stand loose; the open mold
//! opens at the cup's flat base, whichever way up the cup stands, and joins the core past the
//! mouth. Provenance: our own tests; the cup is the issue's own synthetic part
//! (data/mold/parts/cup.step and cup-down.step), the other parts are made here.

mod make_common;

use machinability::brep::{Brep, Face};
use make_common::{part, silicone_settings};
use mold::make::MakeSettings;
use mold::silicone;
use mold::silicone_core::{Side, cavity_at_parting, flat_area, loose_core, open_end};
use mold::silicone_script;

fn set(name: &str, open: bool) -> MakeSettings {
    let mut s = silicone_settings(name, "resin-silicone", "smooth-cast-300", "mold-star");
    s.open_mold = open;
    s
}

/// A square part turned about Z from a profile of (half width, height), up on the outside and
/// down on the inside; `closed` joins the last point to the first (a part with a through hole).
fn turned(profile: &[(f64, f64)], closed: bool) -> Brep {
    let ring = |(w, z): (f64, f64)| [[w, -w, z], [w, w, z], [-w, w, z], [-w, -w, z]];
    let n = profile.len() - usize::from(!closed);
    let faces = (0..n)
        .map(|i| {
            let (a, b) = (profile[i], profile[(i + 1) % profile.len()]);
            let flat = a.1 == b.1;
            let mut vertices = ring(a).to_vec();
            vertices.extend(ring(b));
            Face {
                tolerance: 0.0,
                id: i,
                kind: if flat { "plane" } else { "other" }.into(),
                area: 4.0 * (a.0 * a.0 - b.0 * b.0).abs(),
                normal: [0.0, 0.0, if flat { 1.0 } else { 0.0 }],
                origin: None,
                axis: None,
                radius: None,
                concave: None,
                vertices,
                triangles: (0..4)
                    .flat_map(|k| {
                        let m = (k + 1) % 4;
                        [[k, m, m + 4], [k, m + 4, k + 4]]
                    })
                    .collect(),
            }
        })
        .collect();
    Brep {
        volume: 1.0,
        faces,
        edges: vec![],
    }
}

fn scaled(mut b: Brep, k: f64, shift: f64) -> Brep {
    for v in b.faces.iter_mut().flat_map(|f| &mut f.vertices) {
        *v = v.map(|x| x * k + shift);
    }
    b
}

#[test]
fn the_cup_mouth_down_refuses_a_split_mold() {
    let b = part("cup-down");
    let e = silicone::make("cup-down.brep.json", &b, &set("cup-down", false))
        .expect_err("the loose core is refused");
    assert!(e.contains("parting plane"), "{e}");
    assert!(e.contains("--open-mold"), "{e}");
}

#[test]
fn a_cavity_of_any_size_and_place_is_found() {
    for (k, shift) in [(1.0, 0.0), (0.01, 0.0), (0.001, 0.0), (0.01, 7.3)] {
        let b = scaled(part("cup-down"), k, shift);
        let p = b.bbox().0[2];
        let q = cavity_at_parting(&b, p).expect("closed").expect("a core");
        // The point named is in the cup's mouth, which is about the axis.
        assert!(
            (q[0] - shift).abs() < k && (q[1] - shift).abs() < k,
            "{k}: {q:?}"
        );
        let up = scaled(part("cup"), k, shift);
        assert_eq!(cavity_at_parting(&up, up.bbox().0[2]), Ok(None), "{k}");
    }
}

#[test]
fn a_shallow_pocket_is_found_at_each_end() {
    // The part stays 20 mm wide and 10 mm high; only the pocket's depth changes.
    for depth in [1.0, 0.1, 0.01, 0.001, 0.0001, 0.00001] {
        let down = turned(
            &[
                (0.0, depth),
                (4.0, depth),
                (4.0, 0.0),
                (10.0, 0.0),
                (10.0, 10.0),
                (0.0, 10.0),
            ],
            false,
        );
        let up = turned(
            &[
                (0.0, 0.0),
                (10.0, 0.0),
                (10.0, 10.0),
                (4.0, 10.0),
                (4.0, 10.0 - depth),
                (0.0, 10.0 - depth),
            ],
            false,
        );
        for (b, p, side, base) in [
            (down, 0.0, Side::Above, (10.0, Side::Below)),
            (up, 10.0, Side::Below, (0.0, Side::Above)),
        ] {
            let q = loose_core(&b, p, side).expect("closed").expect("a core");
            assert!(q[0].abs() < 4.0 && q[1].abs() < 4.0, "{depth}: {q:?}");
            assert!(cavity_at_parting(&b, p).expect("closed").is_some());
            // The open mold opens at the other end, where no core stands loose.
            assert_eq!(open_end(&b), Ok(base), "{depth}");
        }
    }
}

#[test]
fn round_off_on_the_plane_is_no_pocket() {
    // The middle of the flat base stands 1e-9 mm off the rest of it.
    let b = turned(
        &[
            (0.0, 1e-9),
            (4.0, 1e-9),
            (4.0, 0.0),
            (10.0, 0.0),
            (10.0, 10.0),
            (0.0, 10.0),
        ],
        false,
    );
    assert_eq!(cavity_at_parting(&b, 0.0), Ok(None));
}

#[test]
fn the_cup_mouth_up_keeps_its_core_on_the_upper_half() {
    let b = part("cup");
    let (lo, hi) = b.bbox();
    let m = silicone::make("cup.brep.json", &b, &set("cup", false)).expect("make");
    assert!(!m.plan.open_mold);
    assert_eq!(m.plan.keys.len(), 3);
    // A split through the cavity cuts off the silicone in the cup below it.
    let mid = (lo[2] + hi[2]) / 2.0;
    assert_eq!(loose_core(&b, mid, Side::Above), Ok(None));
    assert!(loose_core(&b, mid, Side::Below).expect("closed").is_some());
    let mut s = set("cup", false);
    s.check.parting = Some(mid);
    assert!(silicone::make("cup.brep.json", &b, &s).is_err());
}

#[test]
fn a_core_joined_through_the_part_is_not_loose() {
    let out = [(10.0, 0.0), (10.0, 10.0)];
    // A hole that narrows upward by its draft, and one with a wide mouth under a ledge: straight
    // above the wall stands the part, but the silicone goes on through the middle.
    for hole in [
        vec![(3.0, 10.0), (4.0, 0.0)],
        vec![(2.0, 10.0), (2.0, 5.0), (4.0, 5.0), (4.0, 0.0)],
    ] {
        let b = turned(&[&out[..], &hole[..]].concat(), true);
        for p in [0.0, 4.0, 10.0] {
            assert_eq!(cavity_at_parting(&b, p), Ok(None), "{hole:?} at {p}");
        }
    }
}

#[test]
fn pockets_at_both_ends_take_a_split_between_them_and_no_open_mold() {
    let b = turned(
        &[
            (0.0, 5.0),
            (4.0, 5.0),
            (4.0, 0.0),
            (10.0, 0.0),
            (10.0, 12.0),
            (4.0, 12.0),
            (4.0, 7.0),
            (0.0, 7.0),
        ],
        false,
    );
    assert!(cavity_at_parting(&b, 0.0).expect("closed").is_some());
    assert_eq!(cavity_at_parting(&b, 6.0), Ok(None));
    let e = open_end(&b).expect_err("a core is loose at each end");
    assert!(e.contains("each flat end"), "{e}");
}

#[test]
fn the_mesh_of_every_test_part_closes_at_each_plane() {
    let mut n = 0;
    for entry in std::fs::read_dir(make_common::data("parts")).expect("parts") {
        let path = entry.expect("entry").path();
        let path = path.to_string_lossy();
        if !path.ends_with(".brep.json") {
            continue;
        }
        let b = machinability::reader::load(&path).expect("part");
        let (lo, hi) = b.bbox();
        for p in [lo[2], (lo[2] + hi[2]) / 2.0, hi[2]] {
            let r = cavity_at_parting(&b, p);
            assert!(r.is_ok(), "{path} at {p}: {r:?}");
        }
        n += 1;
    }
    assert!(n > 5, "{n} parts");
}

#[test]
fn a_mesh_with_a_gap_at_the_plane_is_refused() {
    let mut b = turned(&[(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)], false);
    assert_eq!(cavity_at_parting(&b, 0.0), Ok(None));
    b.faces[1].triangles.pop();
    let e = cavity_at_parting(&b, 0.0).expect_err("not closed");
    assert!(e.contains("not closed"), "{e}");
}

#[test]
fn the_open_mold_is_one_piece_with_the_core_joined_past_the_mouth() {
    for (name, side) in [("cup-down", Side::Below), ("cup", Side::Above)] {
        let b = part(name);
        let (lo, hi) = b.bbox();
        let m = silicone::make(&format!("{name}.brep.json"), &b, &set(name, true))
            .unwrap_or_else(|e| panic!("{name}: {e}"));
        let p = &m.plan;
        assert!(p.open_mold && p.cuts.is_empty() && p.keys.is_empty());
        // The block ends at the cup's base, and stands a wall past the mouth at the other end.
        let height = (hi[2] - lo[2]) * p.factor + p.wall_mm;
        let (base, z) = match side {
            Side::Above => (lo[2], [lo[2], lo[2] + height]),
            Side::Below => (hi[2], [hi[2] - height, hi[2]]),
        };
        assert_eq!(open_end(&b), Ok((base, side)), "{name}");
        assert!((p.parting - base).abs() < 1e-9, "{name}: {}", p.parting);
        assert!((p.block_min[2] - z[0]).abs() < 1e-3, "{name}: {p:?}");
        assert!((p.block_max[2] - z[1]).abs() < 1e-3, "{name}: {p:?}");

        let script = silicone_script::script(p);
        let cmds = script["commands"].as_array().expect("commands");
        let names: Vec<&str> = cmds.iter().filter_map(|c| c["command"].as_str()).collect();
        assert_eq!(
            names,
            ["solid.scale", "solid.cylinder", "solid.combine"],
            "{name}"
        );
        let h = cmds[1]["params"]["height"].as_f64().expect("height");
        assert!((h - height).abs() < 1e-3, "{name}: {h}");
        assert_eq!(cmds[1]["params"]["base"][2], p.block_min[2], "{name}");
    }
}

#[test]
fn the_open_mold_refuses_a_parting_plane_and_a_part_without_a_flat_base() {
    let b = part("cup");
    let mut s = set("cup", true);
    s.check.parting = Some(10.0);
    let e = silicone::make("cup.brep.json", &b, &s).expect_err("refused");
    assert!(e.contains("--open-mold"), "{e}");
    // A double pyramid: a point at each end.
    let b = turned(&[(0.0, 0.0), (5.0, 5.0), (0.0, 10.0)], false);
    assert_eq!(flat_area(&b, 0.0), 0.0);
    let e = silicone::make("tips.brep.json", &b, &set("tips", true)).expect_err("refused");
    assert!(e.contains("flat"), "{e}");
}
