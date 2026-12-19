//! G53 moves in the states where a control refuses them, and the spindle maximum in G96: each is
//! a cited finding or a "not checked" line, never silence. Our own programs (CamCraftLabs#663).

use camcraft_postcheck::{Binding, Limits, Report, binding::BUILTIN, check};

const HEAD: &str = "G21 G17 G90 G91.1 G94 G40 G49 G80\nG54\nT1 M6\nG43 H1\nS1000 M3\nG0 X0 Y0 Z0\n";
/// The line of the first block after [`HEAD`].
const FIRST: usize = 7;
/// The controls with a fact that G53 needs G0 or G1.
const CITED: [&str; 2] = ["linuxcnc", "tormach-pathpilot"];

fn run(control: &str, program: &str) -> Report {
    let b = Binding::builtin(control).expect("binding");
    let l = r#"{"units":"mm","source":"probe","x":[-100,100],"feed_max":100,"spindle_max":2000}"#;
    let l = Limits::from_json(l).expect("limits");
    check(program, &b, Some(&l)).expect("check")
}

fn after_head(control: &str, body: &str) -> Report {
    run(control, &format!("{HEAD}{body}"))
}

/// The lines, counted from the first block of the body, listed for a reason that has `why`.
fn listed(r: &Report, why: &str) -> Vec<usize> {
    let hit = r.skipped.iter().filter(|s| s.reason.contains(why));
    hit.map(|s| s.line + 1 - FIRST).collect()
}

fn found(r: &Report, check: &str) -> Vec<usize> {
    let hit = r.findings.iter().filter(|f| f.check == check);
    hit.map(|f| f.line + 1 - FIRST).collect()
}

#[test]
fn g53_outside_g0_and_g1_is_refused_or_listed() {
    for (body, line) in [
        ("G80\nG53 X5 F900\n", 2),
        ("G81 X1 Z-1 R1 F50\nG53 X5 F900\n", 2),
        ("G2 X1 Y1 I1 J0 F50\nG53 X5 F900\n", 2),
        ("G33.1 Z-10 K1\nG53 Z-5 K1\n", 2),
        ("G53 G2 X1 Y1 I1 J0 F50\n", 1),
    ] {
        for control in BUILTIN {
            let r = after_head(control, body);
            let cited = CITED.contains(&control);
            let (error, line_only) = if cited {
                (vec![line], vec![])
            } else {
                (vec![], vec![line])
            };
            assert_eq!(found(&r, "machine-move-mode"), error, "{control} {body}");
            assert_eq!(r.fails(), cited, "{control} {body}: {:?}", r.findings);
            assert_eq!(listed(&r, "G53 move in G"), line_only, "{control} {body}");
        }
    }
}

#[test]
fn g53_in_g0_or_g1_is_clean() {
    for control in BUILTIN {
        let r = after_head(control, "G53 X5\nG80\nG53 G0 Z0\nG53 G1 Z-1 F50\nG53 X6\n");
        assert!(r.findings.is_empty(), "{control}: {:?}", r.findings);
        assert!(r.skipped.is_empty(), "{control}: {:?}", r.skipped);
        assert_eq!(r.checked.feed_moves, 2, "{control}");
    }
}

#[test]
fn g53_before_any_motion_mode_is_listed() {
    for control in BUILTIN {
        let r = run(control, "G21 G17 G90 G54\nG53 X5\n");
        let lines: Vec<usize> = r.skipped.iter().map(|s| s.line).collect();
        assert_eq!(lines, [2], "{control}: {:?}", r.skipped);
        assert!(r.skipped[0].reason.contains("no known motion mode"));
    }
}

#[test]
fn g53_under_cutter_comp_is_refused_where_a_fact_says_so() {
    let body = "G41 D1 G1 X1 F50\nG53 G0 Z0\nG40 G53 G0 Z0\n";
    for control in BUILTIN {
        let r = after_head(control, body);
        let want: &[usize] = if CITED.contains(&control) { &[2] } else { &[] };
        assert_eq!(found(&r, "machine-move-under-comp"), want, "{control}");
    }
}

#[test]
fn a_listed_g53_move_in_a_cycle_keeps_the_cycle_words() {
    // Haas needs a Z in a cycle: the one of the G53 block is not lost.
    let r = after_head("haas-ngc-mill", "G53 G81 X1 Z-1 R1 F50\nX2\n");
    assert!(r.findings.is_empty(), "{:?}", r.findings);
}

#[test]
fn the_category_is_not_covered_without_a_fact() {
    for control in BUILTIN {
        let r = after_head(control, "");
        let open = r.not_covered().any(|c| c.name() == "machine moves (G53)");
        assert_eq!(open, !CITED.contains(&control), "{control}");
    }
}

#[test]
fn a_surface_speed_is_listed_not_compared() {
    for control in BUILTIN {
        let r = after_head(control, "G96 S5000 M3\nG1 X1 F50\nG97 S1500\nS2500\n");
        assert_eq!(listed(&r, "surface speed (G96)"), [1], "{control}");
        assert_eq!(found(&r, "spindle-max"), [4], "{control}");
        let r = after_head(control, "M98 P100\nS5000 M3\nG97 S5000\n");
        assert_eq!(listed(&r, "spindle mode"), [2], "{control}");
        assert_eq!(found(&r, "spindle-max"), [3], "{control}");
    }
}

#[test]
fn a_surface_speed_is_not_listed_without_a_spindle_maximum() {
    let b = Binding::builtin("linuxcnc").expect("binding");
    let r = check(&format!("{HEAD}G96 S5000 M3\n"), &b, None).expect("check");
    assert!(r.skipped.is_empty(), "{:?}", r.skipped);
}
