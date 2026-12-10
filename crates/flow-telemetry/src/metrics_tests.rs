//! Tests of the flow numbers over a small hand-made snapshot whose every
//! number is worked out in the comments.

use super::*;
use crate::{Event, EventKind, PullRecord, RunRecord};

const H: i64 = 3600;

fn ev(at: i64, kind: EventKind) -> Event {
    Event { at: at * H, kind }
}

fn review(at: i64, state: &str, role: &str) -> Event {
    ev(
        at,
        EventKind::Review {
            state: state.into(),
            role: role.into(),
        },
    )
}

fn mr(at: i64) -> Event {
    ev(
        at,
        EventKind::Labeled {
            label: "merge-ready".into(),
        },
    )
}

fn pr(
    number: u64,
    created: i64,
    closed: Option<i64>,
    merged: bool,
    is_draft: bool,
    events: Vec<Event>,
) -> PullRecord {
    PullRecord {
        number,
        author_role: "CONTRIBUTOR".into(),
        created_at: created * H,
        closed_at: closed.map(|c| c * H),
        merged_at: if merged { closed.map(|c| c * H) } else { None },
        is_draft,
        events,
    }
}

fn run(w: u64, c: &str, at: i64) -> RunRecord {
    RunRecord {
        workflow_id: w,
        workflow: format!(".github/workflows/w{w}.yml"),
        created_at: 0,
        conclusion: c.into(),
        completed_at: at * H,
    }
}

/// The range is hours 10 to 50; the snapshot was read at hour 100.
fn snap() -> Snapshot {
    Snapshot {
        schema: 1,
        repo: "o/r".into(),
        fetched_at: 100 * H,
        since: 0,
        pulls: vec![
            // draft 0–2, ready 2–5, merge-ready 5–12, merged at 12.
            pr(
                1,
                0,
                Some(12),
                true,
                false,
                vec![
                    ev(2, EventKind::Ready),
                    review(4, "APPROVED", "OWNER"),
                    review(4, "COMMENTED", "COLLABORATOR"),
                    mr(5),
                ],
            ),
            // ready 11–20, merge-ready 20–30, merged at 30, no review.
            pr(2, 11, Some(30), true, false, vec![mr(20)]),
            // an open draft from 15.
            pr(3, 15, None, false, true, vec![]),
            // ready 1–40, closed without merge.
            pr(4, 1, Some(40), false, false, vec![]),
            // ready 45–60, merged after the range.
            pr(5, 45, Some(60), true, false, vec![]),
        ],
        runs: vec![
            // workflow 2: red 5–11 (1 h inside the range), red again from 49 to the end.
            run(2, "failure", 5),
            run(2, "success", 11),
            run(2, "failure", 49),
            // workflow 1: red 20–21.
            run(1, "failure", 20),
            run(1, "success", 21),
        ],
    }
}

fn value(r: &Report, section: &str, name: &str) -> Option<f64> {
    r.measures
        .iter()
        .find(|m| m.section == section && m.name == name)
        .and_then(|m| m.value)
        .map(|v| (v * 1000.0).round() / 1000.0)
}

fn the_report() -> Report {
    let range = Range {
        start: 10 * H,
        end: 50 * H,
    };
    report(&snap(), range, &Options::default()).unwrap_or_else(|e| Report {
        repo: e,
        range,
        measures: vec![],
        notes: vec![],
    })
}

#[test]
fn nearest_rank_percentiles() {
    assert_eq!(percentile(&[], 0.5), None);
    assert_eq!(percentile(&[7.0], 0.9), Some(7.0));
    assert_eq!(percentile(&[1.0, 2.0], 0.5), Some(1.0));
    assert_eq!(
        percentile(&[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0], 0.9),
        Some(9.0)
    );
}

#[test]
fn counts_of_pull_requests() {
    let r = the_report();
    assert_eq!(value(&r, S_PULLS, "opened"), Some(3.0));
    assert_eq!(value(&r, S_PULLS, "merged"), Some(2.0));
    assert_eq!(value(&r, S_PULLS, "closed without merge"), Some(1.0));
    assert_eq!(
        value(&r, S_PULLS, "open at the end of the range"),
        Some(2.0)
    );
}

#[test]
fn time_in_each_state_per_merged_pr() {
    let r = the_report();
    // PR 1: draft 2, ready 3, merge-ready 7; PR 2: draft 0, ready 9, merge-ready 10.
    assert_eq!(value(&r, S_STATE, "draft: median"), Some(0.0));
    assert_eq!(value(&r, S_STATE, "draft: p90"), Some(2.0));
    assert_eq!(
        value(&r, S_STATE, "ready, not merge-ready: mean"),
        Some(6.0)
    );
    assert_eq!(value(&r, S_STATE, "merge-ready: median"), Some(7.0));
    assert_eq!(value(&r, S_STATE, "merge-ready: p90"), Some(10.0));
    assert_eq!(value(&r, S_STATE, "opened → merged: mean"), Some(15.5));
}

#[test]
fn pr_hours_inside_the_range() {
    let r = the_report();
    // draft: PR 3 15–50; ready: PR 2 11–20, PR 4 10–40, PR 5 45–50; merge-ready: PR 1 10–12, PR 2 20–30.
    assert_eq!(value(&r, S_HOURS, "draft"), Some(35.0));
    assert_eq!(value(&r, S_HOURS, "ready, not merge-ready"), Some(44.0));
    assert_eq!(value(&r, S_HOURS, "merge-ready"), Some(12.0));
    assert_eq!(value(&r, S_HOURS, "merge-ready: share"), Some(13.187));
}

#[test]
fn merge_ready_queue_weighted_by_time() {
    let r = the_report();
    // one PR for 12 of 40 hours, none for 28.
    assert_eq!(value(&r, S_QUEUE, "median"), Some(0.0));
    assert_eq!(value(&r, S_QUEUE, "p90"), Some(1.0));
    assert_eq!(value(&r, S_QUEUE, "mean"), Some(0.3));
    assert_eq!(value(&r, S_QUEUE, "min"), Some(0.0));
    assert_eq!(value(&r, S_QUEUE, "max"), Some(1.0));
}

#[test]
fn reviews_per_merged_pr_by_role_not_name() {
    let r = the_report();
    assert_eq!(value(&r, S_REVIEWS, "reviews on merged PRs"), Some(2.0));
    assert_eq!(value(&r, S_REVIEWS, "reviews per PR: mean"), Some(1.0));
    assert_eq!(value(&r, S_REVIEWS, "reviews per PR: max"), Some(2.0));
    assert_eq!(value(&r, S_REVIEWS, "merged PRs with no review"), Some(1.0));
    assert_eq!(value(&r, S_REVIEWS, "by role OWNER"), Some(1.0));
    assert_eq!(value(&r, S_REVIEWS, "by role COLLABORATOR"), Some(1.0));
    assert_eq!(value(&r, S_REVIEWS, "with state approved"), Some(1.0));
}

#[test]
fn red_main_minutes() {
    let r = the_report();
    // 10–11, 20–21 and 49–50: three hours of forty.
    assert_eq!(value(&r, S_RED, "red minutes"), Some(180.0));
    assert_eq!(value(&r, S_RED, "share of the range"), Some(7.5));
    assert_eq!(
        value(&r, S_RED, "red spells that started in the range"),
        Some(2.0)
    );
    assert_eq!(value(&r, S_RED, "failed runs on main"), Some(2.0));
    assert_eq!(
        r.notes,
        vec!["Red main counts the runs of every workflow on the default branch.".to_string()]
    );
}

#[test]
fn red_main_of_chosen_workflows_only() {
    let range = Range {
        start: 10 * H,
        end: 50 * H,
    };
    // Only workflow 1 (w1.yml, by file name): red 20–21.
    let opts = Options {
        workflows: vec!["w1.yml".into()],
        ..Options::default()
    };
    let r = report(&snap(), range, &opts).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(value(&r, S_RED, "red minutes"), Some(60.0));
    assert_eq!(value(&r, S_RED, "failed runs on main"), Some(1.0));
    assert!(r.notes[0].contains("these workflows only: w1.yml."));
    // Workflow 2 by its full path: red 10–11 and 49–50.
    let opts = Options {
        workflows: vec![".github/workflows/w2.yml".into()],
        ..Options::default()
    };
    let r = report(&snap(), range, &opts).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(value(&r, S_RED, "red minutes"), Some(120.0));
    // A workflow with no runs is said, and main is never red.
    let opts = Options {
        workflows: vec!["none.yml".into()],
        ..Options::default()
    };
    let r = report(&snap(), range, &opts).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(value(&r, S_RED, "red minutes"), Some(0.0));
    assert!(r.notes[1].contains("No run in the snapshot"));
    assert!(Options::default().counts_workflow("anything.yml"));
}

#[test]
fn a_range_before_the_snapshot_is_refused_and_limits_are_noted() {
    let mut s = snap();
    s.since = 20 * H;
    let e = report(
        &s,
        Range {
            start: 10 * H,
            end: 50 * H,
        },
        &Options::default(),
    );
    assert!(e.is_err_and(|e| e.contains("earlier --since")));
    let opts = Options {
        merge_ready_label: "queued".into(),
        ..Options::default()
    };
    let r = report(
        &snap(),
        Range {
            start: 10 * H,
            end: 200 * H,
        },
        &opts,
    );
    let notes = r.map(|r| r.notes).unwrap_or_default();
    assert_eq!(notes.len(), 3, "{notes:?}");
    assert!(notes[0].contains("after the snapshot was read"));
    assert!(notes[1].contains("`queued`"));
}

#[test]
fn an_empty_range_gives_no_median() {
    let r = report(
        &snap(),
        Range {
            start: 70 * H,
            end: 80 * H,
        },
        &Options::default(),
    );
    let r = r.unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(value(&r, S_PULLS, "merged"), Some(0.0));
    assert_eq!(value(&r, S_STATE, "draft: median"), None);
    assert_eq!(value(&r, S_REVIEWS, "reviews per PR: max"), None);
    // PR 3 is still a draft, so the merge-ready queue is 0 all the time.
    assert_eq!(value(&r, S_QUEUE, "max"), Some(0.0));
}
