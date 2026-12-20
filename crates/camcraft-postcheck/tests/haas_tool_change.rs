//! Tool change on Haas NGC mill: M06 needs a T word, and G43 follows each change before the first
//! cut. Facts from the Haas Mill Programming Workbook and manual 96-8210 (CamCraftLabs#663).

use camcraft_postcheck::{Binding, Category, Cite, Severity, check};

const START: &str = "G20 G17 G90 G94 G40 G49 G80\nG54\n";

/// `(line, check, severity)` of each finding.
fn run(control: &str, program: &str) -> Vec<(usize, &'static str, Severity)> {
    let b = Binding::builtin(control).expect("binding");
    let r = check(program, &b, None).expect("check");
    r.findings
        .iter()
        .map(|f| (f.line, f.check, f.severity))
        .collect()
}

fn haas(body: &str) -> Vec<(usize, &'static str, Severity)> {
    run("haas-ngc-mill", &format!("{START}{body}"))
}

#[test]
fn m06_with_no_t_word_is_refused() {
    assert_eq!(
        haas("M06\nG43 H1\nS1000 M03\nG0 X0 Y0 Z1\nG1 Z-0.1 F10\nM30\n"),
        [(3, "tool-change-no-tool", Severity::Error)]
    );
}

#[test]
fn a_t_word_in_the_block_or_before_it_is_enough() {
    for body in [
        "T1 M06\nG43 H1\nS1000 M03\nG0 X0 Y0 Z1\nG1 Z-0.1 F10\nM30\n",
        "M06 T1\nG43 H1\nS1000 M03\nG0 X0 Y0 Z1\nG1 Z-0.1 F10\nM30\n",
        "T1\nM06\nG43 H1\nS1000 M03\nG0 X0 Y0 Z1\nG1 Z-0.1 F10\nM30\n",
    ] {
        assert_eq!(haas(body), [], "{body}");
    }
}

#[test]
fn a_cut_after_a_change_with_no_g43_is_a_warning() {
    assert_eq!(
        haas(
            "T1 M06\nG43 H1\nS1000 M03\nG0 X0 Y0 Z1\nG1 Z-0.1 F10\nT2 M06\nS1000 M03\nG1 X1 F10\nM30\n"
        ),
        [(10, "length-after-change", Severity::Warning)]
    );
}

#[test]
fn the_findings_cite_the_haas_facts() {
    let b = Binding::builtin("haas-ngc-mill").expect("binding");
    let r = check(&format!("{START}M06\nS1000 M03\nG1 X1 F10\n"), &b, None).expect("check");
    let cites: Vec<(&str, String)> = r
        .findings
        .iter()
        .filter_map(|f| match &f.cite {
            Cite::Fact { fact, .. } => {
                Some((f.check, format!("{} p. {}", fact.subject, fact.page)))
            }
            _ => None,
        })
        .collect();
    assert_eq!(
        cites,
        [
            ("tool-change-no-tool", "M06 p. 125".to_string()),
            ("length-after-change", "G43 p. 243".to_string()),
        ]
    );
}

#[test]
fn tool_change_is_covered_on_haas_and_still_open_on_fanuc() {
    for (control, covered) in [("haas-ngc-mill", true), ("fanuc-0if-mc", false)] {
        let b = Binding::builtin(control).expect("binding");
        let r = check(&format!("{START}T1 M06\n"), &b, None).expect("check");
        let open = r.not_covered().any(|c| c == Category::ToolChange);
        assert_eq!(open, !covered, "{control}");
    }
}
