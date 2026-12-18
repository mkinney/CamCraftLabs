//! The gate types of `mold make` (CamCraftLabs#577) on the sample parts of the make tests: the
//! fan, tab and tunnel gates are sized by their rules (MOLD-GATE-FAN, -TAB, -TUNNEL) and named in
//! the plan and the script. The default, the pin gate and unknown types: make_gate_cli.rs.

mod make_common;

use make_common::{part, settings};
use mold::make::{Made, make};
use mold::make_gate::{GateKind, GateSizes};
use mold::make_script::{COMMANDS, script};
use mold::rules::rules;
use mold::shape::Shape;
use serde_json::Value;

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-3
}

fn limit(rule: &str, key: &str) -> f64 {
    rules().expect("rules").limit(rule, key).expect("limit")
}

fn try_made(p: &str, machine: &str, material: &str, kind: GateKind) -> Result<Made, String> {
    let mut s = settings(p, machine, material, false);
    s.gate = kind;
    make(&format!("{p}.brep.json"), &part(p), &s)
}

fn made(p: &str, machine: &str, material: &str, kind: GateKind) -> Made {
    try_made(p, machine, material, kind).unwrap_or_else(|e| panic!("{p} {kind:?}: {e}"))
}

/// The cuts of a piece name, and the gate point's X (the edge gate reaches 0.5 mm past it).
fn piece<'a>(m: &'a Made, name: &str) -> &'a Shape {
    &m.plan
        .cuts
        .iter()
        .find(|c| c.piece == name)
        .unwrap_or_else(|| panic!("no {name}"))
        .shape
}

fn gate_x(p: &str, machine: &str, material: &str) -> f64 {
    match piece(&made(p, machine, material, GateKind::Edge), "Gate") {
        Shape::Box { max, .. } => max[0] - 0.5,
        _ => panic!("edge gate"),
    }
}

fn size(s: &Shape) -> [f64; 3] {
    match s {
        Shape::Box { min, max } => [max[0] - min[0], max[1] - min[1], max[2] - min[2]],
        _ => panic!("a box"),
    }
}

#[test]
fn a_fan_gate_follows_its_rule() {
    let edge = made("clean", "morgan-g100t", "pp", GateKind::Edge);
    let m = made("clean", "morgan-g100t", "pp", GateKind::Fan);
    let Some(GateSizes::Fan {
        depth,
        width_at_runner,
        width_at_part,
        flare_length,
        land,
    }) = m.plan.gate_sizes.clone()
    else {
        panic!("fan sizes")
    };
    let [gd, gw, gl] = edge.plan.gate;
    // PP on a 3 mm wall: the edge gate's 1.2 mm is under Campo's 0.050 in, so it stays.
    assert!(close(depth, gd) && close(width_at_runner, gw) && close(land, gl));
    assert!(
        width_at_part > 5.0 * gw,
        "the fan spreads over the part's side: {width_at_part}"
    );
    let half = limit("MOLD-GATE-FAN", "flare_half_angle_deg").to_radians();
    assert!(close(flare_length, (width_at_part - gw) / 2.0 / half.tan()));
    assert_eq!(m.plan.gate, [depth, width_at_part, land]);
    let g0 = gate_x("clean", "morgan-g100t", "pp");
    let [lx, ly, lz] = size(piece(&m, "Fan gate land"));
    assert!(close(lx, land + 0.5) && close(ly, width_at_part) && close(lz, depth));
    // Four steps inside the fan's outline: each no wider than the outline where it starts.
    let mut last = 0.0;
    for i in 1..=4 {
        let s = piece(&m, &format!("Fan gate step {i}"));
        let Shape::Box { max, .. } = s else {
            panic!("step")
        };
        let w = size(s)[1];
        let outline = gw + (width_at_part - gw) * (1.0 - (g0 - land - max[0]) / flare_length);
        assert!(
            w > last - 1e-9 && w <= outline + 1e-3,
            "step {i}: {w} vs {outline}"
        );
        assert!(close(size(s)[2], depth));
        last = w;
    }
    // The runner is as long as the edge gate's: the sprue moves back with the fan.
    assert!(close(m.plan.runner_mm, edge.plan.runner_mm));
    let sprue_x = |m: &Made| match piece(m, "Sprue") {
        Shape::Frustum { base, .. } => base[0],
        _ => panic!("sprue"),
    };
    assert!(close(sprue_x(&edge) - sprue_x(&m), flare_length));
    assert!(m.plan.feed_volume_mm3 > edge.plan.feed_volume_mm3);
    // ABS takes 0.9 x the 2 mm wall at an edge gate; the fan's land is held at Campo's 0.050 in.
    let a = made("draft", "tormach", "abs", GateKind::Fan);
    let cap = limit("MOLD-GATE-FAN", "land_depth_max_mm");
    assert!(
        close(cap, 0.050 * 25.4) && close(a.plan.gate[0], cap),
        "{:?}",
        a.plan.gate
    );
}

#[test]
fn a_tab_gate_follows_its_rule() {
    let m = made("clean", "morgan-g100t", "pp", GateKind::Tab);
    let Some(GateSizes::Tab {
        depth,
        width,
        land,
        tab_depth,
        tab_width,
        tab_length,
    }) = m.plan.gate_sizes.clone()
    else {
        panic!("tab sizes")
    };
    let edge = made("clean", "morgan-g100t", "pp", GateKind::Edge);
    assert_eq!([depth, width, land], edge.plan.gate);
    // The clean part's wall is 3 mm: a tab as deep as the wall, 6 mm wide (2 x 2.4 mm is less).
    assert!(close(
        tab_depth,
        3.0 * limit("MOLD-GATE-TAB", "depth_wall_ratio")
    ));
    assert!(
        close(tab_width, limit("MOLD-GATE-TAB", "width_min_mm")) && close(tab_length, tab_width)
    );
    let [tx, ty, tz] = size(piece(&m, "Tab"));
    assert!(close(tx, tab_length + 0.5) && close(ty, tab_width) && close(tz, tab_depth));
    let [_, gy, gz] = size(piece(&m, "Tab gate"));
    assert!(close(gy, width) && close(gz, depth));
    // ABS: the gate is 3.6 mm wide, so the tab is twice that.
    let a = made("draft", "tormach", "abs", GateKind::Tab);
    match a.plan.gate_sizes {
        Some(GateSizes::Tab {
            width, tab_width, ..
        }) => {
            assert!(close(
                tab_width,
                limit("MOLD-GATE-TAB", "width_gate_widths") * width
            ))
        }
        other => panic!("{other:?}"),
    }
    assert!(
        m.plan
            .notes
            .iter()
            .any(|n| n.contains("OPEN-TAB-GATE-SIZE"))
    );
}

#[test]
fn a_tunnel_gate_follows_its_rule() {
    let m = made("draft", "tormach", "abs", GateKind::Tunnel);
    let Some(GateSizes::Tunnel {
        orifice,
        angle_deg,
        cone_included_deg,
        orifice_height,
        ..
    }) = m.plan.gate_sizes.clone()
    else {
        panic!("tunnel sizes")
    };
    // ABS on a 2 mm wall: 0.5 x the wall, within 0.8-2.0 mm; 45 deg; a 20 deg cone (Gastrow).
    assert!(close(orifice, 1.0) && close(angle_deg, 45.0) && close(cone_included_deg, 20.0));
    let margin = limit("MOLD-GATE-TUNNEL", "margin_mm");
    assert!(
        orifice_height - orifice / 2.0 >= margin - 1e-9,
        "{orifice_height}"
    );
    let p = m.plan.parting;
    let g0 = gate_x("draft", "tormach", "abs");
    let Shape::Frustum {
        base,
        axis,
        radius,
        taper_deg,
        length,
    } = *piece(&m, "Tunnel gate")
    else {
        panic!("cone")
    };
    assert!(close((-axis[2]).atan2(-axis[0]).to_degrees(), 45.0) && close(taper_deg, 10.0));
    // The cone meets the wall (0.5 mm in from its start) at the orifice's size.
    let at_wall = radius + 0.5 * taper_deg.to_radians().tan();
    assert!((at_wall - orifice / 2.0).abs() < 2e-3, "{at_wall}");
    // Its end disc touches the parting plane: nothing of the tunnel is in the fixed half.
    let (lo, _) = piece(&m, "Tunnel gate").bounds();
    assert!(close(lo[2], p), "{lo:?}");
    let end = [base[0] + axis[0] * length, base[2] + axis[2] * length];
    let Shape::Cylinder {
        base: wb,
        radius: wr,
        axis: wa,
        height,
    } = *piece(&m, "Tunnel well")
    else {
        panic!("well")
    };
    assert_eq!(wa, [0.0, 0.0, 1.0]);
    assert!(close(wb[0], end[0]) && close(wb[2], p) && wb[2] + height >= end[1]);
    // The well keeps the margin of steel to the cavity, and the runner ends in it.
    assert!(g0 - (wb[0] + wr) >= margin - 1e-3, "{}", g0 - (wb[0] + wr));
    let Shape::Cylinder {
        base: rb,
        height: rh,
        ..
    } = *piece(&m, "Runner and cold-slug well")
    else {
        panic!("runner")
    };
    assert!(close(rb[0] + rh, wb[0]));
    assert!(m.plan.notes.iter().any(|n| n.contains("extra setup")));
    // Polystyrene is brittle: 30 deg.
    let ps = made("draft", "tormach", "ps", GateKind::Tunnel);
    match ps.plan.gate_sizes {
        Some(GateSizes::Tunnel { angle_deg, .. }) => assert!(close(angle_deg, 30.0)),
        other => panic!("{other:?}"),
    }
    // The clean part is a 3 mm plate: no wall high enough for the orifice, so it is refused.
    let e = try_made("clean", "morgan-g100t", "pp", GateKind::Tunnel).expect_err("refused");
    assert!(e.contains("a tunnel gate needs the part's -X wall"), "{e}");
}

#[test]
fn each_gate_type_is_named_in_the_plan_and_the_script() {
    for kind in [GateKind::Fan, GateKind::Tab, GateKind::Tunnel] {
        let m = made("draft", "tormach", "abs", kind);
        let v = serde_json::to_value(&m.plan).expect("json");
        assert_eq!(v["gate_type"], kind.name());
        assert_eq!(v["gate_sizes"]["type"], kind.name());
        let s = script(&m.plan, None);
        let note = s["note"].as_str().unwrap_or("");
        assert!(note.contains(&format!("{} gate", kind.name())), "{note}");
        let cmds = s["commands"].as_array().expect("commands");
        for c in cmds {
            assert!(COMMANDS.contains(&c["command"].as_str().unwrap_or("")));
        }
        for c in m.plan.cuts.iter().filter(|c| c.rule == kind.rule()) {
            assert!(
                cmds.iter().any(|x| x["params"]["name"] == c.piece.as_str()),
                "{kind:?}: {} not in the script",
                c.piece
            );
        }
        assert_eq!(
            cmds.last().and_then(|c| c["command"].as_str()),
            Some("solid.split_body")
        );
        let mut stack = vec![&v];
        while let Some(x) = stack.pop() {
            match x {
                Value::Number(n) => assert!(n.as_f64().is_some_and(f64::is_finite), "{kind:?}"),
                Value::Array(a) => stack.extend(a),
                Value::Object(o) => stack.extend(o.values()),
                _ => {}
            }
        }
    }
}
