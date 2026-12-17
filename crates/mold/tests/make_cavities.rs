//! `mold make --cavities 2|4` (CamCraftLabs#579): two cavities in line and four as an H on the
//! sample parts, with the same runner length from the sprue to each gate, the sprue at the centre
//! of the cavity forces, runner sizes by Campo and Jones rounded up to a ball end mill, a
//! cold-slug well at each junction and the block round the layout; one cavity is unchanged.
//! Shot, clamp and refusals: make_cavities_fit.rs.

mod make_common;

use make_common::{part, settings};
use mold::make::{Made, make};
use mold::make_runner::{BALL_IN, ball_up};
use mold::make_script::{CAVITY_COMMANDS, COMMANDS, script};
use mold::shape::Shape;
use serde_json::Value;

const IN: f64 = 25.4;

fn made_n(p: &str, machine: &str, material: &str, n: u32) -> Result<Made, String> {
    let mut s = settings(p, machine, material, false);
    s.cavities = n;
    make(&format!("{p}.brep.json"), &part(p), &s)
}

fn ok(p: &str, machine: &str, material: &str, n: u32) -> Made {
    made_n(p, machine, material, n).unwrap_or_else(|e| panic!("{p} x{n} on {machine}: {e}"))
}

/// The XY box of each cavity: the part after the shrinkage, moved by its offset.
fn cavity_boxes(m: &Made, p: &str) -> Vec<([f64; 2], [f64; 2])> {
    let (lo, hi) = part(p).bbox();
    let (o, k) = (m.plan.origin, m.plan.factor);
    let sc = |x: f64, i: usize| o[i] + (x - o[i]) * k;
    let layout = m.plan.layout.as_ref().expect("layout");
    layout
        .offsets
        .iter()
        .map(|d| {
            (
                [sc(lo[0], 0) + d[0], sc(lo[1], 1) + d[1]],
                [sc(hi[0], 0) + d[0], sc(hi[1], 1) + d[1]],
            )
        })
        .collect()
}

/// The steel between two XY boxes (0 when they overlap).
fn apart(a: ([f64; 2], [f64; 2]), b: ([f64; 2], [f64; 2])) -> f64 {
    let dx = (b.0[0] - a.1[0]).max(a.0[0] - b.1[0]);
    let dy = (b.0[1] - a.1[1]).max(a.0[1] - b.1[1]);
    dx.max(dy).max(0.0)
}

#[test]
fn two_and_four_cavities_have_the_same_flow_length_to_each_gate() {
    for (p, machine, material, counts) in [
        ("clean", "tormach", "pp", &[2, 4][..]),
        ("draft", "tormach", "abs", &[2, 4]),
        ("boss", "tormach", "ps", &[2, 4]),
        ("clean", "morgan-g100t", "ldpe", &[2]),
    ] {
        for &n in counts {
            let kind = if n == 2 { "in-line" } else { "H" };
            let m = ok(p, machine, material, n);
            let l = m.plan.layout.as_ref().expect("layout");
            assert_eq!((l.cavities, l.kind.as_str()), (n, kind), "{p}");
            assert_eq!(l.offsets.len(), n as usize, "{p}");
            assert_eq!(l.flow_mm.len(), n as usize, "{p}");
            let (lo, hi) = l
                .flow_mm
                .iter()
                .fold((f64::MAX, f64::MIN), |(a, b), f| (a.min(*f), b.max(*f)));
            assert!(lo > 0.0 && hi - lo < 1e-9, "{p} x{n}: {:?}", l.flow_mm);
            // The sample parts are symmetric about their gates: the sprue is at the centre
            // of the cavity forces (Menges).
            let e = (l.force_centre[0] - l.sprue[0]).hypot(l.force_centre[1] - l.sprue[1]);
            assert!(
                e < 1e-9,
                "{p} x{n}: sprue {:?}, forces {:?}",
                l.sprue,
                l.force_centre
            );
            // Every gate faces the sprue: the left cavities are gated on their +X side.
            for (o, side) in l.offsets.iter().zip(&l.gate_side) {
                assert!((o[0] - l.sprue[0]) * side < 0.0, "{p} x{n}: {o:?} {side}");
            }
        }
    }
}

#[test]
fn runner_sizes_follow_campo_and_jones_rounded_up_to_a_ball_end_mill() {
    // clean: a 3.0 mm wall; the last runner 3.0 + 1.0 = 4.0 mm (Campo) -> 3/16 in.
    let m = ok("clean", "tormach", "pp", 4);
    let wall = m.check.nominal_wall.expect("wall");
    let l = m.plan.layout.as_ref().expect("layout");
    let [d1, d2] = [l.runner_mm[0], l.runner_mm[1]];
    assert!((wall - 3.0).abs() < 0.05, "{wall}");
    assert!((d1 - 3.0 / 16.0 * IN).abs() < 1e-9, "{d1}");
    // Before the split into two: d x 2^(1/3) = 6.00 mm -> 1/4 in (Jones).
    assert!((d2 - 0.25 * IN).abs() < 1e-9, "{d2}");
    for d in [d1, d2] {
        assert!(BALL_IN.iter().any(|b| (b * IN - d).abs() < 1e-9), "{d}");
    }
    assert!(d2 >= d1 * 2f64.cbrt());
    assert_eq!(m.plan.runner_mm, d1);
    // The last runner is at least 2.0 mm (Campo), whatever the wall: 5/64 in (1.98 mm) is
    // below it, so 3/32 in.
    let thin = mold::make_runner::diameters(0.5, 1.0, 2.0, 2).expect("sizes");
    assert!((thin[0] - 3.0 / 32.0 * IN).abs() < 1e-9, "{thin:?}");
    assert!((thin[1] - 1.0 / 8.0 * IN).abs() < 1e-9, "{thin:?}");
    assert!(ball_up(30.0).is_err() && ball_up(f64::NAN).is_err());
    // Each runner piece is a full round of its size on the parting plane.
    let n_runner = m
        .plan
        .cuts
        .iter()
        .filter(|c| c.rule == "MOLD-RUNNER" && c.piece.starts_with("Runner"))
        .map(|c| match c.shape {
            Shape::Cylinder { base, radius, .. } => {
                assert!((base[2] - m.plan.parting).abs() < 1e-9);
                assert!(
                    (radius * 2.0 - d1).abs() < 1e-3 || (radius * 2.0 - d2).abs() < 1e-3,
                    "{}: {radius}",
                    c.piece
                );
            }
            _ => panic!("{}", c.piece),
        })
        .count();
    // Two halves of the primary, four column branches, four runners to the gates.
    assert_eq!(n_runner, 10);
}

#[test]
fn a_cold_slug_well_sits_at_each_junction_one_runner_diameter_long() {
    let wells = |m: &Made| -> Vec<(String, f64, f64)> {
        m.plan
            .cuts
            .iter()
            .filter(|c| c.piece.starts_with("Cold-slug well"))
            .map(|c| match c.shape {
                Shape::Cylinder { radius, height, .. } => (c.piece.clone(), radius * 2.0, height),
                _ => panic!("{}", c.piece),
            })
            .collect()
    };
    // Two cavities: the runner splits at the sprue; its well is over the sprue.
    let two = ok("clean", "tormach", "pp", 2);
    let w = wells(&two);
    assert_eq!(w.len(), 1, "{w:?}");
    assert!((w[0].1 - w[0].2).abs() < 1e-3, "{w:?}");
    // Four: over the sprue and at both column junctions, each one diameter long.
    let four = ok("clean", "tormach", "pp", 4);
    let w = wells(&four);
    assert_eq!(w.len(), 3, "{w:?}");
    for (piece, d, l) in &w {
        assert!((d - l).abs() < 1e-3, "{piece}: {d} {l}");
    }
    // An ejector under each well, and a runner vent at each well on the plane.
    let count = |piece: &str| four.plan.cuts.iter().filter(|c| c.piece == piece).count();
    assert_eq!(count("Ejector pin under a cold-slug well"), 3);
    assert_eq!(count("Runner vent land"), 2);
    assert_eq!(count("Runner vent relief"), 2);
}

#[test]
fn the_block_holds_the_layout_with_steel_round_each_cavity() {
    for (p, machine, material, counts) in [
        ("clean", "morgan-g100t", "ldpe", &[2][..]),
        ("clean", "tormach", "pp", &[4]),
        ("boss", "tormach", "ps", &[2, 4]),
    ] {
        for &n in counts {
            let m = ok(p, machine, material, n);
            let l = m.plan.layout.as_ref().expect("layout");
            let boxes = cavity_boxes(&m, p);
            // Steel between the cavities: at least the side wall of MOLD-BLOCK (our pick).
            for i in 0..boxes.len() {
                for j in i + 1..boxes.len() {
                    let gap = apart(boxes[i], boxes[j]);
                    assert!(gap >= l.gap_mm - 1e-6, "{p} x{n}: {i}-{j} {gap}");
                }
            }
            // The side wall round every cavity, inside the block.
            let (bmin, bmax) = (m.plan.block_min, m.plan.block_max);
            for b in &boxes {
                for k in 0..2 {
                    assert!(b.0[k] - bmin[k] >= l.gap_mm - 1e-3, "{p} x{n}");
                    assert!(bmax[k] - b.1[k] >= l.gap_mm - 1e-3, "{p} x{n}");
                }
            }
            // No runner, well or sprue reaches into a cavity.
            for c in m
                .plan
                .cuts
                .iter()
                .filter(|c| ["MOLD-RUNNER", "MOLD-SPRUE"].contains(&c.rule.as_str()))
            {
                let (lo, hi) = c.shape.bounds();
                for b in &boxes {
                    assert!(
                        apart(([lo[0], lo[1]], [hi[0], hi[1]]), *b) > 0.0,
                        "{p} x{n}: {} meets a cavity",
                        c.piece
                    );
                }
            }
        }
    }
    // One inch of metal round each cavity on the Morgan press (mHUB).
    let m = ok("clean", "morgan-g100t", "ldpe", 2);
    assert!(m.plan.layout.as_ref().expect("layout").gap_mm >= IN - 1e-9);
}

#[test]
fn the_script_places_the_part_at_each_cavity_and_cuts_it() {
    let research = std::fs::read_to_string(make_common::data(
        "../../docs/decisions/226-mold-research.md",
    ))
    .expect("research file");
    let section = research
        .split("#### 6.1")
        .nth(1)
        .and_then(|s| s.split("#### 6.2").next())
        .expect("section 6.1");
    for c in CAVITY_COMMANDS {
        assert!(section.contains(&format!("`{c}`")), "{c}");
    }
    for n in [2u32, 4] {
        let m = ok("clean", "tormach", "pp", n);
        let s = script(&m.plan, None);
        let cmds = s["commands"].as_array().expect("commands");
        for c in cmds {
            let name = c["command"].as_str().unwrap_or("");
            assert!(
                COMMANDS.contains(&name) || CAVITY_COMMANDS.contains(&name),
                "{name}"
            );
        }
        let moves: Vec<&Value> = cmds
            .iter()
            .filter(|c| c["command"] == "solid.move")
            .collect();
        assert_eq!(moves.len(), n as usize);
        // The moves add up to each cavity's offset.
        let l = m.plan.layout.as_ref().expect("layout");
        let mut at = [0.0; 3];
        for (mv, o) in moves.iter().zip(&l.offsets) {
            assert_eq!(mv["params"]["bodies"][0], "clean");
            for (k, a) in at.iter_mut().enumerate() {
                *a += mv["params"]["translate"][k].as_f64().expect("number");
                assert!((*a - o[k]).abs() < 1e-3, "x{n}: {at:?} {o:?}");
            }
        }
        // Each cavity is cut with the part kept, but the last.
        let cavities: Vec<&Value> = cmds
            .iter()
            .filter(|c| {
                c["params"]["name"]
                    .as_str()
                    .is_some_and(|x| x.starts_with("Cavity "))
            })
            .filter(|c| c["command"] == "solid.combine")
            .collect();
        assert_eq!(cavities.len(), n as usize);
        for (i, c) in cavities.iter().enumerate() {
            assert_eq!(c["params"]["keep_tools"], i + 1 < n as usize, "x{n}");
        }
        assert_eq!(
            cmds.last().and_then(|c| c["command"].as_str()),
            Some("solid.split_body")
        );
        assert!(
            s["note"]
                .as_str()
                .unwrap_or("")
                .contains(&format!("{n} cavities"))
        );
        // Gates, vents and ejector pins for every cavity.
        let count = |prefix: &str| {
            m.plan
                .cuts
                .iter()
                .filter(|c| c.piece.starts_with(prefix))
                .count()
        };
        assert_eq!(count("Gate "), n as usize);
        assert_eq!(count("Cavity ") / 2, n as usize, "a land and a relief each");
        let pins = m.plan.pins.len() * n as usize;
        assert_eq!(count("Ejector pin on F"), pins);
    }
}

#[test]
fn one_cavity_is_unchanged() {
    let m = ok("clean", "morgan-g100t", "pp", 1);
    assert!(m.plan.layout.is_none());
    let v = serde_json::to_value(&m.plan).expect("json");
    assert!(v.get("layout").is_none());
    let s = script(&m.plan, None);
    let cmds = s["commands"].as_array().expect("commands");
    assert!(!cmds.iter().any(|c| c["command"] == "solid.move"));
    // The stored script of the mold make lane (data/mold/make) is what one cavity writes.
    let stored: Value = serde_json::from_str(
        &std::fs::read_to_string(make_common::data("make/clean-morgan.mold.json")).expect("stored"),
    )
    .expect("json");
    assert_eq!(s, stored);
}

#[test]
fn every_multi_cavity_plan_value_is_finite() {
    for n in [2, 4] {
        let m = ok("draft", "tormach", "abs", n);
        let v = serde_json::to_value(&m.plan).expect("json");
        let mut stack = vec![&v];
        while let Some(x) = stack.pop() {
            match x {
                Value::Number(k) => assert!(k.as_f64().is_some_and(f64::is_finite)),
                Value::Array(a) => stack.extend(a),
                Value::Object(o) => stack.extend(o.values()),
                _ => {}
            }
        }
    }
}
