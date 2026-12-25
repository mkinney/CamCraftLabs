use super::*;
use crate::lathe::check::Stats;

fn finding(kind: Kind) -> Finding {
    Finding {
        kind,
        op: "Bore".into(),
        line: 21,
        at: [4.2, 20.0],
        depth: 0.25,
        count: 7,
    }
}

const TOL: Tolerances = Tolerances {
    gouge: 0.01,
    step: 0.05,
    pitch: 0.05,
};

#[test]
fn every_kind_has_its_own_valid_shared_finding() {
    let mut ids = Vec::new();
    for k in ALL_KINDS {
        let s = shared(&finding(k), "stub", "stub.nc", &TOL, true);
        assert_eq!(s.validate(), Ok(()), "{k:?}");
        assert_eq!(s.location.line, Some(21));
        assert!(
            s.location
                .detail
                .as_deref()
                .unwrap_or("")
                .contains("X8.400 Z20.000")
        );
        ids.push(s.rule_id);
    }
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), ALL_KINDS.len(), "one rule id each");
}

#[test]
fn the_measure_says_what_the_depth_is() {
    let g = shared(&finding(Kind::Gouge), "c", "n.nc", &TOL, true);
    assert_eq!(g.why.measured.as_deref(), Some("0.250 mm into the profile"));
    assert_eq!(g.why.limit.as_deref(), Some("0.010 mm"));
    let l = shared(&finding(Kind::Leftover), "c", "n.nc", &TOL, false);
    assert_eq!(
        l.why.measured.as_deref(),
        Some("0.250 mm beyond the stock to leave")
    );
    assert!(
        l.location
            .detail
            .as_deref()
            .unwrap_or("")
            .contains("profile point X4.200")
    );
}

#[test]
fn text_lists_findings_truncates_and_prints_notes() {
    let out = Output {
        incomplete: false,
        refused: None,
        findings: vec![finding(Kind::Gouge), finding(Kind::Leftover)],
        notes: vec!["operation \"T\": threading (G32) moves are not checked".into()],
        stats: Stats {
            ops: 2,
            moves: 9,
            samples: 100,
            profile_points: 50,
            unreachable: 3,
            min_margin: -0.25,
        },
    };
    let t = text("c", &out, 1, true);
    assert!(t.contains("== c (2 findings): 2 operations, 9 moves"));
    assert!(t.contains("Gouge line 21 [Bore]: depth 0.250 mm at X8.400 Z20.000"));
    assert!(t.contains("... 1 more"));
    assert!(t.contains("note: operation \"T\": threading"));
}
