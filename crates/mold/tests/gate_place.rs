//! The gate of `mold make` from the part (CamCraftLabs#578): into the thickest section, off the
//! faces marked cosmetic, the user's gate honoured, a flow path above the material's ratio and
//! the weld line behind a hole reported, and degenerate input refused with a reason.

mod gate_place_fixtures;
mod make_common;

use gate_place_fixtures::{
    block_holds_the_feed, face_at, gate_box, input, narrow_block, quad, stepped,
};
use machinability::brep::Brep;
use make_common::{part, settings};
use mold::gate_place::{GateChoice, choose};
use mold::gate_side::Side;
use mold::make::make;
use mold::shape::Shape;

#[test]
fn the_stored_plate_keeps_its_gate_at_the_end_of_the_long_axis_and_says_why() {
    let m = make_common::made("clean", "morgan-g100t", "pp", false);
    let g = m.plan.gate_place.as_ref().expect("gate place");
    assert_eq!(g.chosen.side, Side::MinusX);
    assert!(!g.by_user);
    assert!(
        (g.chosen.at[0] + 30.0).abs() < 1e-9 && g.chosen.at[1].abs() < 1e-9,
        "{:?}",
        g.chosen.at
    );
    assert!(g.reason.contains("long axis"), "{}", g.reason);
    assert!(g.reason.contains("within the material's"), "{}", g.reason);
    assert_eq!(g.others.len(), 2);
    let note = m
        .report
        .findings
        .iter()
        .find(|f| f.rule_id == "MOLD-GATE")
        .expect("gate note");
    assert_eq!(note.severity, findings::Severity::Note);
    assert!(note.what.contains(&g.reason), "{}", note.what);
    let plan = serde_json::to_value(&m.plan).expect("json");
    assert_eq!(plan["gate_place"]["chosen"]["side"], "-X");
    assert!(
        plan["gate_place"]["reason"]
            .as_str()
            .is_some_and(|r| !r.is_empty())
    );
}

#[test]
fn a_thick_section_takes_the_gate() {
    let b = stepped();
    let m = make(
        "stepped.brep.json",
        &b,
        &settings("stepped", "morgan-g100t", "pp", false),
    )
    .expect("make");
    let g = m.plan.gate_place.as_ref().expect("gate place");
    assert_eq!(g.chosen.side, Side::PlusX, "{}", g.reason);
    assert!(
        (g.chosen.thickness_mm - 6.0).abs() < 1e-3,
        "{}",
        g.chosen.thickness_mm
    );
    assert!(g.reason.contains("thickest wall"), "{}", g.reason);
    // The layout is turned: the gate cut stands at the +X side of the cavity, the runner beyond it.
    let (lo, hi) = gate_box(&m);
    let edge = 30.0 * m.plan.factor;
    assert!(lo[0] < edge && hi[0] > edge, "{lo:?} {hi:?}");
    let runner = m
        .plan
        .cuts
        .iter()
        .find(|c| c.rule == "MOLD-RUNNER")
        .expect("runner");
    match runner.shape {
        Shape::Cylinder { base, axis, .. } => {
            assert!(
                base[0] > edge && axis == [-1.0, 0.0, 0.0],
                "{base:?} {axis:?}"
            );
        }
        ref s => panic!("{s:?}"),
    }
    assert!(m.plan.block_max[0] > hi[0] && m.plan.block_min[0] < -edge);
}

#[test]
fn the_thickness_rule_beats_a_shorter_flow_path() {
    let b = narrow_block();
    let tris = mold::make_checks::tris(&b);
    let mut i = input(&b, &tris, None, &[]);
    i.depth = 2.0;
    let g = choose(&i).expect("gate");
    // -X has the shorter longest flow path, but +X is the 6 mm wall: the gate goes to +X.
    let mut j = input(&b, &tris, None, &[]);
    j.depth = 2.0;
    let want = GateChoice::Side(Side::MinusX);
    j.choice = Some(&want);
    let minus = choose(&j).expect("gate -x").chosen;
    assert!(
        minus.flow_mm < g.chosen.flow_mm && minus.thickness_mm < 3.0,
        "{minus:?} {:?}",
        g.chosen
    );
    assert_eq!(g.chosen.side, Side::PlusX, "{}", g.reason);
    assert!((g.chosen.thickness_mm - 6.0).abs() < 1e-3);
}

#[test]
fn a_turned_layout_has_a_block_that_holds_every_feed_cut() {
    let stepped = make(
        "stepped.brep.json",
        &stepped(),
        &settings("stepped", "morgan-g100t", "pp", false),
    )
    .expect("make");
    assert_eq!(
        stepped.plan.gate_place.as_ref().map(|g| g.chosen.side),
        Some(Side::PlusX)
    );
    block_holds_the_feed(&stepped);
    let b = part("clean");
    for side in [Side::MinusX, Side::PlusX, Side::MinusY, Side::PlusY] {
        let mut s = settings("clean", "morgan-g100t", "pp", false);
        s.gate_at = Some(GateChoice::Side(side));
        let m = make("clean.brep.json", &b, &s).expect("make");
        assert_eq!(
            m.plan.gate_place.as_ref().map(|g| g.chosen.side),
            Some(side)
        );
        block_holds_the_feed(&m);
    }
}

#[test]
fn a_hole_gives_a_weld_line_risk_behind_it() {
    // The boss part: a plate with a 3 mm hole through its middle.
    let m = make_common::made("boss", "pim-150a", "ps", false);
    let g = m.plan.gate_place.as_ref().expect("gate place");
    assert_eq!(g.chosen.side, Side::MinusX);
    assert_eq!(g.weld_lines.len(), 1, "{:?}", g.weld_lines);
    let w = &g.weld_lines[0];
    assert!(w.hole[0].abs() < 1.0 && w.hole[1].abs() < 1.0, "{w:?}");
    assert!((2.0..6.0).contains(&w.hole_mm), "{w:?}");
    // The fronts meet on the far side of the hole from the -X gate and run to the +X edge.
    assert!(
        w.from[0] > 1.0 && w.from[0] < 5.0 && w.to[0] > 25.0,
        "{w:?}"
    );
    assert!(g.reason.contains("weld-line risk"), "{}", g.reason);
    assert!(
        m.report
            .findings
            .iter()
            .any(|f| f.rule_id == "MOLD-GATE" && f.what.starts_with("Weld-line risk")),
        "no weld-line finding"
    );
    // The plain plate has no hole, so no weld line.
    let clean = make_common::made("clean", "morgan-g100t", "pp", false);
    assert!(
        clean
            .plan
            .gate_place
            .as_ref()
            .is_some_and(|g| g.weld_lines.is_empty())
    );
}

#[test]
fn the_users_gate_is_honoured() {
    let b = part("clean");
    let mut s = settings("clean", "morgan-g100t", "pp", false);
    s.gate_at = Some(GateChoice::Side(Side::PlusY));
    let m = make("clean.brep.json", &b, &s).expect("make");
    let g = m.plan.gate_place.as_ref().expect("gate place");
    assert_eq!(g.chosen.side, Side::PlusY);
    assert!(g.by_user && g.reason.contains("--gate-at"), "{}", g.reason);
    let (lo, hi) = gate_box(&m);
    let edge = 20.0 * m.plan.factor;
    assert!(lo[1] < edge && hi[1] > edge, "{lo:?} {hi:?}");

    s.gate_at = Some(GateChoice::Near([30.0, 5.0]));
    let m = make("clean.brep.json", &b, &s).expect("make");
    let g = m.plan.gate_place.as_ref().expect("gate place");
    assert_eq!(g.chosen.side, Side::PlusX);
    assert!((g.chosen.at[1] - 5.0).abs() < 1e-9, "{:?}", g.chosen.at);

    s.gate_at = Some(GateChoice::Near([10.0, 5.0]));
    let e = make("clean.brep.json", &b, &s).expect_err("off the outline");
    assert!(e.contains("off the outermost edge of a side"), "{e}");
}

#[test]
fn several_cavities_keep_their_own_gates_and_refuse_a_chosen_one() {
    let b = part("clean");
    let mut s = settings("clean", "morgan-g100t", "pp", false);
    s.cavities = 2;
    s.gate_at = Some(GateChoice::Side(Side::PlusY));
    let e = make("clean.brep.json", &b, &s).expect_err("--gate-at with 2 cavities");
    assert!(e.contains("one cavity"), "{e}");
    s.gate_at = None;
    s.cosmetic_faces = vec![face_at(&b, 0, -30.0)];
    let e = make("clean.brep.json", &b, &s).expect_err("--cosmetic with 2 cavities");
    assert!(e.contains("one cavity"), "{e}");
}

#[test]
fn a_cosmetic_face_takes_no_gate() {
    let b = part("clean");
    let mut s = settings("clean", "morgan-g100t", "pp", false);
    s.cosmetic_faces = vec![face_at(&b, 0, -30.0)];
    let m = make("clean.brep.json", &b, &s).expect("make");
    let g = m.plan.gate_place.as_ref().expect("gate place");
    assert_eq!(g.chosen.side, Side::PlusX, "{}", g.reason);
    assert!(
        !g.chosen.cosmetic && g.reason.contains("cosmetic"),
        "{}",
        g.reason
    );

    s.cosmetic_faces = vec![
        face_at(&b, 0, -30.0),
        face_at(&b, 0, 30.0),
        face_at(&b, 1, -20.0),
        face_at(&b, 1, 20.0),
    ];
    let e = make("clean.brep.json", &b, &s).expect_err("all cosmetic");
    assert!(e.contains("cosmetic"), "{e}");
    s.cosmetic_faces = vec![99];
    let e = make("clean.brep.json", &b, &s).expect_err("no face 99");
    assert!(e.contains("no face 99"), "{e}");
}

#[test]
fn a_flow_path_above_the_material_ratio_is_reported() {
    let b = part("clean");
    let tris = mold::make_checks::tris(&b);
    // 63 mm from the -X gate to the far corners on a 2 mm wall is about 32:1.
    let g = choose(&input(&b, &tris, Some(20.0), &[])).expect("gate");
    assert!(g.chosen.flow_ratio > 20.0);
    assert!(
        g.reason.contains("above the material's 20:1"),
        "{}",
        g.reason
    );
    // With a ratio that only the middle of a long side meets, the gate goes there.
    let g = choose(&input(&b, &tris, Some(26.0), &[])).expect("gate");
    assert!(
        !g.chosen.side.along_x() && g.chosen.flow_ratio <= 26.0,
        "{}",
        g.reason
    );
    let g = choose(&input(&b, &tris, Some(300.0), &[])).expect("gate");
    assert!(
        g.reason.contains("within the material's 300:1"),
        "{}",
        g.reason
    );
}

#[test]
fn degenerate_input_is_refused_with_a_reason() {
    let empty = Brep {
        volume: 0.0,
        faces: Vec::new(),
        edges: Vec::new(),
    };
    let e = choose(&input(&empty, &[], None, &[])).expect_err("no part");
    assert!(e.contains("no triangles"), "{e}");
    let b = part("clean");
    let tris = mold::make_checks::tris(&b);
    let mut i = input(&b, &tris, None, &[]);
    i.wall = 0.0;
    assert!(choose(&i).expect_err("zero wall").contains("wall"));
    // A flat sheet with no thickness: no candidate has a wall behind it.
    let sheet = Brep {
        volume: 0.0,
        faces: vec![quad(
            0,
            [0.0, 0.0, 1.0],
            [
                [0.0, 0.0, 0.0],
                [10.0, 0.0, 0.0],
                [10.0, 10.0, 0.0],
                [0.0, 10.0, 0.0],
            ],
        )],
        edges: Vec::new(),
    };
    let st = mold::make_checks::tris(&sheet);
    let e = choose(&input(&sheet, &st, None, &[])).expect_err("no wall");
    assert!(e.contains("no side"), "{e}");
}

#[test]
fn the_gate_option_reads_a_side_or_a_point() {
    assert_eq!(GateChoice::parse("+y"), Ok(GateChoice::Side(Side::PlusY)));
    assert_eq!(GateChoice::parse("-X"), Ok(GateChoice::Side(Side::MinusX)));
    assert_eq!(
        GateChoice::parse("30, 5"),
        Ok(GateChoice::Near([30.0, 5.0]))
    );
    assert!(GateChoice::parse("left").is_err());
    assert!(GateChoice::parse("1,2,3").is_err());
    assert!(GateChoice::parse("nan,1").is_err());
}

/// The gate type (CamCraftLabs#577) and the runner section (CamCraftLabs#580) are laid in the
/// turned frame, so that they meet the gate on the chosen side.
#[test]
fn a_gate_type_and_a_runner_section_follow_the_chosen_side() {
    use mold::make::make_with;
    use mold::make_gate::GateKind;
    use mold::make_runner_shape::{Half, Runner, RunnerShape};
    let b = part("clean");
    let edge = 20.0;
    for kind in [GateKind::Fan, GateKind::Tab] {
        let mut s = settings("clean", "morgan-g100t", "pp", false);
        s.gate = kind;
        s.gate_at = Some(GateChoice::Side(Side::PlusY));
        let m = make("clean.brep.json", &b, &s).expect("make");
        assert_eq!(m.plan.gate_type, Some(kind));
        assert_eq!(
            m.plan.gate_place.as_ref().map(|g| g.chosen.side),
            Some(Side::PlusY)
        );
        let hi = m
            .plan
            .cuts
            .iter()
            .filter(|c| c.rule.starts_with("MOLD-GATE"))
            .map(|c| c.shape.bounds().1[1])
            .fold(f64::MIN, f64::max);
        assert!(hi > edge * m.plan.factor, "{kind:?}: {hi}");
        block_holds_the_feed(&m);
    }
    // A tunnel gate: its cone points away from the part along +Y and its end disc is on the
    // parting plane.
    let d = part("draft");
    let mut s = settings("draft", "tormach", "abs", false);
    s.gate = GateKind::Tunnel;
    s.gate_at = Some(GateChoice::Side(Side::PlusY));
    let m = make("draft.brep.json", &d, &s).expect("make");
    let cone = m
        .plan
        .cuts
        .iter()
        .find_map(|c| match c.shape {
            Shape::Frustum { axis, .. } if c.rule.starts_with("MOLD-GATE") => Some((axis, c)),
            _ => None,
        })
        .expect("tunnel cone");
    assert!(cone.0[1] > 0.5 && cone.0[0].abs() < 1e-6, "{:?}", cone.0);
    assert!((cone.1.shape.bounds().0[2] - m.plan.parting).abs() < 1e-3);
    block_holds_the_feed(&m);
    // A half-round runner: it runs along Y and keeps its half on the moving side.
    let mut s = settings("clean", "morgan-g100t", "pp", false);
    s.gate_at = Some(GateChoice::Side(Side::PlusY));
    let run = Runner::new(RunnerShape::HalfRound, Some(Half::Moving)).expect("runner");
    let m = make_with("clean.brep.json", &b, &s, &run).expect("make");
    block_holds_the_feed(&m);
    let Some(Shape::HalfCylinder { axis, side, .. }) = m
        .plan
        .cuts
        .iter()
        .find(|c| c.rule == "MOLD-RUNNER")
        .map(|c| c.shape.clone())
    else {
        panic!("half-round runner")
    };
    assert!(
        axis[1].abs() > 0.5 && side == [0.0, 0.0, 1.0],
        "{axis:?} {side:?}"
    );
    let mut s = settings("clean", "morgan-g100t", "pp", false);
    s.gate_at = Some(GateChoice::Side(Side::PlusY));
    let run = Runner::new(RunnerShape::Trapezoid, Some(Half::Moving)).expect("runner");
    let m = make_with("clean.brep.json", &b, &s, &run).expect("make");
    assert!(m.plan.runner.is_some());
    block_holds_the_feed(&m);
    let runner = m
        .plan
        .cuts
        .iter()
        .find(|c| c.rule == "MOLD-RUNNER")
        .expect("runner");
    let (lo, hi) = runner.shape.bounds();
    assert!(
        hi[1] - lo[1] > hi[0] - lo[0],
        "the runner runs along Y: {lo:?} {hi:?}"
    );
}
