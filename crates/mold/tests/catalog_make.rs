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

/// Several cavities, three plates and an epoxy or a gravity mold, with the steps and the notes of
/// their SolidCraft scripts.
#[test]
fn every_placeholder_of_a_layout_and_its_script_is_filled() {
    use mold::make_gate::GateKind;
    let mut texts = Vec::new();
    let mut check = |m: &mold::make::Made, wants: &[&str]| {
        let (mold, part) = make_common::scripts(m, false);
        let text = format!("{:?} {:?} {mold} {part}", m.plan.notes, m.plan.cuts);
        for want in wants {
            assert!(text.contains(want), "{want}: {text}");
        }
        texts.push(text);
    };
    for (gate, n, wants) in [
        (
            GateKind::Edge,
            2,
            &[
                "2 cavities in an in-line layout, the sprue in the middle",
                "two-plate injection mold for clean.brep.json (pp on the tormach, CamCraftLabs#579 2 cavities in an in-line layout, shrinkage",
                "Place cavity 2",
            ][..],
        ),
        (
            GateKind::Edge,
            4,
            &[
                "4 cavities in an H layout",
                "Runner 4.76 then 6.35 mm from",
                "Runner branch 4",
            ],
        ),
        (
            GateKind::Pin,
            1,
            &[
                "Open the parting plane first",
                "Pin gate 1 and its drop cut",
                "three-plate injection mold for clean.brep.json (pp on the tormach, pin gate, shrinkage",
            ],
        ),
        (
            GateKind::Pin,
            4,
            &["4 cavities in an X layout", "Cavity 1 -X vent relief"],
        ),
    ] {
        let mut s = make_common::settings("clean", "tormach", "pp", false);
        (s.gate, s.cavities) = (gate, n);
        let m = mold::make::make("clean.brep.json", &make_common::part("clean"), &s);
        check(&m.unwrap_or_else(|e| panic!("{gate:?} {n}: {e}")), wants);
    }
    check(
        &make_common::made_epoxy("clean", "morgan-g100t", "pp", "sika-ec415"),
        &["injection mold cast in sika-ec415 (epoxy tooling) for clean"],
    );
    check(
        &make_common::made("thick", "gravity-permanent", "aluminium-a356", false),
        &["for thick.brep.json (aluminium-a356 by gravity-permanent, shrinkage"],
    );
    let refused = |n: u32, change: fn(&mut mold::make::MakeSettings)| {
        let mut s = make_common::settings("clean", "tormach", "pp", false);
        s.cavities = n;
        change(&mut s);
        mold::make::make("clean", &make_common::part("clean"), &s).expect_err("refused")
    };
    for (text, want) in [
        (refused(3, |_| ()), "3 cavities: use 1, 2 or 4"),
        (
            refused(2, |s| s.process = "resin-silicone".into()),
            "not resin-silicone",
        ),
        (
            refused(2, |s| s.cosmetic_faces = vec![1]),
            "--cosmetic are for one cavity",
        ),
    ] {
        assert!(text.contains(want), "{want}: {text}");
        texts.push(text);
    }
    assert_filled(&texts);
}
