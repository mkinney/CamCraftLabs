//! G92 with no axis word is refused on LinuxCNC (LinuxCNC Documentation 2.9.7, p. 974) and on
//! PathPilot (Tormach Knowledge Base, Programming 1100MX, p. 14). CamCraftLabs#663.

use camcraft_postcheck::{Binding, Category, Cite, Severity, check};

const START: &str = "G21 G17 G90 G94 G40 G49 G80\nG54\n";

/// `(line, severity, message, page)` of each `axis-word-required` finding.
fn run(control: &str, body: &str) -> Vec<(usize, Severity, String, u32)> {
    let b = Binding::builtin(control).expect("binding");
    let r = check(&format!("{START}{body}"), &b, None).expect("check");
    r.findings
        .iter()
        .filter(|f| f.check == "axis-word-required")
        .map(|f| {
            assert_eq!(f.category, Category::SetupState);
            let page = match &f.cite {
                Cite::Fact { fact, .. } => fact.page,
                other => panic!("not a fact: {other:?}"),
            };
            (f.line, f.severity, f.message.clone(), page)
        })
        .collect()
}

#[test]
fn g92_with_no_axis_word_is_refused_on_linuxcnc() {
    assert_eq!(
        run("linuxcnc", "G92\nG0 X0 Y0\nM2\n"),
        [(3, Severity::Error, "G92 with no axis word".into(), 974)]
    );
}

#[test]
fn g92_with_no_axis_word_is_refused_on_pathpilot() {
    assert_eq!(
        run("tormach-pathpilot", "G0 X0 Y0\nG92 F100\nM30\n"),
        [(4, Severity::Error, "G92 with no axis word".into(), 14)]
    );
}

#[test]
fn any_axis_word_is_enough() {
    for body in [
        "G92 X0\n",
        "G92 Y1 Z2\n",
        "G92 A0\n",
        "G92 W0\n",
        "G92 X[1+1]\n",
    ] {
        for control in ["linuxcnc", "tormach-pathpilot"] {
            assert_eq!(run(control, body), [], "{control}: {body}");
        }
    }
}

#[test]
fn the_other_g92_codes_need_no_axis_word() {
    for body in ["G92.1\n", "G92.2\n", "G92.3\n"] {
        assert_eq!(run("linuxcnc", body), [], "{body}");
    }
}

#[test]
fn controls_with_no_fact_do_not_check_it() {
    for control in ["haas-ngc-mill", "fanuc-0if-mc"] {
        assert_eq!(run(control, "G92\nM30\n"), [], "{control}");
    }
}
