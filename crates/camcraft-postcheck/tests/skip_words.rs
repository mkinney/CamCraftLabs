//! Skip moves (G31) that Haas refuses: no F word in the block, no axis word (CamCraftLabs#663).
//! Our own programs.

use camcraft_postcheck::{Binding, Category, Report, Severity, binding::BUILTIN, check};

const HEAD: &str = "G21 G17 G90 G94 G40 G49 G80\nG54\nT99 M6\nG43 H99\nG0 X0 Y0 Z5\nF100\n";
/// The line of the first block after [`HEAD`].
const FIRST: usize = 7;
const HAAS: &str = "haas-ngc-mill";

fn after_head(control: &str, body: &str) -> Report {
    let b = Binding::builtin(control).expect("binding");
    check(&format!("{HEAD}{body}"), &b, None).expect("check")
}

/// `(line of the body, check)` of each finding of the new checks.
fn found(control: &str, body: &str) -> Vec<(usize, &'static str)> {
    let r = after_head(control, body);
    let ours = ["skip-feed", "skip-axis"];
    let hit = r.findings.iter().filter(|f| ours.contains(&f.check));
    hit.map(|f| (f.line + 1 - FIRST, f.check)).collect()
}

#[test]
fn a_skip_move_with_no_f_in_its_block_is_refused_on_haas() {
    // The F of an earlier block does not count: the fact asks for F on the G31 block.
    assert_eq!(found(HAAS, "G31 Z-10\n"), [(1, "skip-feed")]);
    assert_eq!(found(HAAS, "G91 G31 X5 Y5\n"), [(1, "skip-feed")]);
    let r = after_head(HAAS, "G31 Z-10\n");
    let f = r.findings.iter().find(|f| f.check == "skip-feed");
    let f = f.expect("a finding");
    assert_eq!(f.message, "G31 with no F word in its block");
    assert_eq!(f.severity, Severity::Error);
    assert_eq!(f.category, Category::ProbeMoves);
    assert!(format!("{}", f.cite).contains("p. 372"), "{}", f.cite);
    assert!(r.fails());
}

#[test]
fn a_skip_move_with_no_axis_is_refused_on_haas() {
    assert_eq!(found(HAAS, "G31 F50\n"), [(1, "skip-axis")]);
    // Neither word: two findings.
    assert_eq!(found(HAAS, "G31\n"), [(1, "skip-feed"), (1, "skip-axis")]);
    let r = after_head(HAAS, "G31 F50\n");
    let f = r.findings.iter().find(|f| f.check == "skip-axis");
    let f = f.expect("a finding");
    assert_eq!(f.message, "G31 with no axis word (X, Y, Z, A, B or C)");
    assert!(format!("{}", f.cite).contains("p. 372"), "{}", f.cite);
}

#[test]
fn a_skip_move_with_f_and_an_axis_is_clean() {
    for body in [
        "G31 Z-10 F50\n",
        "G31 X1 Y2 Z-3 F50\n",
        "G91 G31 A10 F20\n",
        "G31 B5 F20\n",
        "G31 C5 F20\n",
        "G31 Z#100 F#101\n",
    ] {
        assert_eq!(found(HAAS, body), [], "{body}");
    }
}

#[test]
fn a_word_with_an_expression_counts_but_a_missing_word_is_still_refused() {
    assert_eq!(found(HAAS, "G31 F#101\n"), [(1, "skip-axis")]);
    assert_eq!(found(HAAS, "G31 Z#100\n"), [(1, "skip-feed")]);
    assert_eq!(found(HAAS, "G31 Z[#100-1]\n"), [(1, "skip-feed")]);
    // After a line that sets a parameter, the next G31 is checked the same way.
    assert_eq!(found(HAAS, "#100 = -10\nG31 Z#100\n"), [(2, "skip-feed")]);
}

#[test]
fn the_other_controls_have_no_skip_word_rules() {
    for control in BUILTIN.into_iter().filter(|c| *c != HAAS) {
        assert_eq!(found(control, "G31\nG31 Z-10\n"), [], "{control}");
    }
}
