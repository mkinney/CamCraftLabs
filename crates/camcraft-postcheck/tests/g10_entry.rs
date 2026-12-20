//! Haas G10 entry-selector presence from the stored 96-8210 p. 367 fact; our own programs.
use camcraft_postcheck::{Binding, Category, Cite, Severity, check};

fn warnings(control: &str, program: &str) -> Vec<(usize, Severity, String, u32)> {
    let binding = Binding::builtin(control).expect("binding");
    let report = check(program, &binding, None).expect("check");
    report
        .findings
        .into_iter()
        .filter(|f| f.category == Category::Words)
        .map(|f| {
            (
                f.line,
                f.severity,
                f.message,
                match f.cite {
                    Cite::Fact { fact, .. } => fact.page,
                    _ => panic!("expected fact"),
                },
            )
        })
        .collect()
}

#[test]
fn missing_entry_is_cited() {
    for program in [
        "G10 L2 X0",
        "g010 l2 x0",
        "G10 L2 (P1) X0",
        "G10 L2 X0 ; P1",
    ] {
        assert_eq!(
            warnings("haas-ngc-mill", program),
            vec![(1, Severity::Warning, "G10 with no P word".into(), 367)],
            "{program}"
        );
    }
}

#[test]
fn entry_must_be_in_this_block() {
    let found = warnings("haas-ngc-mill", "G10 L2 P1 X0\nG10 L2 X0");
    assert_eq!(
        found,
        vec![(2, Severity::Warning, "G10 with no P word".into(), 367)]
    );
}

#[test]
fn supplied_entries_and_unrelated_codes_do_not_warn() {
    for program in [
        "G10 L2 P0 X0",
        "G10 L2 P1 X0",
        "G10 L2 P-1 X0",
        "G10 L2 P1.5 X0",
        "G1 X0",
        "(G10 L2)",
    ] {
        assert!(warnings("haas-ngc-mill", program).is_empty(), "{program}");
    }
}

#[test]
fn other_controls_have_no_new_binding() {
    for control in ["linuxcnc", "tormach-pathpilot", "fanuc-0if-mc"] {
        assert!(warnings(control, "G10 L2 X0").is_empty(), "{control}");
    }
}
