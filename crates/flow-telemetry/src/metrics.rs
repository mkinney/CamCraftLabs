//! The flow numbers of one date range, computed from a snapshot: pull
//! requests opened and merged, time in each state, the merge-ready queue,
//! reviews per merged PR and red-main minutes. Percentiles use the nearest
//! rank (the value at rank ceil(p·n) of the sorted list). Original design;
//! the measures follow docs/velocity/2026-12-06/data/data-report.md.

use std::collections::BTreeMap;

use crate::states::{self, State};
use crate::{EventKind, Options, Range, RunRecord, Snapshot};

/// The unit of a measure, for rendering.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unit {
    Count,
    Hours,
    Minutes,
    Percent,
    /// A count averaged or ranked over PRs (one decimal).
    PerPr,
}

/// One number of a report. `value` is `None` when there is nothing to
/// measure (for example a median of no merged PRs).
#[derive(Debug, Clone, PartialEq)]
pub struct Measure {
    pub section: &'static str,
    pub name: String,
    pub value: Option<f64>,
    pub unit: Unit,
}

/// The numbers of one range.
#[derive(Debug, Clone, PartialEq)]
pub struct Report {
    pub repo: String,
    pub range: Range,
    pub measures: Vec<Measure>,
    /// Limits of the data that the reader should know.
    pub notes: Vec<String>,
}

pub const S_PULLS: &str = "Pull requests";
pub const S_STATE: &str = "Time in each state, per merged PR (hours)";
pub const S_HOURS: &str = "PR-hours spent in each state inside the range (all PRs)";
pub const S_QUEUE: &str = "Merge-ready queue (open PRs holding the label, weighted by time)";
pub const S_REVIEWS: &str = "Reviews per merged PR";
pub const S_RED: &str = "Red main";

/// The value at the nearest rank ceil(p·n) of an ascending list.
pub fn percentile(sorted: &[f64], p: f64) -> Option<f64> {
    if sorted.is_empty() {
        return None;
    }
    let rank = ((p * sorted.len() as f64).ceil() as usize).clamp(1, sorted.len());
    Some(sorted[rank - 1])
}

fn mean(v: &[f64]) -> Option<f64> {
    (!v.is_empty()).then(|| v.iter().sum::<f64>() / v.len() as f64)
}

fn sorted(mut v: Vec<f64>) -> Vec<f64> {
    v.sort_by(f64::total_cmp);
    v
}

struct Out(Vec<Measure>);

impl Out {
    fn add(
        &mut self,
        section: &'static str,
        name: impl Into<String>,
        value: Option<f64>,
        unit: Unit,
    ) {
        self.0.push(Measure {
            section,
            name: name.into(),
            value,
            unit,
        });
    }

    fn spread(&mut self, section: &'static str, what: &str, v: Vec<f64>, unit: Unit) {
        let v = sorted(v);
        self.add(
            section,
            format!("{what}: median"),
            percentile(&v, 0.5),
            unit,
        );
        self.add(section, format!("{what}: p90"), percentile(&v, 0.9), unit);
        self.add(section, format!("{what}: mean"), mean(&v), unit);
    }
}

/// Computes the report of `range`. The range must start at or after the
/// snapshot's `since`, or PRs closed before `since` would be missing.
pub fn report(snap: &Snapshot, range: Range, opts: &Options) -> Result<Report, String> {
    if range.start < snap.since {
        return Err(format!(
            "the range starts {} but the snapshot holds PRs only from {}; read a new snapshot with an earlier --since",
            crate::time::format_date(range.start),
            crate::time::format_date(snap.since)
        ));
    }
    let mut notes = Vec::new();
    let until = snap.fetched_at;
    if range.end > until {
        notes.push(format!(
            "The range ends after the snapshot was read ({}); open states and red spells count up to that time.",
            crate::time::format_date(until)
        ));
    }
    let label = opts.merge_ready_label.as_str();
    if !snap.pulls.iter().any(|p| {
        p.events
            .iter()
            .any(|e| matches!(&e.kind, EventKind::Labeled { label: l } if l == label))
    }) {
        notes.push(format!(
            "No PR in the snapshot was ever labelled `{label}`: the merge-ready state and queue are empty. Use --label for this repository's label."
        ));
    }
    let runs: Vec<RunRecord> = snap
        .runs
        .iter()
        .filter(|r| opts.counts_workflow(&r.workflow))
        .cloned()
        .collect();
    if opts.workflows.is_empty() {
        notes.push("Red main counts the runs of every workflow on the default branch.".to_string());
    } else {
        notes.push(format!(
            "Red main counts the runs of these workflows only: {}.",
            opts.workflows.join(", ")
        ));
        if runs.is_empty() {
            notes.push("No run in the snapshot is of these workflows.".to_string());
        }
    }
    let mut out = Out(Vec::new());
    pulls(&mut out, snap, range);
    state_times(&mut out, snap, range, label);
    queue(&mut out, snap, range, label);
    reviews(&mut out, snap, range);
    red_main(&mut out, &runs, snap.fetched_at, range);
    Ok(Report {
        repo: snap.repo.clone(),
        range,
        measures: out.0,
        notes,
    })
}

fn pulls(out: &mut Out, snap: &Snapshot, range: Range) {
    let count = |f: &dyn Fn(&crate::PullRecord) -> bool| {
        Some(snap.pulls.iter().filter(|p| f(p)).count() as f64)
    };
    out.add(
        S_PULLS,
        "opened",
        count(&|p| range.contains(p.created_at)),
        Unit::Count,
    );
    out.add(
        S_PULLS,
        "merged",
        count(&|p| p.merged_at.is_some_and(|t| range.contains(t))),
        Unit::Count,
    );
    out.add(
        S_PULLS,
        "closed without merge",
        count(&|p| p.merged_at.is_none() && p.closed_at.is_some_and(|t| range.contains(t))),
        Unit::Count,
    );
    let at = range.end.min(snap.fetched_at);
    out.add(
        S_PULLS,
        "open at the end of the range",
        count(&|p| p.created_at < at && states::end_of(p, i64::MAX) >= at),
        Unit::Count,
    );
}

fn hours(secs: i64) -> f64 {
    secs as f64 / 3600.0
}

fn state_times(out: &mut Out, snap: &Snapshot, range: Range, label: &str) {
    let mut per_state: BTreeMap<State, Vec<f64>> = BTreeMap::new();
    let mut open_to_merge = Vec::new();
    let mut in_range: BTreeMap<State, i64> = BTreeMap::new();
    for p in &snap.pulls {
        let spans = states::intervals(p, label, snap.fetched_at);
        for s in &spans {
            *in_range.entry(s.state).or_default() += range.overlap(s.start, s.end);
        }
        let Some(merged) = p.merged_at.filter(|t| range.contains(*t)) else {
            continue;
        };
        open_to_merge.push(hours(merged - p.created_at));
        for st in State::ALL {
            let secs: i64 = spans
                .iter()
                .filter(|s| s.state == st)
                .map(|s| s.end - s.start)
                .sum();
            per_state.entry(st).or_default().push(hours(secs));
        }
    }
    for st in State::ALL {
        let v = per_state.remove(&st).unwrap_or_default();
        out.spread(S_STATE, st.name(), v, Unit::Hours);
    }
    out.spread(S_STATE, "opened → merged", open_to_merge, Unit::Hours);
    let total: i64 = in_range.values().sum();
    for st in State::ALL {
        let secs = in_range.get(&st).copied().unwrap_or(0);
        out.add(S_HOURS, st.name(), Some(hours(secs)), Unit::Hours);
        let share = (total > 0).then_some(100.0 * secs as f64 / total as f64);
        out.add(
            S_HOURS,
            format!("{}: share", st.name()),
            share,
            Unit::Percent,
        );
    }
}

/// The time-weighted level of the queue: seconds spent at each queue size.
pub fn queue_levels(snap: &Snapshot, range: Range, label: &str) -> BTreeMap<i64, i64> {
    let end = range.end.min(snap.fetched_at);
    let mut steps: Vec<(i64, i64)> = Vec::new();
    for p in &snap.pulls {
        for s in states::intervals(p, label, snap.fetched_at) {
            if s.state == State::MergeReady && range.overlap(s.start, s.end) > 0 {
                steps.push((s.start.max(range.start), 1));
                steps.push((s.end.min(end), -1));
            }
        }
    }
    steps.sort();
    let mut levels = BTreeMap::new();
    let (mut level, mut at) = (0i64, range.start);
    for (t, d) in steps {
        if t > at {
            *levels.entry(level).or_insert(0) += t - at;
            at = t;
        }
        level += d;
    }
    if end > at {
        *levels.entry(level).or_insert(0) += end - at;
    }
    levels
}

fn queue(out: &mut Out, snap: &Snapshot, range: Range, label: &str) {
    let levels = queue_levels(snap, range, label);
    let total: i64 = levels.values().sum();
    let weighted = |p: f64| {
        let mut acc = 0;
        for (level, secs) in &levels {
            acc += secs;
            if acc as f64 >= p * total as f64 {
                return Some(*level as f64);
            }
        }
        None
    };
    let mean =
        (total > 0).then(|| levels.iter().map(|(l, s)| (l * s) as f64).sum::<f64>() / total as f64);
    out.add(S_QUEUE, "median", weighted(0.5), Unit::Count);
    out.add(S_QUEUE, "p90", weighted(0.9), Unit::Count);
    out.add(S_QUEUE, "mean", mean, Unit::PerPr);
    out.add(
        S_QUEUE,
        "min",
        levels.keys().next().map(|l| *l as f64),
        Unit::Count,
    );
    out.add(
        S_QUEUE,
        "max",
        levels.keys().last().map(|l| *l as f64),
        Unit::Count,
    );
}

fn reviews(out: &mut Out, snap: &Snapshot, range: Range) {
    let mut per_pr = Vec::new();
    let mut by_role: BTreeMap<String, usize> = BTreeMap::new();
    let mut by_state: BTreeMap<String, usize> = BTreeMap::new();
    for p in &snap.pulls {
        if !p.merged_at.is_some_and(|t| range.contains(t)) {
            continue;
        }
        let mut n = 0;
        for e in &p.events {
            if let EventKind::Review { state, role } = &e.kind {
                n += 1;
                *by_role.entry(role.clone()).or_default() += 1;
                *by_state.entry(state.to_lowercase()).or_default() += 1;
            }
        }
        per_pr.push(n as f64);
    }
    let total: f64 = per_pr.iter().sum();
    let none = per_pr.iter().filter(|n| **n == 0.0).count();
    out.add(S_REVIEWS, "reviews on merged PRs", Some(total), Unit::Count);
    out.spread(S_REVIEWS, "reviews per PR", per_pr.clone(), Unit::PerPr);
    let v = sorted(per_pr);
    out.add(
        S_REVIEWS,
        "reviews per PR: max",
        v.last().copied(),
        Unit::Count,
    );
    out.add(
        S_REVIEWS,
        "merged PRs with no review",
        Some(none as f64),
        Unit::Count,
    );
    for (role, n) in by_role {
        out.add(
            S_REVIEWS,
            format!("by role {role}"),
            Some(n as f64),
            Unit::Count,
        );
    }
    for (state, n) in by_state {
        out.add(
            S_REVIEWS,
            format!("with state {state}"),
            Some(n as f64),
            Unit::Count,
        );
    }
}

fn red_main(out: &mut Out, runs: &[RunRecord], until: i64, range: Range) {
    let spells = states::red_spells(runs, until);
    let red: i64 = spells.iter().map(|(s, e)| range.overlap(*s, *e)).sum();
    let len = range.end.min(until) - range.start;
    out.add(S_RED, "red minutes", Some(red as f64 / 60.0), Unit::Minutes);
    let share = (len > 0).then_some(100.0 * red as f64 / len as f64);
    out.add(S_RED, "share of the range", share, Unit::Percent);
    let started = spells.iter().filter(|(s, _)| range.contains(*s)).count();
    out.add(
        S_RED,
        "red spells that started in the range",
        Some(started as f64),
        Unit::Count,
    );
    let failed = runs
        .iter()
        .filter(|r| states::is_red(&r.conclusion) && range.contains(r.completed_at))
        .count();
    out.add(
        S_RED,
        "failed runs on main",
        Some(failed as f64),
        Unit::Count,
    );
}

#[cfg(test)]
#[path = "metrics_tests.rs"]
mod metrics_tests;
