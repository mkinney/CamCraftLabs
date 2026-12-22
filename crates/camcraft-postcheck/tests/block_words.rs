//! The words of G5, G5.1, G43.2 and M66 blocks that LinuxCNC (LinuxCNC Documentation 2.9.7, pp. 938,
//! 953 and 983) and PathPilot (Tormach Knowledge Base, Programming 1100MX, p. 21) refuse.
//! CamCraftLabs#663.

use camcraft_postcheck::{Binding, Category, Cite, Severity, check};

const START: &str = "G21 G17 G90 G94 G40 G49 G80\nG54\nS500 M3\nF100\nG0 X0 Y0\n";

/// `(line after START, message, page)` of each `block-words` finding; each is an error.
fn run(control: &str, body: &str) -> Vec<(usize, String, u32)> {
    let b = Binding::builtin(control).expect("binding");
    let r = check(&format!("{START}{body}"), &b, None).expect("check");
    r.findings
        .iter()
        .filter(|f| f.check == "block-words")
        .map(|f| {
            assert_eq!(f.category, Category::BlockWords);
            assert_eq!(f.severity, Severity::Error);
            let page = match &f.cite {
                Cite::Fact { fact, .. } => fact.page,
                other => panic!("not a fact: {other:?}"),
            };
            (f.line - 5, f.message.clone(), page)
        })
        .collect()
}

/// The messages of the findings on LinuxCNC.
fn messages(body: &str) -> Vec<String> {
    run("linuxcnc", body).into_iter().map(|f| f.1).collect()
}

#[test]
fn a_good_spline_series_has_no_finding() {
    let body = "G5 X1 Y1 I0 J1 P0 Q-1\nG5 X2 Y2 P0 Q-1\n(note)\nM8\nG5 X3 Y1 P0 Q-1\n\
                G5.1 X4 Y0 I1\nG5.1 X5 Y0 I0 J1\n";
    assert_eq!(run("linuxcnc", body), []);
}

#[test]
fn g5_needs_p_and_q() {
    assert_eq!(
        run("linuxcnc", "G5 X1 Y1 I0 J1 P0\nG5 X2 Y2\n"),
        [
            (1, "G5 with no Q word".into(), 938),
            (2, "G5 with no P and Q word".into(), 938)
        ]
    );
}

#[test]
fn g5_takes_i_and_j_together() {
    let body = "G5 X1 Y1 I0 J1 P0 Q-1\nG5 X2 Y2 I1 P0 Q-1\n";
    assert_eq!(messages(body), ["G5 with I but no J"]);
}

#[test]
fn the_first_g5_needs_i_and_j() {
    let first = "G5 is the first of a series, with no I and J";
    assert_eq!(messages("G5 X1 Y1 P0 Q-1\n"), [first]);
    // Another motion ends the series.
    let body = "G5 X1 Y1 I0 J1 P0 Q-1\nG1 X2\nG5 X3 Y1 P0 Q-1\n";
    assert_eq!(run("linuxcnc", body), [(3, first.into(), 938)]);
    // A G5.1 is a known motion too, so the G5 after it is the first of a new series.
    let body = "G5.1 X1 Y1 I1\nG5 X2 Y2 P0 Q-1\n";
    assert_eq!(run("linuxcnc", body), [(2, first.into(), 938)]);
    // A G43.2 with no axis words is not a motion: what was known before it stays.
    let body = "G43.2 H1\nG5 X1 Y1 P0 Q-1\n";
    assert_eq!(run("linuxcnc", body), [(2, first.into(), 938)]);
}

#[test]
fn a_g5_after_a_line_that_is_not_followed_is_not_called_the_first() {
    for before in [
        "o<curve> call",
        "G5 X#1 Y1 I0 J1 P0 Q-1",
        "G5.2 X1 Y1 P1 L3",
    ] {
        let body = format!("{before}\nG5 X3 Y1 P0 Q-1\n");
        assert_eq!(messages(&body), Vec::<String>::new(), "{before}");
    }
    // In a branch that may not run, the G5 before it may be the last motion or not.
    let body = "o1 if [#1 EQ 1]\nG5 X1 Y1 I0 J1 P0 Q-1\no1 endif\nG5 X3 Y1 P0 Q-1\n";
    assert_eq!(messages(body), Vec::<String>::new());
}

#[test]
fn a_spline_moves_x_and_y_in_g17_only() {
    assert_eq!(
        messages("G5 X1 Y1 Z1 A2 I0 J1 P0 Q-1\nG5.1 X1 Y1 Z1 I1\n"),
        ["G5 with a word for Z and A", "G5.1 with a word for Z"]
    );
    assert_eq!(
        messages("G18\nG5 X1 Y1 I0 J1 P0 Q-1\nG19 G5.1 X1 Y1 I1\nG17 G5.1 X1 Y1 I1\n"),
        [
            "G5 in G18: the plane must be G17",
            "G5.1 in G19: the plane must be G17"
        ]
    );
    // The planes G17.1, G18.1 and G19.1 are not G17 either.
    for plane in ["G17.1", "G18.1", "G19.1"] {
        let body = format!("{plane}\nG5 X1 Y1 I0 J1 P0 Q-1\n{plane} G5.1 X1 Y1 I1\n");
        assert_eq!(
            messages(&body),
            [
                format!("G5 in {plane}: the plane must be G17"),
                format!("G5.1 in {plane}: the plane must be G17")
            ],
            "{plane}"
        );
    }
    assert_eq!(
        messages("G17.1\nG17\nG5 X1 Y1 I0 J1 P0 Q-1\n"),
        Vec::<String>::new()
    );
}

#[test]
fn g5_1_needs_an_offset_other_than_zero() {
    for words in ["", " I0", " I0 J0.0"] {
        assert_eq!(
            messages(&format!("G5.1 X1 Y1{words}\n")),
            ["G5.1 with no I or J other than zero"],
            "{words}"
        );
    }
}

#[test]
fn g43_2_takes_h_or_axis_words() {
    assert_eq!(
        run("linuxcnc", "G43.2\nG43.2 H2 Z0.1\nG43.2 H2\nG43.2 Z0.1\n"),
        [
            (
                1,
                "G43.2 with no H, X, Y, Z, A, B, C, U, V or W word".into(),
                953
            ),
            (2, "G43.2 with both H and Z".into(), 953)
        ]
    );
}

#[test]
fn m66_reads_one_input_and_waits_with_a_time() {
    assert_eq!(
        run(
            "linuxcnc",
            "M66 P0 E0 L0\nM66 P0 L3 Q0\nM66 P0 L3\nM66 E0 L1 Q5\n"
        ),
        [
            (1, "M66 with both P and E".into(), 983),
            (
                2,
                "M66 with L other than zero needs a Q other than zero".into(),
                983
            ),
            (
                3,
                "M66 with L other than zero needs a Q other than zero".into(),
                983
            ),
            (4, "M66 with E and a L other than zero".into(), 983)
        ]
    );
    let good = "M66 P0 L3 Q5\nM66 P0 L0\nM66 P0 L0 Q0\nM66 E0 L0\nM66 P1\n";
    assert_eq!(run("linuxcnc", good), []);
}

#[test]
fn pathpilot_has_the_fact_of_the_wait_time_only() {
    assert_eq!(
        run(
            "tormach-pathpilot",
            "M66 P0 L3\nM66 P0 E0 L0\nM66 P0 L3 Q5\n"
        ),
        [(
            1,
            "M66 with L other than zero needs a Q other than zero".into(),
            21
        )]
    );
}

#[test]
fn controls_with_no_fact_do_not_check_it_and_say_so() {
    for control in ["haas-ngc-mill", "fanuc-0if-mc"] {
        assert_eq!(run(control, "G5 X1\nM66 L3\nG43.2\n"), [], "{control}");
    }
    let b = Binding::builtin("haas-ngc-mill").expect("binding");
    let r = check(START, &b, None).expect("check");
    assert!(r.not_covered().any(|c| c == Category::BlockWords));
}

/// FANUC 0i-F cancels G74, G76, G84 and G85 when a group 01 code shares the block
/// (B-64694EN-2/01, pp. 45, 47, 58 and 60).
#[test]
fn a_fanuc_cycle_with_a_group_01_code_in_its_block_is_refused() {
    let body = "G84 G01 X1 Y1 Z-5 R1 F50\nG80\nG0 G74 X2 Z-5 R1 F50\nG80\n\
                G76 G02 X3 Z-5 R1 Q0.1\nG80\nG85 G0 G1 X4 Z-5 R1\nG80\n";
    assert_eq!(
        run("fanuc-0if-mc", body),
        [
            (1, "G84 with G1 in the same block".into(), 58),
            (3, "G74 with G0 in the same block".into(), 45),
            (5, "G76 with G2 in the same block".into(), 47),
            (7, "G85 with G0 and G1 in the same block".into(), 60),
        ]
    );
}

#[test]
fn a_fanuc_cycle_in_its_own_block_and_other_cycles_pass() {
    // The cycle alone, a motion code after G80, and G81 (no 0i-F fact here) are not findings.
    let body = "G84 X1 Y1 Z-5 R1 F50\nG80\nG1 X2 F100\nG81 G1 X3 Z-5 R1\nG80\n";
    assert_eq!(run("fanuc-0if-mc", body), []);
    let b = Binding::builtin("fanuc-0if-mc").expect("binding");
    let r = check(START, &b, None).expect("check");
    assert!(!r.not_covered().any(|c| c == Category::BlockWords));
}

#[test]
fn a_code_list_that_does_not_parse_refuses_the_binding() {
    let rule = |list: &str| {
        format!(
            r#"{{"control": "x", "rules": [{{"check": "block-words", "codes": ["G84"],
              "form": {{"no_code": {list}}}, "severity": "error",
              "fact": {{"subject": "G84", "qualifier": "", "predicate": "p", "object": "o",
                        "source": "s", "page": 1}}}}]}}"#
        )
    };
    assert!(Binding::from_json(&rule(r#"["G01"]"#)).is_ok());
    assert!(Binding::from_json(&rule(r#"["G00", "g1", "G43.4", "M66"]"#)).is_ok());
    assert!(Binding::from_json(&rule(r#"["G01", "G0X"]"#)).is_err());
    assert!(Binding::from_json(&rule("[]")).is_err());
    for bad in [
        "GNaN", "Ginf", "G1e3", "G-1", "G+1", "X1", "T1", "G", "G1.", "G.5", "G1.25", "G99999",
        "G1e400",
    ] {
        let list = format!(r#"["{bad}"]"#);
        assert!(Binding::from_json(&rule(&list)).is_err(), "{bad} loaded");
    }
}
