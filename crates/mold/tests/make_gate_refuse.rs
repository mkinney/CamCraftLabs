//! The refusals of the gate types of `mold make` (CamCraftLabs#577), each pinned so that a test
//! fails when the refusal is off: a gate other than the edge gate on `--cavities 2|4`, a fan or
//! tab gate that would cut into the part, and a tunnel gate in a wall that is too thin.

mod make_common;

use make_common::{part, settings};
use mold::make::make;
use mold::make_gate::{GateIn, GateKind, layout};
use mold::rules::rules;

#[test]
fn several_cavities_refuse_a_fan_tab_or_tunnel_gate() {
    for n in [2, 4] {
        for kind in [GateKind::Fan, GateKind::Tab, GateKind::Tunnel] {
            let mut s = settings("clean", "tormach", "pp", false);
            s.cavities = n;
            s.gate = kind;
            let e = make("clean.brep.json", &part("clean"), &s).expect_err("refused");
            assert!(
                e.contains(&format!("--cavities {n} takes the edge or the pin gate"))
                    && e.contains(&format!("--gate {}", kind.name())),
                "{n} {kind:?}: {e}"
            );
        }
        // The edge gate is the default and still works on the same part.
        let mut s = settings("clean", "tormach", "pp", false);
        s.cavities = n;
        assert!(make("clean.brep.json", &part("clean"), &s).is_ok(), "{n}");
    }
}

/// Gate point at x = 10 on the parting plane z = 5; the part is the half space x >= 10 above the
/// parting plane, with `extra` as more material.
fn gate_in<'a>(in_part: &'a dyn Fn([f64; 3]) -> bool) -> GateIn<'a> {
    GateIn {
        g: [10.0, 0.0, 5.0],
        parting: 5.0,
        wall: 2.0,
        runner: 5.0,
        edge: [1.2, 3.6, 1.0],
        material: "abs",
        half_span: 20.0,
        in_part,
    }
}

fn solid(q: [f64; 3]) -> bool {
    q[0] >= 10.0 && q[2] >= 5.0
}

#[test]
fn a_fan_or_tab_that_cuts_into_the_part_is_refused() {
    let r = rules().expect("rules");
    // A rib of the part 2-4 mm before the gate, across the whole width: the cuts run through it.
    let rib =
        |q: [f64; 3]| solid(q) || ((6.0..=8.0).contains(&q[0]) && (5.0..=9.0).contains(&q[2]));
    for kind in [GateKind::Fan, GateKind::Tab] {
        assert!(
            layout(kind, &r, &gate_in(&solid)).is_ok(),
            "{kind:?} on a clear side"
        );
        let e = layout(kind, &r, &gate_in(&rib)).err().expect("refused");
        assert!(
            e.contains("would cut into the part") && e.contains("use another gate type"),
            "{kind:?}: {e}"
        );
    }
}

#[test]
fn a_tunnel_gate_in_a_thin_wall_is_refused() {
    let r = rules().expect("rules");
    let t = layout(GateKind::Tunnel, &r, &gate_in(&solid));
    assert!(t.is_ok(), "a thick wall: {:?}", t.err());
    // The wall is 0.6 mm thick: the orifice's span is in it, the cone's start cylinder is not.
    let thin = |q: [f64; 3]| solid(q) && q[0] <= 10.6;
    let e = layout(GateKind::Tunnel, &r, &gate_in(&thin))
        .err()
        .expect("refused");
    assert!(e.contains("-X wall is too thin at the tunnel gate"), "{e}");
}
