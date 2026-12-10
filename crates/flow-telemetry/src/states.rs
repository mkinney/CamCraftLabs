//! The state of a pull request over time, from its timeline: draft, ready
//! (open, not a draft, not in the merge-ready queue) or merge-ready (holding
//! the merge-ready label). And red spells of `main` from its workflow runs.
//! Original design; the stage names follow the velocity data report
//! (docs/velocity/2026-12-06/data/data-report.md, sections 1 and 4).

use std::collections::BTreeMap;

use crate::{EventKind, PullRecord, RunRecord};

/// The state of an open pull request.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum State {
    Draft,
    Ready,
    MergeReady,
}

impl State {
    pub const ALL: [State; 3] = [State::Draft, State::Ready, State::MergeReady];

    /// The name used in reports.
    pub fn name(self) -> &'static str {
        match self {
            State::Draft => "draft",
            State::Ready => "ready, not merge-ready",
            State::MergeReady => "merge-ready",
        }
    }
}

/// A span `[start, end)` in one state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Interval {
    pub state: State,
    pub start: i64,
    pub end: i64,
}

/// Whether the pull request was a draft when it was opened. The first draft
/// event tells: "ready" means it was a draft, "draft" means it was not. With
/// no such event it is as it was when read (a merged PR is never a draft).
pub fn opened_as_draft(p: &PullRecord) -> bool {
    for e in &p.events {
        match e.kind {
            EventKind::Ready => return true,
            EventKind::Draft => return false,
            _ => {}
        }
    }
    p.is_draft && p.merged_at.is_none()
}

/// When the pull request stopped being open: its merge, else its close, else
/// `until` (the time the snapshot was read).
pub fn end_of(p: &PullRecord, until: i64) -> i64 {
    p.merged_at
        .or(p.closed_at)
        .unwrap_or(until)
        .max(p.created_at)
}

/// The states of the pull request from its creation to its end, in order;
/// spans of zero length are left out and equal neighbours are joined. A draft
/// that holds the merge-ready label counts as a draft.
pub fn intervals(p: &PullRecord, merge_ready_label: &str, until: i64) -> Vec<Interval> {
    let end = end_of(p, until);
    let mut draft = opened_as_draft(p);
    let mut labelled = false;
    let mut out: Vec<Interval> = Vec::new();
    let mut from = p.created_at;
    let state = |draft: bool, labelled: bool| {
        if draft {
            State::Draft
        } else if labelled {
            State::MergeReady
        } else {
            State::Ready
        }
    };
    let mut events: Vec<_> = p.events.iter().collect();
    events.sort_by_key(|e| e.at);
    for e in events {
        let (nd, nl) = match &e.kind {
            EventKind::Ready => (false, labelled),
            EventKind::Draft => (true, labelled),
            EventKind::Labeled { label } if label == merge_ready_label => (draft, true),
            EventKind::Unlabeled { label } if label == merge_ready_label => (draft, false),
            _ => continue,
        };
        let at = e.at.clamp(p.created_at, end);
        push(&mut out, state(draft, labelled), from, at);
        from = at;
        draft = nd;
        labelled = nl;
    }
    push(&mut out, state(draft, labelled), from, end);
    out
}

fn push(out: &mut Vec<Interval>, state: State, start: i64, end: i64) {
    if end <= start {
        return;
    }
    if let Some(last) = out.last_mut()
        && last.state == state
        && last.end == start
    {
        last.end = end;
        return;
    }
    out.push(Interval { state, start, end });
}

/// True for a conclusion that turns a workflow red.
pub fn is_red(conclusion: &str) -> bool {
    matches!(conclusion, "failure" | "timed_out" | "startup_failure")
}

/// The spans in which `main` was red. A workflow's colour at a time is the
/// conclusion of its newest run (by creation, so by commit order) that has
/// finished by then: red from a failed run's end until a run created after
/// it finishes green. A run that finishes after a newer run already did
/// changes nothing, so an old commit's late result neither ends nor starts a
/// spell. `main` is red while any workflow is. Cancelled, skipped and neutral
/// runs change nothing. A spell with no green run yet ends at `until`.
/// Sorted, not overlapping.
pub fn red_spells(runs: &[RunRecord], until: i64) -> Vec<(i64, i64)> {
    let mut by_workflow: BTreeMap<u64, Vec<&RunRecord>> = BTreeMap::new();
    for r in runs {
        by_workflow.entry(r.workflow_id).or_default().push(r);
    }
    let mut spells = Vec::new();
    for list in by_workflow.values_mut() {
        list.sort_by_key(|r| (r.completed_at, r.created_at));
        let mut red_since: Option<i64> = None;
        let mut newest: Option<i64> = None;
        for r in list.iter() {
            let red = is_red(&r.conclusion);
            if (!red && r.conclusion != "success") || newest.is_some_and(|n| r.created_at < n) {
                continue;
            }
            newest = Some(r.created_at);
            if red {
                red_since.get_or_insert(r.completed_at);
            } else if let Some(s) = red_since.take() {
                spells.push((s, r.completed_at));
            }
        }
        if let Some(s) = red_since {
            spells.push((s, until.max(s)));
        }
    }
    spells.sort();
    let mut merged: Vec<(i64, i64)> = Vec::new();
    for (s, e) in spells.into_iter().filter(|(s, e)| e > s) {
        match merged.last_mut() {
            Some(last) if s <= last.1 => last.1 = last.1.max(e),
            _ => merged.push((s, e)),
        }
    }
    merged
}

#[cfg(test)]
#[path = "states_tests.rs"]
mod states_tests;
