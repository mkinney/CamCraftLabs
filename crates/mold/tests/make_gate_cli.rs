//! `mold make --gate` (CamCraftLabs#577): the edge gate stays the default and writes the stored
//! script of CamCraftLabs#234, a pin gate makes a three-plate mold (CamCraftLabs#608), and an unknown type or a gate on a gravity mold is refused.

mod make_common;

use make_common::{data, part, settings};
use mold::make::{Made, make};
use mold::make_gate::{GateKind, GateSizes};
use serde_json::Value;

fn try_made(p: &str, machine: &str, material: &str, kind: GateKind) -> Result<Made, String> {
    let mut s = settings(p, machine, material, false);
    s.gate = kind;
    make(&format!("{p}.brep.json"), &part(p), &s)
}

fn cli(args: &[&str]) -> Result<(), String> {
    let args: Vec<String> = args.iter().map(|a| a.to_string()).collect();
    mold::make_cli::run(&args)
}

#[test]
fn the_default_gate_is_the_edge_gate_and_its_script_is_unchanged() {
    assert_eq!(GateKind::default(), GateKind::Edge);
    for (name, p, machine, material) in [
        ("clean-morgan", "clean", "morgan-g100t", "pp"),
        ("boss-pim", "boss", "pim-150a", "ps"),
    ] {
        let m = try_made(p, machine, material, GateKind::default()).expect("made");
        assert_eq!(m.plan.gate_type, Some(GateKind::Edge));
        let [depth, width, land] = m.plan.gate;
        assert_eq!(
            m.plan.gate_sizes,
            Some(GateSizes::Edge { depth, width, land })
        );
        let gates: Vec<&str> = m
            .plan
            .cuts
            .iter()
            .filter(|c| c.rule.starts_with("MOLD-GATE"))
            .map(|c| c.rule.as_str())
            .collect();
        assert_eq!(gates, ["MOLD-GATE"], "{name}");
        // `--gate edge` through the CLI writes the stored script of CamCraftLabs#234.
        let out =
            std::env::temp_dir().join(format!("camcraft-577-{name}-{}.json", std::process::id()));
        let out_s = out.to_string_lossy().to_string();
        let file = data(&format!("parts/{p}.brep.json"));
        cli(&[
            &file,
            "--machine",
            machine,
            "--material",
            material,
            "--part-body",
            p,
            "--gate",
            "edge",
            "--out",
            &out_s,
        ])
        .expect("cli");
        let fresh: Value =
            serde_json::from_str(&std::fs::read_to_string(&out).expect("out")).expect("json");
        let _ = std::fs::remove_file(&out);
        let stored: Value = serde_json::from_str(
            &std::fs::read_to_string(data(&format!("make/{name}.mold.json"))).expect("stored"),
        )
        .expect("json");
        assert_eq!(fresh, stored, "{name}");
    }
}

#[test]
fn a_pin_gate_makes_a_three_plate_mold() {
    for name in ["pin", "pinpoint", "PIN"] {
        assert_eq!(GateKind::parse(name), Ok(GateKind::Pin));
    }
    let m = try_made("clean", "morgan-g100t", "pp", GateKind::Pin).expect("made");
    assert_eq!(m.plan.gate_type, Some(GateKind::Pin));
    assert!(m.plan.three_plate.is_some() && m.plan.gate_place.is_none());
    // Every other gate stays on the two-plate mold.
    let m = try_made("clean", "morgan-g100t", "pp", GateKind::Edge).expect("made");
    let v = serde_json::to_value(&m.plan).expect("json");
    assert!(v.get("three_plate").is_none());
    let r = mold::rules::rules().expect("rules");
    assert!(r.rules.contains_key("MOLD-GATE-PIN"));
}

#[test]
fn several_cavities_or_a_one_half_runner_refuse_the_gates_they_are_not_laid_out_for() {
    let file = data("parts/clean.brep.json");
    let out = std::env::temp_dir().join(format!("camcraft-577-cav-{}.json", std::process::id()));
    let out_s = out.to_string_lossy().to_string();
    for extra in [
        vec!["--cavities", "2", "--gate", "fan"],
        vec!["--cavities", "4", "--gate", "tab"],
        vec![
            "--runner",
            "trapezoid",
            "--runner-half",
            "fixed",
            "--gate",
            "fan",
        ],
        vec![
            "--runner",
            "half-round",
            "--runner-half",
            "fixed",
            "--gate",
            "pin",
        ],
    ] {
        let mut args = vec![
            file.as_str(),
            "--machine",
            "morgan-g100t",
            "--part-body",
            "clean",
            "--out",
            &out_s,
        ];
        args.extend(extra.iter().copied());
        let e = cli(&args).expect_err("refused");
        assert!(
            e.contains("takes the edge gate only") || e.contains("takes the edge or the pin gate"),
            "{extra:?}: {e}"
        );
        assert!(!out.exists(), "{extra:?}: no script is written");
    }
}

#[test]
fn an_unknown_gate_type_or_a_gate_on_a_gravity_mold_is_refused() {
    assert_eq!(GateKind::parse("submarine"), Ok(GateKind::Tunnel));
    let e = GateKind::parse("banana").expect_err("unknown");
    assert!(
        e.contains("'banana'") && e.contains("edge, fan, tab, tunnel"),
        "{e}"
    );
    let file = data("parts/clean.brep.json");
    let e = cli(&[
        &file,
        "--machine",
        "morgan-g100t",
        "--gate",
        "banana",
        "--out",
        "x.json",
    ])
    .expect_err("cli");
    assert!(e.starts_with("--gate 'banana': use edge"), "{e}");
    let e = cli(&[
        &file,
        "--process",
        "gravity-permanent",
        "--material",
        "aluminium-a356",
        "--gate",
        "fan",
        "--out",
        "x.json",
    ])
    .expect_err("gravity");
    assert!(e.contains("--gate is for an injection mold"), "{e}");
    let e = try_made(
        "thick",
        "gravity-permanent",
        "aluminium-a356",
        GateKind::Fan,
    )
    .expect_err("gravity");
    assert!(e.contains("is for an injection mold"), "{e}");
}
