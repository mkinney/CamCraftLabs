//! The gate of `mold make` from the part (CamCraftLabs#578): into the thickest section, off the
//! faces marked cosmetic, the user's gate honoured, a flow path above the material's ratio and
//! the weld line behind a hole reported, and degenerate input refused with a reason.

mod make_common;

use machinability::brep::{Brep, Face};
use make_common::{part, settings};
use mold::gate_place::{GateChoice, Input, choose};
use mold::gate_side::Side;
use mold::make::{Made, make};
use mold::shape::Shape;

type P = [f64; 3];

fn quad(id: usize, normal: P, q: [P; 4]) -> Face {
    Face {
        id,
        kind: "plane".into(),
        area: 0.0,
        normal,
        origin: Some(q[0]),
        axis: None,
        radius: None,
        concave: None,
        vertices: q.to_vec(),
        triangles: vec![[0, 1, 2], [0, 2, 3]],
    }
}

/// A closed box from `lo` to `hi`, six flat faces numbered from `id`.
fn box_faces(lo: P, hi: P, id: usize) -> Vec<Face> {
    let ([x0, y0, z0], [x1, y1, z1]) = (lo, hi);
    vec![
        quad(
            id,
            [0.0, 0.0, -1.0],
            [[x0, y0, z0], [x0, y1, z0], [x1, y1, z0], [x1, y0, z0]],
        ),
        quad(
            id + 1,
            [0.0, 0.0, 1.0],
            [[x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1]],
        ),
        quad(
            id + 2,
            [-1.0, 0.0, 0.0],
            [[x0, y0, z0], [x0, y0, z1], [x0, y1, z1], [x0, y1, z0]],
        ),
        quad(
            id + 3,
            [1.0, 0.0, 0.0],
            [[x1, y0, z0], [x1, y1, z0], [x1, y1, z1], [x1, y0, z1]],
        ),
        quad(
            id + 4,
            [0.0, -1.0, 0.0],
            [[x0, y0, z0], [x1, y0, z0], [x1, y0, z1], [x0, y0, z1]],
        ),
        quad(
            id + 5,
            [0.0, 1.0, 0.0],
            [[x0, y1, z0], [x0, y1, z1], [x1, y1, z1], [x1, y1, z0]],
        ),
    ]
}

/// A 60 x 40 mm plate, 2 mm thick on its -X half and 6 mm thick on its +X half.
fn stepped() -> Brep {
    let mut faces = box_faces([-30.0, -20.0, 0.0], [0.0, 20.0, 2.0], 0);
    faces.extend(box_faces([0.0, -20.0, 0.0], [30.0, 20.0, 6.0], 6));
    Brep {
        volume: 30.0 * 40.0 * 2.0 + 30.0 * 40.0 * 6.0,
        faces,
        edges: Vec::new(),
    }
}

fn gate_box(m: &Made) -> (P, P) {
    m.plan
        .cuts
        .iter()
        .find(|c| c.rule == "MOLD-GATE")
        .map(|c| c.shape.bounds())
        .expect("a gate cut")
}

fn input<'a>(
    b: &'a Brep,
    tris: &'a [[P; 3]],
    limit: Option<f64>,
    cosmetic: &'a [usize],
) -> Input<'a> {
    Input {
        brep: b,
        tris,
        parting: 0.0,
        depth: 1.0,
        wall: 2.0,
        flow_limit: limit,
        cosmetic,
        choice: None,
    }
}

/// The id of the side face of `b` whose points all have coordinate `k` near `x` (the stored
/// plate's sides have a little draft).
fn face_at(b: &Brep, k: usize, x: f64) -> usize {
    b.faces
        .iter()
        .find(|f| f.vertices.iter().all(|v| (v[k] - x).abs() < 0.2))
        .map(|f| f.id)
        .expect("face")
}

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

/// The 60 x 40 mm plate, 2 mm thick on its -X half, with a 6 mm thick block on its +X half that
/// is only 20 mm wide: the flow path from -X is the shorter one, the wall at +X is the thicker.
fn narrow_block() -> Brep {
    let mut faces = box_faces([-30.0, -20.0, 0.0], [0.0, 20.0, 2.0], 0);
    faces.extend(box_faces([0.0, -10.0, 0.0], [30.0, 10.0, 6.0], 6));
    Brep {
        volume: 30.0 * 40.0 * 2.0 + 30.0 * 20.0 * 6.0,
        faces,
        edges: Vec::new(),
    }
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

/// Every sprue, runner, well and gate cut of `m` stands inside its block (x and y).
fn block_holds_the_feed(m: &Made) {
    let (lo, hi) = (m.plan.block_min, m.plan.block_max);
    let mut seen = 0;
    for c in m.plan.cuts.iter().filter(|c| {
        ["MOLD-SPRUE", "MOLD-RUNNER", "MOLD-COLD-SLUG", "MOLD-GATE"].contains(&c.rule.as_str())
    }) {
        let (a, b) = c.shape.bounds();
        for k in 0..2 {
            assert!(
                a[k] >= lo[k] - 1e-6 && b[k] <= hi[k] + 1e-6,
                "{} {k}: {a:?} {b:?} outside {lo:?} {hi:?}",
                c.rule
            );
        }
        seen += 1;
    }
    assert!(seen >= 3, "only {seen} feed cuts");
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
        s.gate = Some(GateChoice::Side(side));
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
    s.gate = Some(GateChoice::Side(Side::PlusY));
    let m = make("clean.brep.json", &b, &s).expect("make");
    let g = m.plan.gate_place.as_ref().expect("gate place");
    assert_eq!(g.chosen.side, Side::PlusY);
    assert!(g.by_user && g.reason.contains("--gate"), "{}", g.reason);
    let (lo, hi) = gate_box(&m);
    let edge = 20.0 * m.plan.factor;
    assert!(lo[1] < edge && hi[1] > edge, "{lo:?} {hi:?}");

    s.gate = Some(GateChoice::Near([30.0, 5.0]));
    let m = make("clean.brep.json", &b, &s).expect("make");
    let g = m.plan.gate_place.as_ref().expect("gate place");
    assert_eq!(g.chosen.side, Side::PlusX);
    assert!((g.chosen.at[1] - 5.0).abs() < 1e-9, "{:?}", g.chosen.at);

    s.gate = Some(GateChoice::Near([10.0, 5.0]));
    let e = make("clean.brep.json", &b, &s).expect_err("off the outline");
    assert!(e.contains("off the outermost edge of a side"), "{e}");
}

#[test]
fn several_cavities_keep_their_own_gates_and_refuse_a_chosen_one() {
    let b = part("clean");
    let mut s = settings("clean", "morgan-g100t", "pp", false);
    s.cavities = 2;
    s.gate = Some(GateChoice::Side(Side::PlusY));
    let e = make("clean.brep.json", &b, &s).expect_err("--gate with 2 cavities");
    assert!(e.contains("one cavity"), "{e}");
    s.gate = None;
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
