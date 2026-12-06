//! Tests of the read-back comparison with hand-written canonical output.

use super::*;
use crate::canon::parse;

const NC: &str = "%\nO0001\nG90 G17\nG00 X0. Y0. Z5.\nG01 Z-1. F100.\nG02 X10. Y0. I5. J0.\n\
                  G31 X3. F50.\nG81 X5. Y5. Z-4. R1. F40.\nG80\n%\n";

fn canon(arc_center_x: f64, feed: f64) -> String {
    format!(
        "executing
    1 N..... STRAIGHT_TRAVERSE(0.0000, 0.0000, 5.0000, 0.0000, 0.0000, 0.0000)
    2 N..... SET_FEED_RATE({feed:.4})
    3 N..... STRAIGHT_FEED(0.0000, 0.0000, -1.0000, 0.0000, 0.0000, 0.0000)
    4 N..... ARC_FEED(10.0000, 0.0000, {arc_center_x:.4}, 0.0000, -1, -1.0000, 0.0000, 0.0000, 0.0000)
Unknown g code used
G31 X3. F50.
    5 N..... SET_FEED_RATE(40.0000)
    6 N..... STRAIGHT_TRAVERSE(5.0000, 5.0000, -1.0000, 0.0000, 0.0000, 0.0000)
    7 N..... STRAIGHT_TRAVERSE(5.0000, 5.0000, 1.0000, 0.0000, 0.0000, 0.0000)
    8 N..... STRAIGHT_FEED(5.0000, 5.0000, -4.0000, 0.0000, 0.0000, 0.0000)
"
    )
}

fn noise() -> NoiseList {
    NoiseList::from_toml(
        r#"
[[noise]]
id = "probe-g31"
message = "Unknown g code"
block = "G31"
class = "dialect"
reason = "the interpreter probes with G38.2, not G31"
"#,
    )
    .unwrap()
}

#[test]
fn matching_run_has_only_known_noise() {
    let rep = compare(NC, &parse(&canon(5.0, 100.0)), &noise(), 0.001);
    assert_eq!(rep.expected, 4);
    assert_eq!(rep.matched, 4);
    assert_eq!(rep.issues.len(), 1);
    assert_eq!(rep.issues[0].kind, IssueKind::InterpreterError);
    assert_eq!(rep.issues[0].line, Some(7));
    assert_eq!(rep.issues[0].noise.as_deref(), Some("probe-g31"));
}

#[test]
fn feed_and_arc_centre_differences_are_reported() {
    let rep = compare(NC, &parse(&canon(4.0, 90.0)), &noise(), 0.001);
    let mism: Vec<&Issue> = rep
        .issues
        .iter()
        .filter(|i| i.kind == IssueKind::Mismatch)
        .collect();
    assert!(
        mism.iter()
            .any(|i| i.line == Some(5) && i.message.starts_with("feed"))
    );
    assert!(
        mism.iter()
            .any(|i| i.line == Some(6) && i.message.starts_with("arc centre"))
    );
}

#[test]
fn a_move_the_interpreter_lacks_is_missing() {
    let nc = "G00 X0. Y0. Z5.\nG00 X7. Y7.\n";
    let rep = compare(nc, &parse(&canon(5.0, 100.0)), &NoiseList::default(), 0.001);
    assert!(
        rep.issues
            .iter()
            .any(|i| i.kind == IssueKind::Missing && i.line == Some(2))
    );
}

#[test]
fn a_move_lost_to_a_noise_error_is_noise() {
    let nc = "G00 X0. Y0. Z5.\nG31 X3. F50.\nG01 X3. F50.\n";
    let run = parse(
        "    1 N..... STRAIGHT_TRAVERSE(0.0000, 0.0000, 5.0000, 0.0000, 0.0000, 0.0000)\n\
         Unknown g code used\nG01 X3. F50.\n",
    );
    let n = NoiseList::from_toml(
        "[[noise]]\nid = \"n\"\nmessage = \"Unknown\"\nclass = \"dialect\"\nreason = \"r\"\n",
    )
    .unwrap();
    let rep = compare(nc, &run, &n, 0.001);
    let missing: Vec<&Issue> = rep
        .issues
        .iter()
        .filter(|i| i.kind == IssueKind::Missing)
        .collect();
    assert_eq!(missing.len(), 1);
    assert_eq!(missing[0].line, Some(3));
    assert_eq!(missing[0].noise.as_deref(), Some("n"));
}

#[test]
fn unknown_error_is_not_noise() {
    let run = parse("Bad character '%' used\n%\n");
    let rep = compare("(header)\n%\n", &run, &noise(), 0.001);
    assert_eq!(rep.issues[0].noise, None);
    assert_eq!(rep.issues[0].line, Some(2));
}
