//! Words that name a tool (T, H, D, the P of G10 L1, L10 and L11): a number that no tool can have, and
//! a tool that is not in the user's tool table (CamCraftLabs#663). Our own programs.

use camcraft_postcheck::{Binding, Category, Cite, Limits, Report, Severity, TableUse, check};

const HEAD: &str = "G21 G17 G90 G94 G40 G49 G80\nG54\nT1 M6\nG43 H1\nS1000 M3\nG0 X0 Y0 Z5\n";
/// The line of the first block after [`HEAD`].
const FIRST: usize = 7;
const LINUXCNC: &str = "linuxcnc";
const PATHPILOT: &str = "tormach-pathpilot";
const HAAS: &str = "haas-ngc-mill";
const FANUC: &str = "fanuc-0if-mc";

fn table(tools: &str) -> Limits {
    let text = format!(r#"{{"units":"mm","source":"my tool list","tools":{tools}}}"#);
    Limits::from_json(&text).expect("limits")
}

fn after_head(control: &str, limits: Option<&Limits>, body: &str) -> Report {
    let b = Binding::builtin(control).expect("binding");
    check(&format!("{HEAD}{body}\n"), &b, limits).expect("check")
}

/// `(line of the body, check)` of each tool finding.
fn found(control: &str, limits: Option<&Limits>, body: &str) -> Vec<(usize, &'static str)> {
    let r = after_head(control, limits, body);
    r.findings
        .iter()
        .filter(|f| f.category == Category::ToolNumbers)
        .map(|f| (f.line + 1 - FIRST, f.check))
        .collect()
}

#[test]
fn a_g10_that_names_no_tool_is_refused_without_a_tool_table() {
    for control in [LINUXCNC, PATHPILOT] {
        for body in [
            "G10 L1 Z1",
            "G10 L1 P0 Z1",
            "G10 L10 Z1",
            "G10 L10 P0 Z1",
            "G10 L11 Z1",
            "G10 L11 P0 Z1",
            "G10 L1 P-1 Z1",
            "G10 L1 P1.5 Z1",
        ] {
            assert_eq!(
                found(control, None, body),
                [(1, "tool-number")],
                "{control} {body}"
            );
        }
        for body in [
            "G10 L1 P1 Z1",
            "G10 L10 P7 Z1",
            "G10 L11 P2. Z1",
            "G10 L2 P0 X0",
        ] {
            assert_eq!(found(control, None, body), [], "{control} {body}");
        }
    }
}

#[test]
fn d0_is_refused_on_pathpilot_only() {
    for code in ["G41", "G42"] {
        let body = format!("{code} D0\nG1 X5 F100\nG40\nG1 X9");
        assert_eq!(found(PATHPILOT, None, &body), [(1, "tool-number")]);
        assert_eq!(found(LINUXCNC, None, &body), []);
        for control in [LINUXCNC, PATHPILOT] {
            assert_eq!(found(control, None, &body.replace("D0", "D1")), []);
            assert_eq!(found(control, None, &body.replace(" D0", "")), []);
            let bad = body.replace("D0", "D1.5");
            assert_eq!(found(control, None, &bad), [(1, "tool-number")]);
        }
    }
    // The D of G41.1 is a diameter.
    assert_eq!(found(PATHPILOT, None, "G41.1 D0\nG1 X5 F100"), []);
    assert_eq!(found(LINUXCNC, Some(&table("[1]")), "G41.1 D6.5"), []);
}

#[test]
fn a_tool_that_is_not_in_the_table_is_refused_on_linuxcnc() {
    let t = table("[1,[10,12]]");
    for body in [
        "T2",
        "T13 M6",
        "T10.5",
        "G43 H9",
        "G43.2 H9",
        "G41 D2",
        "G42 D2",
        "G10 L1 P2 Z1",
        "G10 L10 P2 Z1",
        "G10 L11 P2 Z1",
    ] {
        let r = after_head(LINUXCNC, Some(&t), body);
        let f = r.findings.iter().find(|f| f.check == "tool-not-in-table");
        let f = f.unwrap_or_else(|| panic!("{body}: {:?}", r.findings));
        assert_eq!((f.line, f.severity), (FIRST, Severity::Error), "{body}");
        assert!(f.message.contains("my tool list"), "{}", f.message);
        assert!(matches!(f.cite, Cite::Fact { .. }));
        assert_eq!(found(LINUXCNC, None, body), [], "no table: {body}");
        if body != "T10.5" {
            let all = table("[[1,20]]");
            assert_eq!(found(LINUXCNC, Some(&all), body), [], "{body}");
        }
    }
    assert_eq!(found(LINUXCNC, Some(&t), "T10 M6\nG43 H11\nG43.2 H12"), []);
}

#[test]
fn tool_0_depends_on_the_changer_and_is_listed_when_a_table_is_given() {
    for body in ["T0 M6", "G43 H0", "G41 D0", "G42 D0"] {
        let r = after_head(LINUXCNC, Some(&table("[1]")), body);
        assert_eq!(r.findings, [], "{body}");
        assert!(r.skipped.iter().any(|s| s.reason.contains("tool changer")));
        for limits in [None, Some(table("[0,1]"))] {
            let r = after_head(LINUXCNC, limits.as_ref(), body);
            assert_eq!((r.findings.len(), r.skipped_total), (0, 0), "{body}");
        }
    }
}

#[test]
fn a_negative_number_is_reported_once() {
    let t = table("[1]");
    for body in ["T-1", "G43 H-1", "G43.2 H-1", "G41 D-1"] {
        let r = after_head(LINUXCNC, Some(&t), body);
        assert_eq!(r.findings.len(), 1, "{body}: {:?}", r.findings);
    }
}

#[test]
fn the_report_says_whether_a_table_was_used() {
    let t = table("[1]");
    let covered = |r: &Report| !r.not_covered().any(|c| c == Category::ToolNumbers);
    for (control, given, without) in [
        (LINUXCNC, TableUse::Checked, TableUse::NotGiven),
        (PATHPILOT, TableUse::NoRule, TableUse::NoRule),
        (HAAS, TableUse::NoRule, TableUse::NoRule),
        (FANUC, TableUse::NoRule, TableUse::NoRule),
    ] {
        let with = after_head(control, Some(&t), "T99");
        let no = after_head(control, None, "T99");
        assert_eq!((with.tool_table, no.tool_table), (given, without));
        assert_eq!(covered(&with), matches!(control, LINUXCNC | PATHPILOT));
        // A tool table is not a soft limit.
        assert!(with.not_covered().any(|c| c == Category::SoftLimits));
        if control != LINUXCNC {
            assert_eq!(with.findings, no.findings, "{control}");
        }
    }
    let rules = |r: &Report| {
        let c = r
            .coverage
            .iter()
            .find(|c| c.category == Category::ToolNumbers);
        c.map(|c| c.rules)
    };
    // T and the H of G43 are looked up in the table only.
    assert_eq!(rules(&after_head(LINUXCNC, Some(&t), "")), Some(8));
    assert_eq!(rules(&after_head(LINUXCNC, None, "")), Some(6));
}

#[test]
fn the_words_of_a_call_or_an_expression_are_not_tools_of_the_program() {
    let t = table("[1]");
    for body in ["G65 P100 T5", "T#1", "G43 H#1", "(T5)", "o<x> call [5]"] {
        assert_eq!(found(LINUXCNC, Some(&t), body), [], "{body}");
    }
}

#[test]
fn a_table_that_is_not_clear_is_an_input_error() {
    let limits = |tools: &str| {
        Limits::from_json(&format!(r#"{{"units":"mm","source":"s","tools":{tools}}}"#))
    };
    for bad in [
        "[]",
        "[[5,1]]",
        "[-1]",
        "[1.5]",
        "[\"1\"]",
        "[[1]]",
        "[[1,2,3]]",
        "5",
    ] {
        assert!(limits(bad).is_err(), "{bad}");
    }
    for good in ["[0]", "[1,1]", "[[5,5]]", "[[1,1000]]"] {
        assert!(limits(good).is_ok(), "{good}");
    }
}

#[test]
fn a_number_above_1000_is_no_tool_on_pathpilot() {
    let words = [
        "T1001",
        "G43 H1001",
        "G41 D1001",
        "G42 D1001",
        "G10 L1 P1001 Z1",
        "G10 L10 P1001 Z1",
        "G10 L11 P1001 Z1",
    ];
    for body in words {
        let r = after_head(PATHPILOT, None, body);
        assert_eq!(r.findings.len(), 1, "{body}: {:?}", r.findings);
        assert_eq!(r.findings[0].severity, Severity::Error);
        let highest = body.replace("1001", "1000");
        assert_eq!(
            after_head(PATHPILOT, None, &highest).findings,
            [],
            "{highest}"
        );
        // LinuxCNC has no such limit on the numbers.
        assert_eq!(after_head(LINUXCNC, None, body).findings, [], "{body}");
    }
}
