//! The catalog texts of `mold make` (CamCraftLabs#711): every placeholder is filled.
//! Provenance: our own tests.

mod common;
mod filled;
mod make_common;

use filled::assert_filled;

/// Each gate type with each runner section, and what the command line of `mold make` refuses.
#[test]
fn every_placeholder_of_a_mold_and_its_command_line_is_filled() {
    use mold::make_gate::{GateKind, NAMES};
    use mold::make_runner_shape::{Runner, size};
    let part = common::data("parts/clean.brep.json");
    let brep = make_common::part("clean");
    let mut texts = Vec::new();
    let runners = [
        (None, None, "full-round"),
        (Some("trapezoid"), Some("fixed"), "a trapezoid runner"),
        (Some("half-round"), Some("moving"), "a half-round runner"),
    ];
    for name in NAMES {
        for (shape, half, want) in runners {
            let mut s = make_common::settings("clean", "morgan-g100t", "pp", false);
            s.gate = GateKind::parse(name).expect("gate");
            let run = Runner::parse(shape, half).expect("runner");
            let made = mold::make::make_with("clean", &brep, &s, &run);
            if shape.is_some() && name == "edge" {
                let m = made.as_ref().expect("a one-half runner with an edge gate");
                let notes = m.plan.notes.join(" ");
                assert!(notes.contains(want), "{want}: {notes}");
                texts.extend(m.plan.cuts.iter().filter_map(|c| size(&c.shape)));
            }
            texts.push(match made {
                Ok(m) => format!("{:?} {:?} {:?}", m.plan.notes, m.plan.cuts, m.report),
                Err(e) => e,
            });
        }
    }
    assert!(texts.iter().any(|x| x.starts_with("trapezoid ")));
    assert!(texts.iter().any(|x| x.starts_with("half-round dia. ")));
    let run = |args: &[&str]| {
        let args: Vec<String> = args.iter().map(|a| a.to_string()).collect();
        mold::make_cli::run(&args).expect_err("refused")
    };
    for (options, want) in [
        (&[][..], "--machine is needed"),
        (&["--machine", "tormach"], "--out MOLD.json is needed"),
        (&["--machine"], "--machine needs a value"),
        (&["--nope"], "unknown argument --nope"),
        (&["--format", "q"], "unknown format q"),
        (&["--shrink", "q"], "--shrink: a number"),
        (&["--cosmetic", "q"], "--cosmetic 'q'"),
        (&["--cavities", "q"], "--cavities: 1, 2 or 4"),
        (&["--gate", "q"], "--gate 'q': use edge"),
        (&["--runner", "q"], "--runner q: use"),
        (&["--runner", "trapezoid"], "--runner trapezoid: it is cut"),
        (&["--runner-half", "q"], "--runner-half q"),
        (
            &["--process", "q"],
            "--process q: use injection, epoxy-tooling, resin-silicone, pewter-silicone, gravity-permanent or zamak-gravity",
        ),
        (
            &["--machine", "tormach", "--out", "/nope/x"],
            "--part-body NAME is needed",
        ),
        (
            &["--machine", "q", "--out", "/nope/x", "--part-body", "b"],
            "machine 'q': use one of",
        ),
    ] {
        let text = run(&[&[part.as_str()], options].concat());
        assert!(text.contains(want), "{options:?}: {text}");
        texts.push(text);
    }
    assert_filled(&texts);
}
