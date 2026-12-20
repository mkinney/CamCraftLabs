//! Required I/O words: LinuxCNC 2.9.7 pp. 982–984 and Tormach 1100MX p. 21, via ncfacts.

use camcraft_postcheck::{Binding, Category, Cite, Report, Severity, check};

fn run(control: &str, program: &str) -> Report {
    check(program, &Binding::builtin(control).expect("binding"), None).expect("check")
}

#[test]
fn digital_outputs_need_p_in_their_own_block_and_cite_their_own_code() {
    for (control, codes, page) in [
        ("linuxcnc", vec![62, 63, 64, 65], 982),
        ("tormach-pathpilot", vec![64, 65], 21),
    ] {
        for code in codes {
            let program = format!("M{code} P0\nM{code}\n");
            let r = run(control, &program);
            assert!(r.fails(), "{control}: {program}");
            assert_eq!(r.findings.len(), 1, "{r:?}");
            let f = &r.findings[0];
            assert_eq!(
                (f.line, f.check, f.severity),
                (2, "io-words", Severity::Error)
            );
            assert_eq!(f.message, format!("M{code} with no P word"));
            let Cite::Fact { control: c, fact } = &f.cite else {
                panic!("missing fact: {f:?}");
            };
            assert_eq!(c, control);
            assert_eq!(fact.subject, format!("M{code}"));
            assert_eq!(
                (fact.predicate.as_str(), fact.object.as_str()),
                ("requires_word", "P")
            );
            assert_eq!(fact.page, page);
        }
    }
}

#[test]
fn m66_needs_either_input_selector_without_requiring_both() {
    for body in ["M66 P0", "M66 E0", "M66 P1 L3 Q2", "M66 E2 L0"] {
        let r = run("linuxcnc", body);
        assert!(!r.fails(), "{body}: {r:?}");
    }
    for body in ["M66", "M66 L0", "M66 L3 Q2", "M66 Q5", "M66 (P0 E0)"] {
        let r = run("linuxcnc", body);
        assert_eq!(r.findings.len(), 1, "{body}: {r:?}");
        assert_eq!(r.findings[0].message, "M66 with no P or E word");
        assert!(r.fails());
    }
}

#[test]
fn analog_outputs_need_both_channel_and_value_including_a_zero_value() {
    for (code, page) in [(67, 983), (68, 984)] {
        for (words, missing) in [("", "E, Q"), ("E0", "Q"), ("Q0", "E"), ("P1 Q2", "E")] {
            let r = run("linuxcnc", &format!("M{code} {words}"));
            assert_eq!(r.findings.len(), 1, "{r:?}");
            let f = &r.findings[0];
            assert_eq!(f.message, format!("M{code} with no {missing} word"));
            let Cite::Fact { fact, .. } = &f.cite else {
                panic!("missing fact")
            };
            assert_eq!(fact.page, page);
            assert_eq!(fact.object, "E, Q");
        }
        for words in ["E0 Q0", "E1 Q-2.5", "Q1 E0"] {
            assert!(!run("linuxcnc", &format!("M{code} {words}")).fails());
        }
        let r = run(
            "linuxcnc",
            &format!("M{code} E0 Q1\nM{code} E0\nM{code} Q1"),
        );
        assert_eq!(
            r.findings.iter().map(|f| f.line).collect::<Vec<_>>(),
            [2, 3]
        );
    }
}

#[test]
fn comments_do_not_supply_words_and_numeric_code_spellings_are_recognized() {
    for body in ["m64", "M064.0", "/M64", "N10 M 64", "M64 (P0)", "M64 ; P0"] {
        let r = run("linuxcnc", body);
        assert!(r.fails(), "{body}: {r:?}");
        assert_eq!(r.findings[0].check, "io-words");
    }
    for body in ["m64p0", "M064.0 P 0", "(M64)", "; M64", "M640", "M64.1"] {
        assert!(!run("linuxcnc", body).fails(), "{body}");
    }
    // A code is matched as written, not rounded to tenths: M66.99 is not M67.
    for body in ["M66.99 E0", "M63.95"] {
        let r = run("linuxcnc", body);
        assert!(
            r.findings.iter().all(|f| f.check != "io-words"),
            "{body}: {r:?}"
        );
    }
}

#[test]
fn unevaluated_blocks_are_listed_without_guessing_their_required_words() {
    for body in [
        "M64 P#1",
        "M67 E[1] Q0",
        "M#1",
        "M64 P",
        "M64 P1..2",
        "M64 P0 P1",
        "M64 (unclosed",
        "M98 P1 M64",
        "G65 P1 M64",
        "#1=1 M64",
        "o1 if [#1]\nM64\no1 endif",
    ] {
        let r = run("linuxcnc", body);
        assert!(
            !r.findings.iter().any(|f| f.check == "io-words"),
            "{body}: {r:?}"
        );
        assert!(r.skipped_total > 0, "{body}: {r:?}");
    }
    // A skipped block cannot give a later block its selector.
    let r = run("linuxcnc", "M64 P#1\nM64");
    assert_eq!(r.findings.len(), 1);
    assert_eq!(r.findings[0].line, 2);
}

#[test]
fn coverage_and_refusals_are_control_specific() {
    for control in ["haas-ngc-mill", "fanuc-0if-mc"] {
        let r = run(control, "M62\nM63\nM64\nM65\nM66\nM67\nM68");
        assert!(!r.findings.iter().any(|f| f.check == "io-words"));
        assert!(r.not_covered().any(|c| c == Category::IoWords));
    }
    for (control, count) in [("linuxcnc", 7), ("tormach-pathpilot", 2)] {
        let r = run(control, "");
        let coverage = r
            .coverage
            .iter()
            .find(|c| c.category == Category::IoWords)
            .expect("coverage");
        assert_eq!(coverage.rules, count);
    }
    // PathPilot has required-word facts only for M64/M65.
    assert!(!run("tormach-pathpilot", "M62\nM63\nM66\nM67\nM68").fails());
}

#[test]
fn io_checks_also_run_on_a_motion_block() {
    let r = run("linuxcnc", "G21 G17 G90 G54 G0 X0\nM62 G0 X1\nM67 E0 G0 X2");
    let hits: Vec<_> = r
        .findings
        .iter()
        .filter(|f| f.check == "io-words")
        .collect();
    assert_eq!(hits.len(), 2, "{r:?}");
    assert_eq!((hits[0].line, hits[1].line), (2, 3));
    assert_eq!(hits[1].message, "M67 with no Q word");
}
