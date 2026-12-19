//! Where `mold make --gate pin` puts the gate (CamCraftLabs#608): the middle of a plain plate, not
//! on a cosmetic face, not over a hole, at the user's point when it can go there, and refused with
//! the reason when it cannot.

mod make_common;

use make_common::{part, settings};
use mold::gate_place::{GateChoice, SIDES};
use mold::make::{Made, MakeSettings, make};
use mold::make_gate::GateKind;
use mold::make_pin::PinPlace;

fn set(p: &str, n: u32) -> MakeSettings {
    let mut s = settings(p, "tormach", "pp", false);
    s.gate = GateKind::Pin;
    s.cavities = n;
    s
}

fn run(p: &str, s: &MakeSettings) -> Result<Made, String> {
    make(&format!("{p}.brep.json"), &part(p), s)
}

fn place(m: &Made) -> &PinPlace {
    &m.plan
        .three_plate
        .as_ref()
        .expect("three plates")
        .gate_place
}

#[test]
fn a_plain_plate_is_gated_in_its_middle() {
    let m = run("clean", &set("clean", 1)).expect("made");
    let g = place(&m);
    let (lo, hi) = part("clean").bbox();
    assert!((g.at[0] - (lo[0] + hi[0]) / 2.0).abs() < 1e-6, "{g:?}");
    assert!((g.at[1] - (lo[1] + hi[1]) / 2.0).abs() < 1e-6, "{g:?}");
    assert!((g.at[2] - lo[2]).abs() < 1e-6 && !g.by_user, "{g:?}");
    assert!((g.thickness_mm - 3.0).abs() < 1e-3, "{g:?}");
    let face = part("clean").faces.into_iter().find(|f| f.id == g.face);
    assert!(face.expect("face").normal[2] < -0.999);
}

#[test]
fn the_gate_keeps_off_a_hole_and_the_note_names_the_weld_line() {
    let b = part("hole");
    let m = run("hole", &set("hole", 1)).expect("made");
    let g = place(&m);
    // Part over the gate and round it, by the mesh of the part.
    let tris = mold::make_checks::tris(&b);
    for (dx, dy) in [(0.0, 0.0), (0.9, 0.0), (-0.9, 0.0), (0.0, 0.9), (0.0, -0.9)] {
        let q = [g.at[0] + dx, g.at[1] + dy, g.at[2] + 0.5];
        assert!(mold::make_checks::inside(&tris, q), "{g:?} {dx} {dy}");
    }
    assert!(m.plan.notes.iter().any(|n| n.starts_with("MOLD-WELD:")));
}

#[test]
fn the_users_point_is_taken_at_every_cavity() {
    for n in [1, 2, 4] {
        let mut s = set("clean", n);
        s.gate_at = Some(GateChoice::Near([12.0, -7.0]));
        let m = run("clean", &s).expect("made");
        let g = place(&m);
        assert!(g.by_user && (g.at[0] - 12.0).abs() < 1e-9 && (g.at[1] + 7.0).abs() < 1e-9);
        let t = m.plan.three_plate.as_ref().expect("three plates");
        let (o, k) = (m.plan.origin, m.plan.factor);
        let own = [o[0] + (12.0 - o[0]) * k, o[1] + (-7.0 - o[1]) * k];
        let moves = m
            .plan
            .layout
            .as_ref()
            .map_or(vec![[0.0; 3]], |l| l.offsets.clone());
        for (q, d) in t.gates.iter().zip(&moves) {
            assert!((q[0] - own[0] - d[0]).abs() < 1e-3, "{q:?} {d:?}");
            assert!((q[1] - own[1] - d[1]).abs() < 1e-3, "{q:?} {d:?}");
        }
    }
}

#[test]
fn a_gate_that_cannot_go_there_is_refused_with_the_reason() {
    let at = |p: &str, c: GateChoice| {
        let mut s = set(p, 1);
        s.gate_at = Some(c);
        run(p, &s).expect_err("refused")
    };
    // Off the part, and at its very edge.
    let e = at("clean", GateChoice::Near([500.0, 0.0]));
    assert!(
        e.contains("no flat face that faces the floating plate"),
        "{e}"
    );
    let e = at("clean", GateChoice::Near([29.9, 0.0]));
    assert!(e.contains("no room for a"), "{e}");
    for side in SIDES {
        let e = at("clean", GateChoice::Side(side));
        assert!(
            e.contains("not on a side") && e.contains(side.label()),
            "{e}"
        );
    }
    // The only face that looks at the floating plate is cosmetic.
    let mut s = set("clean", 2);
    s.cosmetic_faces = part("clean")
        .faces
        .iter()
        .filter(|f| f.normal[2] < -0.999)
        .map(|f| f.id)
        .collect();
    let e = run("clean", &s).expect_err("refused");
    assert!(
        e.contains("not cosmetic") && e.contains("MOLD-GATE-PIN"),
        "{e}"
    );
}

#[test]
fn a_part_thinner_than_the_gates_start_is_refused_there() {
    // 'wall' is a 0.5 mm plate with a thick block: only the block holds the 1 mm start cylinder.
    let b = part("wall");
    let tris = mold::make_checks::tris(&b);
    let (lo, hi) = b.bbox();
    let thin = (1..30)
        .flat_map(|i| (1..20).map(move |j| (i, j)))
        .map(|(i, j)| [lo[0] + f64::from(i), lo[1] + f64::from(j)])
        .find(|q| {
            (hi[0] - q[0]).min(q[0] - lo[0]) > 3.0
                && (hi[1] - q[1]).min(q[1] - lo[1]) > 3.0
                && !mold::make_checks::inside(&tris, [q[0], q[1], lo[2] + 0.6])
        })
        .expect("a thin place");
    let mut s = set("wall", 1);
    s.gate_at = Some(GateChoice::Near(thin));
    let e = run("wall", &s).expect_err("refused");
    assert!(e.contains("the part is thinner than 0.55 mm"), "{e}");
}
