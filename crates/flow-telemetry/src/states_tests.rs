//! Tests of the state timeline of a PR and of the red spells of main.

use super::*;
use crate::{Event, EventKind, PullRecord, RunRecord};

fn pr(
    created: i64,
    merged: Option<i64>,
    is_draft: bool,
    events: Vec<(i64, EventKind)>,
) -> PullRecord {
    PullRecord {
        number: 1,
        author_role: "CONTRIBUTOR".to_string(),
        created_at: created,
        closed_at: merged,
        merged_at: merged,
        is_draft,
        events: events
            .into_iter()
            .map(|(at, kind)| Event { at, kind })
            .collect(),
    }
}

fn lab(l: &str) -> EventKind {
    EventKind::Labeled {
        label: l.to_string(),
    }
}

fn unlab(l: &str) -> EventKind {
    EventKind::Unlabeled {
        label: l.to_string(),
    }
}

fn iv(state: State, start: i64, end: i64) -> Interval {
    Interval { state, start, end }
}

#[test]
fn draft_then_ready_then_merge_ready_then_merged() {
    let p = pr(
        0,
        Some(100),
        false,
        vec![
            (10, EventKind::Ready),
            (30, lab("merge-ready")),
            (35, lab("other")),
        ],
    );
    assert!(opened_as_draft(&p));
    assert_eq!(
        intervals(&p, "merge-ready", 1000),
        vec![
            iv(State::Draft, 0, 10),
            iv(State::Ready, 10, 30),
            iv(State::MergeReady, 30, 100)
        ]
    );
}

#[test]
fn opened_ready_with_no_draft_events_and_still_open() {
    let p = pr(
        0,
        None,
        false,
        vec![(5, lab("merge-ready")), (8, unlab("merge-ready"))],
    );
    assert!(!opened_as_draft(&p));
    assert_eq!(
        intervals(&p, "merge-ready", 20),
        vec![
            iv(State::Ready, 0, 5),
            iv(State::MergeReady, 5, 8),
            iv(State::Ready, 8, 20)
        ]
    );
}

#[test]
fn an_open_draft_with_no_events_is_a_draft_to_the_end() {
    let p = pr(0, None, true, vec![]);
    assert!(opened_as_draft(&p));
    assert_eq!(
        intervals(&p, "merge-ready", 50),
        vec![iv(State::Draft, 0, 50)]
    );
}

#[test]
fn convert_to_draft_hides_the_label_and_events_after_the_end_are_ignored() {
    let p = pr(
        0,
        Some(40),
        false,
        vec![
            (10, lab("merge-ready")),
            (20, EventKind::Draft),
            (25, EventKind::Ready),
            (60, unlab("merge-ready")),
        ],
    );
    assert!(!opened_as_draft(&p));
    assert_eq!(
        intervals(&p, "merge-ready", 100),
        vec![
            iv(State::Ready, 0, 10),
            iv(State::MergeReady, 10, 20),
            iv(State::Draft, 20, 25),
            iv(State::MergeReady, 25, 40)
        ]
    );
}

#[test]
fn reviews_and_other_labels_do_not_split_a_state() {
    let p = pr(
        0,
        Some(10),
        false,
        vec![
            (
                3,
                EventKind::Review {
                    state: "APPROVED".into(),
                    role: "OWNER".into(),
                },
            ),
            (4, lab("bug")),
        ],
    );
    assert_eq!(
        intervals(&p, "merge-ready", 100),
        vec![iv(State::Ready, 0, 10)]
    );
}

fn run(w: u64, c: &str, at: i64) -> RunRecord {
    RunRecord {
        workflow_id: w,
        workflow: String::new(),
        created_at: 0,
        conclusion: c.to_string(),
        completed_at: at,
    }
}

#[test]
fn red_from_failure_to_next_success_of_the_same_workflow() {
    let runs = vec![
        run(1, "success", 0),
        run(1, "failure", 10),
        run(1, "failure", 15),
        run(2, "success", 18),
        run(1, "cancelled", 19),
        run(1, "success", 20),
    ];
    assert_eq!(red_spells(&runs, 100), vec![(10, 20)]);
}

#[test]
fn red_spells_of_two_workflows_join_and_an_open_one_ends_at_until() {
    let runs = vec![
        run(1, "failure", 10),
        run(1, "success", 30),
        run(2, "timed_out", 25),
        run(2, "success", 40),
        run(3, "startup_failure", 90),
        run(4, "failure", 50),
        run(4, "success", 50),
    ];
    assert_eq!(red_spells(&runs, 100), vec![(10, 40), (90, 100)]);
    assert!(is_red("failure"));
    assert!(!is_red("cancelled"));
    assert!(!is_red("skipped"));
}

fn made(w: u64, c: &str, created: i64, at: i64) -> RunRecord {
    RunRecord {
        created_at: created,
        ..run(w, c, at)
    }
}

#[test]
fn a_late_result_of_an_older_commit_changes_nothing() {
    // Commit A (created 0) and B (created 5) run at once. B fails at 10;
    // A's success at 12 is older news and does not end the spell; C
    // (created 20) ends it at 30.
    let runs = vec![
        made(1, "failure", 5, 10),
        made(1, "success", 0, 12),
        made(1, "success", 20, 30),
    ];
    assert_eq!(red_spells(&runs, 100), vec![(10, 30)]);
    // B passes at 10; A's late failure at 12 does not turn main red.
    let runs = vec![made(1, "success", 5, 10), made(1, "failure", 0, 12)];
    assert_eq!(red_spells(&runs, 100), vec![]);
}
