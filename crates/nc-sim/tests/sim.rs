//! The interpreter on small programs, with the real 770MX rules.

mod common;

use common::{refusal, run};
use nc_sim::{MoveKind, Outcome};

#[test]
fn a_simple_program_is_accepted_with_its_path_and_modal_state() {
    let r = run("G0 X1 Y1 Z0.5\nG1 Z-0.1\nG1 X2\nG0 Z0.5");
    assert_eq!(r.outcome, Outcome::Accepted);
    assert_eq!(r.moves.len(), 4);
    assert_eq!(r.moves[1].kind, MoveKind::Feed);
    assert_eq!(r.moves[1].end[2], -0.1);
    assert!(r.final_modal.contains(&"units=G20".to_string()));
    assert!(r.final_modal.contains(&"tool=1".to_string()));
}

#[test]
fn incremental_distance_adds_to_the_position() {
    let r = run("G0 X1 Y1 Z0.5\nG91\nG1 X0.5 Y-0.25\nG90\nG1 X0");
    assert_eq!(r.outcome, Outcome::Accepted);
    assert_eq!(r.moves[1].end[..2], [1.5, 0.75]);
    assert_eq!(r.moves[2].end[..2], [0.0, 0.75]);
}

#[test]
fn units_switch_converts_the_position() {
    let r = run("G0 X1 Y0 Z0.5\nG21\nG0 Y0");
    assert!((r.moves[1].end[0] - 25.4).abs() < 1e-9);
}

#[test]
fn centre_arcs_have_a_centre_and_a_direction() {
    let r = run("G0 X1 Y0 Z0.5\nG1 Z0\nG3 X0 Y1 I-1 J0\nG2 X1 Y0 I0 J-1");
    let a = &r.moves[2];
    assert_eq!(a.kind, MoveKind::Arc);
    assert_eq!(a.arc, Some(([0.0, 0.0, 0.0], true)));
    assert_eq!(r.moves[3].arc, Some(([0.0, 0.0, 0.0], false)));
}

#[test]
fn radius_arcs_find_the_centre_on_the_side_of_the_direction() {
    let r = run("G0 X1 Y0 Z0.5\nG1 Z0\nG3 X0 Y1 R1");
    let (c, ccw) = r.moves[2].arc.expect("an arc");
    assert!(ccw);
    assert!(c[0].abs() < 1e-9 && c[1].abs() < 1e-9);
    let r = run("G0 X1 Y0 Z0.5\nG1 Z0\nG2 X0 Y1 R1");
    let (c, _) = r.moves[2].arc.expect("an arc");
    assert!((c[0] - 1.0).abs() < 1e-9 && (c[1] - 1.0).abs() < 1e-9);
}

#[test]
fn a_radius_arc_that_is_a_full_circle_is_refused() {
    let r = run("G0 X1 Y0 Z0.5\nG1 Z0\nG2 X1 Y0 R1");
    assert_eq!(refusal(&r), Some("NS-ARC-RADIUS"));
}

#[test]
fn drilling_cycles_expand_to_moves() {
    let r = run("G0 X1 Y1 Z0.2\nG99\nG81 X1 Y1 Z-0.5 R0.1");
    assert_eq!(r.outcome, Outcome::Accepted);
    let last = r.moves.last().expect("moves");
    assert_eq!(last.end[2], 0.1);
    assert!(
        r.moves
            .iter()
            .any(|m| m.kind == MoveKind::Feed && m.end[2] == -0.5)
    );
}

#[test]
fn peck_cycles_peck_by_q() {
    let r = run("G0 X1 Y1 Z0.1\nG99\nG83 X1 Y1 Z-0.9 R0.1 Q0.5");
    let feeds: Vec<f64> = r
        .moves
        .iter()
        .filter(|m| m.kind == MoveKind::Feed)
        .map(|m| m.end[2])
        .collect();
    assert_eq!(feeds, vec![-0.4, -0.9]);
}

#[test]
fn macro_programs_are_not_simulated_and_say_why() {
    let r = run("#100=5\nG0 X[#100]");
    assert_eq!(r.outcome, Outcome::NotSimulated);
    let (line, why) = r.not_simulated.expect("a reason");
    assert!(line > 0 && why.contains("macro"));
}

#[test]
fn a_code_with_no_fact_is_not_simulated_never_guessed() {
    let r = run("G999 X1");
    assert_eq!(r.outcome, Outcome::NotSimulated);
}

#[test]
fn the_control_stops_at_the_first_refusal() {
    let r = run("G09\nG0 X1\nG12");
    assert_eq!(refusal(&r), Some("NS-CODE-UNSUPPORTED"));
    assert_eq!(r.issues.iter().filter(|i| i.refusal).count(), 1);
    assert_eq!(r.outcome, Outcome::Refused);
    assert!(r.moves.is_empty());
}

#[test]
fn each_refusal_names_its_rule_and_cites_a_fact_where_the_facts_speak() {
    let cases: &[(&str, &str)] = &[
        ("G1 X1 F0\nG1 Y1", "NS-FEED-MISSING"),
        ("G0 X1\nG0", "NS-AXIS-MISSING"),
        ("G4", "NS-WORD-MISSING"),
        ("G53 Z0", "NS-G53-MOTION"),
        ("G41 D1\nG41 D1", "NS-COMP-ON"),
        ("G41 D0", "NS-COMP-D"),
        ("G43 H-1", "NS-G43-H"),
        ("T1001", "NS-TOOL-RANGE"),
        ("G0 X1 X2", "NS-WORD-REPEAT"),
        ("M8 M9", "NS-GROUP-CONFLICT"),
        ("G54.1 P0", "NS-G541-P"),
    ];
    for (body, rule) in cases {
        assert_eq!(refusal(&run(body)), Some(*rule), "{body}");
    }
}

#[test]
fn a_cycle_without_r_is_not_simulated_because_sticky_values_are_not_modelled() {
    let r = run("G0 X1 Y1 Z1\nG81 X1 Y1 Z-1");
    assert_eq!(r.outcome, Outcome::NotSimulated);
}

#[test]
fn machine_limits_are_findings_that_do_not_stop_the_run() {
    let r = run("S20000 M3\nG0 X0 Y0 Z1\nG1 X1 F500");
    assert_eq!(r.outcome, Outcome::Accepted);
    for rule in ["NS-RPM-MAX", "NS-FEED-MAX"] {
        let i = r.issues.iter().find(|i| i.rule_id == rule).expect(rule);
        assert!(!i.refusal);
        assert!(i.measured.is_some());
    }
}

#[test]
fn travel_is_checked_by_span_not_by_position() {
    // Moving far in X and back in one program needs the span; a short program does not.
    let r = run("G0 X0 Y0 Z1\nG0 X100");
    assert!(r.issues.iter().any(|i| i.rule_id == "NS-TRAVEL"));
    let r = run("G0 X0 Y0 Z1\nG0 X10");
    assert!(!r.issues.iter().any(|i| i.rule_id == "NS-TRAVEL"));
}

#[test]
fn every_issue_converts_to_a_valid_shared_finding() {
    let r = run("S20000 M3\nG0 X0 Y0 Z1\nG0 X500\nG1 X1 F900\nG09");
    assert!(r.issues.len() >= 4);
    for i in &r.issues {
        i.to_finding("test.nc").validate().expect("a valid finding");
    }
}

#[test]
fn an_arc_radius_shorter_than_half_the_chord_is_not_simulated() {
    let r = run("G0 X0 Y0 Z0.5\nG1 Z0\nG2 X2 Y0 R0.5");
    assert_eq!(r.outcome, Outcome::NotSimulated);
    assert!(r.moves.len() < 3);
    let r = run("G0 X0 Y0 Z0.5\nG1 Z0\nG2 X2 Y0 R1");
    assert_eq!(r.outcome, Outcome::Accepted, "a half circle is allowed");
}

#[test]
fn an_f_word_in_a_block_that_changes_units_is_not_simulated() {
    let r = run("G21\nG0 X0 Y0 Z5\nG20 G1 X1 F400");
    assert_eq!(r.outcome, Outcome::NotSimulated);
    // F in the block after the change is plain: 400 inch/min is above the maximum.
    let r = run("G21\nG0 X0 Y0 Z5\nG20\nG1 X1 F400");
    assert!(r.issues.iter().any(|i| i.rule_id == "NS-FEED-MAX"));
}

#[test]
fn the_travel_span_follows_a_units_change() {
    // 400 mm is 15.7 inch: within 28 inch of travel, however the units change midway.
    let r = run("G21\nG0 X0 Y0 Z5\nG0 X400\nG20\nG0 X1");
    assert!(
        r.issues.iter().all(|i| i.rule_id != "NS-TRAVEL"),
        "{:?}",
        r.issues.len()
    );
}

#[test]
fn a_peck_cycle_without_q_ends_as_not_simulated_when_no_fact_requires_q() {
    // Rules whose facts do not make Q a required word of G73 and G83 (as LinuxCNC's
    // G73): the cycle has no peck depth, so it is not simulated (it used to loop forever).
    let (mut rules, machine) = common::rules_and_machine();
    rules.needs.remove(&('G', 730));
    rules.needs.remove(&('G', 830));
    for cycle in ["G73", "G83"] {
        let body = format!("G0 X0 Y0 Z1\n{cycle} X1 Y1 Z-0.1 R0.1 F10");
        let program = format!("{}{body}\nM30\n", common::HEAD);
        let r = nc_sim::simulate(&program, &rules, &machine);
        assert_eq!(r.outcome, Outcome::NotSimulated, "{cycle}: {:?}", r.issues);
        let (_, why) = r.not_simulated.expect("a reason");
        assert!(why.contains("without Q"), "{why}");
    }
}
