//! `mold make` runner sections (CamCraftLabs#580): full round stays as it was; a trapezoid or a
//! half-round runner is sized by the hydraulic diameter for the full-round runner's flow and is
//! cut in the chosen half only, in the plan and in the script.

mod make_common;

use make_common::{made, part, scripts, settings};
use mold::make::{Made, make, make_with};
use mold::make_runner_shape::{Half, Runner, RunnerShape, TRAPEZOID_SIDE_DEG, section};
use mold::make_script::{COMMANDS, MOLD_BODY};
use mold::shape::Shape;
use serde_json::Value;
use std::f64::consts::PI;

const IN: f64 = 25.4;
const PIECE: &str = "Runner and cold-slug well";

fn close(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() < tol
}

fn runner(shape: RunnerShape, half: Half) -> Runner {
    Runner::new(shape, Some(half)).expect("runner")
}

fn made_with(r: &Runner) -> Made {
    let s = settings("clean", "morgan-g100t", "pp", false);
    make_with("clean.brep.json", &part("clean"), &s, r).expect("make")
}

fn runner_cut(m: &Made) -> Shape {
    let c = m.plan.cuts.iter().find(|c| c.piece == PIECE);
    c.expect("runner cut").shape.clone()
}

/// The script's commands for the runner (each named after the piece).
fn runner_steps(m: &Made) -> Vec<Value> {
    let (mold, _) = scripts(m, false);
    let cmds = mold["commands"].as_array().expect("commands").clone();
    cmds.into_iter()
        .filter(|c| {
            c["params"]["name"]
                .as_str()
                .unwrap_or("")
                .starts_with(PIECE)
        })
        .collect()
}

fn num(v: &Value) -> f64 {
    v.as_f64().expect("number")
}

#[test]
fn full_round_is_the_default_and_its_output_is_unchanged() {
    let plain = made("clean", "morgan-g100t", "pp", false);
    let with = made_with(&Runner::default());
    let json = |m: &Made| serde_json::to_value(m).expect("json");
    assert_eq!(json(&plain), json(&with));
    assert_eq!(scripts(&plain, false), scripts(&with, false));
    assert!(json(&plain)["plan"].get("runner").is_none());
    // Still one cylinder cut straight from the block, its axis on the parting plane.
    let steps = runner_steps(&plain);
    assert_eq!(steps.len(), 1);
    assert_eq!(steps[0]["command"], "solid.cylinder");
    assert_eq!(steps[0]["params"]["targets"][0], MOLD_BODY);
    assert!(close(
        num(&steps[0]["params"]["base"][2]),
        plain.plan.parting,
        1e-6
    ));
}

#[test]
fn trapezoid_and_half_round_have_the_hydraulic_diameter_of_the_round_runner() {
    // PP, runner under 3 in: 0.062 in (MOLD-RUNNER, Bryce vol. III p. 97).
    let d = 0.062 * IN;
    let a = TRAPEZOID_SIDE_DEG.to_radians();
    let t = section(&runner(RunnerShape::Trapezoid, Half::Moving), d)
        .expect("section")
        .expect("one half");
    // Depth = width W (Jones), sides 7 deg: Dh = 2 W (1 - tan a) / (1 - tan a + 1 / cos a).
    let w = d * (1.0 - a.tan() + 1.0 / a.cos()) / (2.0 * (1.0 - a.tan()));
    assert!(close(t.width_mm, w, 1e-9) && close(t.depth_mm, w, 1e-9));
    assert!(close(w / d, 1.0743, 1e-4), "{}", w / d);
    let floor = t.floor_mm.expect("floor");
    assert!(close(floor, w - 2.0 * w * a.tan(), 1e-9));
    let area = w * (w + floor) / 2.0;
    let perim = w + floor + 2.0 * w / a.cos();
    assert!(close(t.area_mm2, area, 1e-9) && close(t.perimeter_mm, perim, 1e-9));
    assert!(close(4.0 * area / perim, d, 1e-9) && close(t.hydraulic_mm, d, 1e-9));
    // Half round: Dh = 2 pi R / (pi + 2) = D, so R = 0.8183 D.
    let h = section(&runner(RunnerShape::HalfRound, Half::Fixed), d)
        .expect("section")
        .expect("one half");
    let r = d * (PI + 2.0) / (2.0 * PI);
    assert!(close(h.width_mm, 2.0 * r, 1e-9) && close(h.depth_mm, r, 1e-9));
    assert!(close(r / d, 0.8183, 1e-4));
    assert!(close(h.hydraulic_mm, d, 1e-9) && h.floor_mm.is_none());
    // Full round has no one-half section; a bad diameter is refused.
    assert!(section(&Runner::default(), d).expect("full").is_none());
    assert!(section(&Runner::default(), 0.0).is_err());
    assert!(section(&Runner::default(), f64::NAN).is_err());
}

#[test]
fn each_one_half_runner_is_in_the_plan_and_lies_in_its_half_only() {
    for shape in [RunnerShape::Trapezoid, RunnerShape::HalfRound] {
        for half in [Half::Fixed, Half::Moving] {
            let m = made_with(&runner(shape, half));
            let p = m.plan.parting;
            let sec = m.plan.runner.as_ref().expect("section in the plan");
            assert_eq!((sec.shape, sec.half), (shape, half));
            assert!(close(sec.round_mm, m.plan.runner_mm, 1e-12));
            let json = serde_json::to_value(&m).expect("json");
            assert!(json["plan"]["runner"]["width_mm"].is_number());
            let cut = runner_cut(&m);
            let (lo, hi) = cut.bounds();
            let s = half.sign();
            // Wholly on its side of the parting plane, and as deep as the section.
            assert!(
                if s > 0.0 {
                    lo[2] >= p - 1e-9
                } else {
                    hi[2] <= p + 1e-9
                },
                "{cut:?}"
            );
            assert!(close(hi[2] - lo[2], sec.depth_mm, 1e-3), "{cut:?}");
            // As wide as the section on the parting plane, over the round runner's length.
            assert!(close(hi[1] - lo[1], sec.width_mm, 1e-3), "{cut:?}");
            let mid = [(lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0, p];
            let at = |dz: f64| [mid[0], mid[1], p + dz];
            assert!(cut.contains(at(s * sec.depth_mm / 2.0)));
            assert!(!cut.contains(at(-s * sec.depth_mm / 2.0)));
            assert!(
                cut.contains([lo[0] + 1e-6, mid[1], p]) && cut.contains([hi[0] - 1e-6, mid[1], p])
            );
            // The volume of the feed counts the section's own area.
            let length = hi[0] - lo[0];
            let tol = 0.03 * sec.area_mm2 * length;
            assert!(
                close(cut.volume(), sec.area_mm2 * length, tol),
                "{}",
                cut.volume()
            );
            assert!(
                m.plan
                    .notes
                    .iter()
                    .any(|n| n.contains("hydraulic diameter"))
            );
            assert_eq!(
                m.plan
                    .notes
                    .iter()
                    .any(|n| n.contains("Jones advises against")),
                shape == RunnerShape::HalfRound
            );
        }
    }
}

#[test]
fn the_gate_is_in_the_half_of_the_runner() {
    // The gate meets the runner: its box overlaps the runner's in Z, not only touches it.
    let z = |m: &Made, piece: &str| {
        let c = m.plan.cuts.iter().find(|c| c.piece == piece);
        let (lo, hi) = c.expect("cut").shape.bounds();
        (lo[2], hi[2])
    };
    for shape in [RunnerShape::Trapezoid, RunnerShape::HalfRound] {
        for half in [Half::Fixed, Half::Moving] {
            let m = made_with(&runner(shape, half));
            let p = m.plan.parting;
            let (g0, g1) = z(&m, "Gate");
            let (r0, r1) = z(&m, PIECE);
            assert!(g1 - g0 > 0.1);
            assert!(
                g1.min(r1) - g0.max(r0) > 0.1,
                "{half:?}: gate {g0}..{g1} runner {r0}..{r1}"
            );
            if half == Half::Fixed {
                assert!(close(g1, p, 1e-6) && g0 < p, "gate {g0}..{g1}");
            } else {
                assert!(close(g0, p, 1e-6) && g1 > p, "gate {g0}..{g1}");
            }
        }
    }
    // Full round: the gate stays on the moving side, as before.
    let m = made_with(&Runner::default());
    let (g0, g1) = z(&m, "Gate");
    assert!(close(g0, m.plan.parting, 1e-6) && g1 > g0);
}

#[test]
fn a_one_half_runner_with_several_cavities_is_refused() {
    for n in [2, 4] {
        let mut s = settings("clean", "morgan-g100t", "pp", false);
        s.cavities = n;
        let r = runner(RunnerShape::Trapezoid, Half::Fixed);
        let e = make_with("clean.brep.json", &part("clean"), &s, &r).expect_err("refused");
        assert!(e.contains("one cavity (--cavities 1)"), "{e}");
        // The full-round runner is not refused by this rule (the layout may refuse for its own).
        let full = make_with("clean.brep.json", &part("clean"), &s, &Runner::default());
        assert!(!full.is_err_and(|e| e.contains("one cavity (--cavities 1)")));
    }
}

#[test]
fn the_script_cuts_a_one_half_runner_only_in_the_chosen_half() {
    for half in [Half::Fixed, Half::Moving] {
        let s = half.sign();
        // Half round: a cylinder tool body, the other half boxed off it, then cut from the block.
        let m = made_with(&runner(RunnerShape::HalfRound, half));
        let p = m.plan.parting;
        let steps = runner_steps(&m);
        let names: Vec<&str> = steps.iter().filter_map(|c| c["command"].as_str()).collect();
        assert_eq!(names, ["solid.cylinder", "solid.box", "solid.combine"]);
        let tool = steps[0]["params"]["body_name"].as_str().expect("tool");
        assert!(
            steps[0]["params"].get("targets").is_none(),
            "the cylinder is not cut whole"
        );
        let trim = &steps[1]["params"];
        assert_eq!(
            (trim["operation"].as_str(), trim["targets"][0].as_str()),
            (Some("cut"), Some(tool))
        );
        let (z0, z1) = (
            num(&trim["corner"][2]),
            num(&trim["corner"][2]) + num(&trim["height"]),
        );
        let r = num(&steps[0]["params"]["radius"]);
        if s > 0.0 {
            assert!(close(z1, p, 1e-6) && z0 < p - r, "{trim}");
        } else {
            assert!(close(z0, p, 1e-6) && z1 > p + r, "{trim}");
        }
        let comb = &steps[2]["params"];
        assert_eq!(
            (comb["target"].as_str(), comb["tools"][0].as_str()),
            (Some(MOLD_BODY), Some(tool))
        );
        // Trapezoid: the foot box in the chosen half, its face extruded back to the parting plane.
        let m = made_with(&runner(RunnerShape::Trapezoid, half));
        let steps = runner_steps(&m);
        let names: Vec<&str> = steps.iter().filter_map(|c| c["command"].as_str()).collect();
        assert_eq!(names, ["solid.box", "solid.extrude", "solid.combine"]);
        let foot = &steps[0]["params"];
        assert!(foot.get("targets").is_none() && foot["body_name"].is_string());
        let (z0, z1) = (
            num(&foot["corner"][2]),
            num(&foot["corner"][2]) + num(&foot["height"]),
        );
        assert!(if s > 0.0 { z0 > p } else { z1 < p }, "{foot}");
        let ex = &steps[1]["params"];
        assert_eq!(ex["taper"], format!("{TRAPEZOID_SIDE_DEG} deg"));
        // "positive" is along the face's outward normal: the face is the foot box's end face on
        // the far side of the parting plane, and the extrude goes back to it (end == p below).
        assert_eq!(ex["direction"], "positive", "{ex}");
        let face_z = num(&ex["face"][2]);
        let end = face_z - s * num(&ex["distance"]);
        assert!(
            close(end, p, 1e-6),
            "the extrude ends on the parting plane: {ex}"
        );
        assert!(if s > 0.0 { face_z > p } else { face_z < p });
        assert_eq!(steps[2]["params"]["target"], MOLD_BODY);
        // Only the section 6.1 commands, as for every mold script.
        let (mold, _) = scripts(&m, false);
        for c in mold["commands"].as_array().expect("commands") {
            assert!(COMMANDS.contains(&c["command"].as_str().unwrap_or("")));
        }
    }
}

#[test]
fn bad_runner_settings_are_refused() {
    assert!(Runner::parse(None, None).expect("default") == Runner::default());
    let t = Runner::parse(Some(" Trapezoid "), Some("MOVING")).expect("trapezoid");
    assert_eq!(
        (t.shape, t.half),
        (RunnerShape::Trapezoid, Some(Half::Moving))
    );
    let e = Runner::parse(Some("square"), None).expect_err("unknown shape");
    assert!(e.contains("full-round, trapezoid or half-round"), "{e}");
    let e = Runner::parse(Some("half-round"), None).expect_err("no half");
    assert!(e.contains("--runner-half fixed|moving"), "{e}");
    let e = Runner::parse(Some("trapezoid"), Some("top")).expect_err("bad half");
    assert!(e.contains("use fixed or moving"), "{e}");
    let e = Runner::parse(Some("full-round"), Some("fixed")).expect_err("full round, one half");
    assert!(e.contains("both halves"), "{e}");
    assert!(Runner::parse(None, Some("moving")).is_err());
    // A gravity mold has no injection runner.
    let s = settings("thick", "gravity-permanent", "aluminium-a356", false);
    let r = runner(RunnerShape::Trapezoid, Half::Moving);
    let e = make_with("thick.brep.json", &part("thick"), &s, &r).expect_err("gravity");
    assert!(e.contains("injection mold"), "{e}");
    assert!(make("thick.brep.json", &part("thick"), &s).is_ok());
}

fn mold_cli(args: &[&str]) -> (i32, String, String) {
    let o = std::process::Command::new(env!("CARGO_BIN_EXE_mold"))
        .args(args)
        .output()
        .expect("run mold");
    let text = |b: &[u8]| String::from_utf8_lossy(b).into_owned();
    (
        o.status.code().unwrap_or(-1),
        text(&o.stdout),
        text(&o.stderr),
    )
}

#[test]
fn the_cli_takes_runner_and_runner_half() {
    let dir = std::env::temp_dir().join(format!("mold-runner-cli-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("dir");
    let out = dir.join("m.json");
    let out_s = out.to_str().expect("path");
    let clean = make_common::data("parts/clean.brep.json");
    let base = [
        "make",
        clean.as_str(),
        "--machine",
        "morgan-g100t",
        "--part-body",
        "clean",
        "--out",
        out_s,
    ];
    let with = |more: &[&str]| {
        let mut a = base.to_vec();
        a.extend_from_slice(more);
        mold_cli(&a)
    };
    let (code, json, err) = with(&[
        "--runner",
        "trapezoid",
        "--runner-half",
        "moving",
        "--format",
        "json",
    ]);
    assert_eq!(code, 0, "{err}");
    let v: Value = serde_json::from_str(&json).expect("json");
    assert_eq!(v["plan"]["runner"]["shape"], "trapezoid");
    assert_eq!(v["plan"]["runner"]["half"], "moving");
    let script = std::fs::read_to_string(&out).expect("script");
    assert!(
        script.contains(&format!("{PIECE} foot")),
        "the trapezoid's steps are in the script"
    );
    let (code, text, err) = with(&["--runner", "half-round", "--runner-half", "fixed"]);
    assert_eq!(code, 0, "{err}");
    assert!(
        text.contains("half-round runner") && text.contains("fixed half"),
        "{text}"
    );
    let script = std::fs::read_to_string(&out).expect("script");
    assert!(script.contains(&format!("{PIECE} other half")));
    let (code, json, err) = with(&["--runner", "full-round", "--format", "json"]);
    assert_eq!(code, 0, "{err}");
    let v: Value = serde_json::from_str(&json).expect("json");
    assert!(v["plan"].get("runner").is_none());
    for (more, says) in [
        (
            &["--runner", "square"][..],
            "full-round, trapezoid or half-round",
        ),
        (&["--runner", "trapezoid"][..], "--runner-half fixed|moving"),
        (
            &["--runner", "half-round", "--runner-half", "up"][..],
            "use fixed or moving",
        ),
        (&["--runner-half", "fixed"][..], "both halves"),
        (&["--runner"][..], "--runner needs a value"),
    ] {
        let (code, _, err) = with(more);
        assert_eq!((code, err.contains(says)), (2, true), "{more:?}: {err}");
    }
    let thick = make_common::data("parts/thick.brep.json");
    let (code, _, err) = mold_cli(&[
        "make",
        &thick,
        "--process",
        "gravity-permanent",
        "--material",
        "aluminium-a356",
        "--part-body",
        "thick",
        "--out",
        out_s,
        "--runner",
        "trapezoid",
        "--runner-half",
        "fixed",
    ]);
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(
        (code, err.contains("for an injection mold")),
        (2, true),
        "{err}"
    );
}
