//! Living hinges (MOLD-HINGE, CamCraftLabs#626). The part tests run on the strips of
//! data/mold/test-parts (tools/mold-parts/make_parts_hinge.py): PP, two panels 1.5 mm thick
//! joined by a groove with a flat floor (the web), the hinge marked by its floor and its rounds.
//! The judgement tests run on constructed readings, for the cases of the issue that need no part.

mod common;

use common::data;
use findings::{Finding, Severity};
use machinability::brep::Brep;
use mold::hinge::{Reading, judge};
use mold::{Check, Settings};

fn path(name: &str) -> String {
    data(&format!("test-parts/{name}.brep.json"))
}

/// The hinge faces of a strip: the floor of the groove (the flat face that faces +Y at the
/// web's height) and the four rounds.
fn hinge_faces(name: &str) -> Vec<usize> {
    let text = std::fs::read_to_string(path(name)).expect("part");
    let b = Brep::from_json(&text).expect("brep");
    b.faces
        .iter()
        .filter(|f| {
            f.kind == "cylinder"
                || (f.kind == "plane"
                    && f.normal[1] > 0.99
                    && f.vertices.iter().all(|v| (v[1] - 0.4).abs() < 1e-6))
        })
        .map(|f| f.id)
        .collect()
}

fn with(hinge: bool, name: &str, f: impl FnOnce(&mut Settings)) -> Result<Check, String> {
    let mut s = Settings::default();
    if hinge {
        s.hinges.push(hinge_faces(name));
    }
    f(&mut s);
    mold::check_file(&path(name), &s)
}

fn run(name: &str) -> Check {
    with(true, name, |_| {}).expect("check")
}

fn of<'a>(c: &'a Check, rule: &str) -> Vec<&'a Finding> {
    c.report
        .findings
        .iter()
        .filter(|f| f.rule_id == rule)
        .collect()
}

fn listing(c: &Check) -> String {
    c.report
        .findings
        .iter()
        .map(|f| format!("{} {:?}: {}", f.rule_id, f.severity, f.what))
        .collect::<Vec<_>>()
        .join("\n")
}

/// A gate on the flat bottom face, `d` mm (clear) from the edge of the web's floor: the floor's
/// edge is at x = 0.75 and y = 0.4, so the gate is at x = 0.75 + sqrt(d^2 - 0.4^2).
fn gate_at(d: f64) -> [f64; 3] {
    [0.75 + (d * d - 0.16).sqrt(), 0.0, 30.0]
}

#[test]
fn a_marked_hinge_with_web_0_4_land_1_5_and_radius_0_5_passes() {
    let c = run("hinge_ok");
    assert!(of(&c, "MOLD-HINGE").is_empty(), "{}", listing(&c));
    assert!(of(&c, "MOLD-WALL").is_empty(), "{}", listing(&c));
    assert!(of(&c, "MOLD-THICK").is_empty(), "{}", listing(&c));
}

#[test]
fn without_the_mark_the_web_is_a_wall_below_the_minimum() {
    // what the issue calls wrong today: the unmarked hinge is a MOLD-WALL finding
    let c = with(false, "hinge_ok", |_| {}).expect("check");
    assert!(
        of(&c, "MOLD-WALL")
            .iter()
            .any(|f| f.what.contains("0.4") || f.what.contains("thinner")),
        "{}",
        listing(&c)
    );
    assert!(of(&c, "MOLD-HINGE").is_empty());
}

#[test]
fn a_land_of_0_8_mm_is_costly_against_3_x_the_web() {
    let c = run("hinge_short");
    let f = of(&c, "MOLD-HINGE");
    assert_eq!(f.len(), 1, "{}", listing(&c));
    assert_eq!(f[0].severity, Severity::Costly);
    assert!(f[0].what.contains("2.00 x the web"), "{}", f[0].what);
    let w = &f[0].why;
    assert!(w.measured.as_deref().is_some_and(|m| m.contains("0.80 mm")));
    assert!(w.limit.as_deref().is_some_and(|l| l.contains("1.20 mm")));
    // the panel text shows web, land, radius and gate distance against the limits
    for part in [
        "web 0.40",
        "land 0.80",
        "shoulder radius 0.50",
        "no gate set",
    ] {
        assert!(w.text.contains(part), "{part}: {}", w.text);
    }
    assert!(of(&c, "MOLD-WALL").is_empty(), "{}", listing(&c));
}

#[test]
fn a_shoulder_radius_of_0_1_mm_is_costly_against_0_38_mm() {
    let c = run("hinge_sharp");
    let f = of(&c, "MOLD-HINGE");
    assert_eq!(f.len(), 1, "{}", listing(&c));
    assert_eq!(f[0].severity, Severity::Costly);
    assert!(f[0].what.contains("0.10 mm"), "{}", f[0].what);
    let w = &f[0].why;
    assert!(w.limit.as_deref().is_some_and(|l| l.contains("0.38 mm")));
}

#[test]
fn a_gate_1_mm_from_the_hinge_is_costly_and_a_far_gate_is_not() {
    let c = with(true, "hinge_ok", |s| s.gates.push(gate_at(1.0))).expect("check");
    let f = of(&c, "MOLD-HINGE");
    assert_eq!(f.len(), 1, "{}", listing(&c));
    assert_eq!(f[0].severity, Severity::Costly);
    assert!(
        f[0].what.contains("1.00 mm from the hinge"),
        "{}",
        f[0].what
    );
    assert!(
        f[0].why.text.contains("gate distance 1.00 mm"),
        "{}",
        f[0].why.text
    );
    let far = with(true, "hinge_ok", |s| s.gates.push([15.0, 0.0, 30.0])).expect("check");
    assert!(of(&far, "MOLD-HINGE").is_empty(), "{}", listing(&far));
    // a gate just outside one land length (1.5 mm) passes
    let edge = with(true, "hinge_ok", |s| s.gates.push(gate_at(1.6))).expect("check");
    assert!(of(&edge, "MOLD-HINGE").is_empty(), "{}", listing(&edge));
}

#[test]
fn the_same_passing_hinge_in_abs_is_a_note() {
    let c = with(true, "hinge_ok", |s| s.material = "abs".into()).expect("check");
    let f = of(&c, "MOLD-HINGE");
    assert_eq!(f.len(), 1, "{}", listing(&c));
    assert_eq!(f[0].severity, Severity::Note);
    assert!(f[0].what.contains("abs"), "{}", f[0].what);
}

#[test]
fn a_mark_that_is_not_a_hinge_is_refused() {
    let bad = |faces: Vec<usize>| {
        let mut s = Settings::default();
        s.hinges.push(faces);
        mold::check_file(&path("hinge_ok"), &s)
    };
    assert!(bad(vec![]).is_err_and(|e| e.contains("give the faces")));
    assert!(bad(vec![9999]).is_err_and(|e| e.contains("not a face of the part")));
    // the rounds alone have no flat face of a web
    let rounds: Vec<usize> = {
        let text = std::fs::read_to_string(path("hinge_ok")).expect("part");
        let b = Brep::from_json(&text).expect("brep");
        let r = b.faces.iter().filter(|f| f.kind == "cylinder");
        r.map(|f| f.id).collect()
    };
    assert!(bad(rounds).is_err_and(|e| e.contains("flat face of the web")));
}

#[test]
fn a_hinge_mark_is_refused_for_casting() {
    let mut s = Settings {
        process: "gravity-permanent".into(),
        material: "aluminium-a356".into(),
        ..Settings::default()
    };
    s.hinges.push(hinge_faces("hinge_ok"));
    let e = mold::check_file(&path("hinge_ok"), &s).expect_err("refused");
    assert!(e.contains("injection"), "{e}");
}

#[test]
fn the_hinge_marks_come_in_by_mcp_and_by_the_command_line() {
    let args = serde_json::json!({ "path": "x", "hinges": [[1, 2, 3], [7]] });
    let s = mold::mcp::settings_from(&args).expect("settings");
    assert_eq!(s.hinges, vec![vec![1, 2, 3], vec![7]]);
    let bad = serde_json::json!({ "path": "x", "hinges": [1, 2] });
    assert!(mold::mcp::settings_from(&bad).is_err());
    let mut s = Settings::default();
    let args: Vec<String> = ["--hinge", "F3,F4", "--hinge", "9"]
        .iter()
        .map(|a| a.to_string())
        .collect();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        assert!(mold::render_cli::check_option(a, &mut it, &mut s).expect("option"));
    }
    assert_eq!(s.hinges, vec![vec![3, 4], vec![9]]);
}

fn reading() -> Reading {
    Reading {
        web: 0.4,
        land: 1.5,
        radius: Some(0.5),
        gate: None,
        weld: None,
        material: "pp".into(),
        faces: vec![3, 4],
        at: [0.0; 3],
    }
}

fn judged(r: &Reading) -> Vec<(Severity, String)> {
    let rules = mold::rules::rules().expect("rules");
    judge(&rules, r)
        .expect("judge")
        .into_iter()
        .map(|h| (h.finding.severity, h.finding.what))
        .collect()
}

#[test]
fn the_judgement_follows_the_limits_of_the_issue() {
    assert!(judged(&reading()).is_empty());
    // land: costly under 3 x the web, the limit itself passes
    let at_limit = Reading {
        land: 1.2,
        ..reading()
    };
    assert!(judged(&at_limit).is_empty());
    let short = Reading {
        land: 0.8,
        ..reading()
    };
    assert_eq!(judged(&short).len(), 1);
    // radius: costly under 0.38 mm, a missing round counts as a sharp shoulder
    assert!(
        judged(&Reading {
            radius: Some(0.38),
            ..reading()
        })
        .is_empty()
    );
    assert_eq!(
        judged(&Reading {
            radius: Some(0.1),
            ..reading()
        })
        .len(),
        1
    );
    let sharp = judged(&Reading {
        radius: None,
        ..reading()
    });
    assert_eq!(sharp.len(), 1);
    assert!(sharp[0].1.contains("no round"), "{}", sharp[0].1);
    // web: a note outside 0.38 to 0.51 mm, on either side
    for web in [0.3, 0.6] {
        let r = Reading {
            web,
            land: 3.0,
            ..reading()
        };
        let j = judged(&r);
        assert_eq!(j.len(), 1, "{j:?}");
        assert_eq!(j[0].0, Severity::Note);
    }
    assert!(
        judged(&Reading {
            web: 0.51,
            land: 1.53,
            ..reading()
        })
        .is_empty()
    );
}

#[test]
fn a_weld_line_at_the_hinge_and_a_gate_beside_it_are_costly() {
    let weld = Reading {
        weld: Some("weld line (estimate) where the fronts of two gates meet".into()),
        ..reading()
    };
    let j = judged(&weld);
    assert_eq!(j.len(), 1, "{j:?}");
    assert_eq!(j[0].0, Severity::Costly);
    assert!(j[0].1.contains("weld line crosses the hinge"), "{}", j[0].1);
    let gate = Reading {
        gate: Some(1.0),
        ..reading()
    };
    assert_eq!(judged(&gate).len(), 1);
    assert!(
        judged(&Reading {
            gate: Some(1.5),
            ..reading()
        })
        .is_empty()
    );
}

#[test]
fn a_gate_on_each_panel_puts_the_weld_line_in_the_hinge() {
    let two = |s: &mut Settings| {
        s.gates.push([-15.0, 0.0, 30.0]);
        s.gates.push([15.0, 0.0, 30.0]);
    };
    let c = with(true, "hinge_ok", two).expect("check");
    let f = of(&c, "MOLD-HINGE");
    assert_eq!(f.len(), 1, "{}", listing(&c));
    assert_eq!(f[0].severity, Severity::Costly);
    assert!(
        f[0].what.contains("weld line crosses the hinge"),
        "{}",
        f[0].what
    );
    // the gates are far from the hinge: only the weld line is reported
    assert!(!f[0].what.contains("gate stands"), "{}", f[0].what);
    // the weld line is advice (a hint) and stays in the hints
    assert!(c.hints.iter().any(|h| h.rule_id == "MOLD-WELD"));
    // an unmarked hinge has no MOLD-HINGE finding
    let plain = with(false, "hinge_ok", two).expect("check");
    assert!(of(&plain, "MOLD-HINGE").is_empty(), "{}", listing(&plain));
}

#[test]
fn degenerate_numbers_give_an_error_not_a_panic() {
    let rules = mold::rules::rules().expect("rules");
    for bad in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert!(
            judge(
                &rules,
                &Reading {
                    web: bad,
                    ..reading()
                }
            )
            .is_err()
        );
        assert!(
            judge(
                &rules,
                &Reading {
                    land: bad,
                    ..reading()
                }
            )
            .is_err()
        );
    }
}
