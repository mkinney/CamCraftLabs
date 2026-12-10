//! flow-telemetry: read-only flow numbers of a repository's pull requests for
//! a date range (CamCraftLabs#118, velocity council idea 10 of
//! CamCraftLabs#28): time in each state, size of the merge-ready queue,
//! reviews per PR and red-main minutes, as a Markdown table, and two ranges
//! side by side. Original design; the measures follow the velocity data
//! report (docs/velocity/2026-12-06/data/data-report.md). It only reads: every
//! GitHub call is a GET or a GraphQL query, and it never posts.
//!
//! No person is named in a snapshot or a report: the reader never asks GitHub
//! for a login or a name, only for the author association (a role such as
//! OWNER, COLLABORATOR or CONTRIBUTOR).

pub mod gh;
pub mod metrics;
pub mod render;
pub mod states;
pub mod time;

use serde::{Deserialize, Serialize};

/// The snapshot format version. A change of the fields raises it.
pub const SNAPSHOT_SCHEMA: u32 = 1;

/// Everything a report needs, as read from GitHub once. A report reads only
/// this, so the same snapshot gives the same numbers again.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Snapshot {
    pub schema: u32,
    /// `owner/name` of the repository that was read.
    pub repo: String,
    /// When the snapshot was read (seconds since 1970-01-01 UTC). An open
    /// state or a red spell with no end yet ends here.
    pub fetched_at: i64,
    /// The snapshot holds every PR updated at or after this time, and every
    /// PR still open when it was read.
    pub since: i64,
    pub pulls: Vec<PullRecord>,
    pub runs: Vec<RunRecord>,
}

/// One pull request: its times, its draft and label changes and its reviews.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PullRecord {
    pub number: u64,
    /// The author's association with the repository: a role, never a name.
    pub author_role: String,
    pub created_at: i64,
    pub closed_at: Option<i64>,
    pub merged_at: Option<i64>,
    /// Whether it was a draft when it was read.
    pub is_draft: bool,
    /// Draft, label and review events in time order.
    pub events: Vec<Event>,
}

/// One timeline event of a pull request.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Event {
    pub at: i64,
    #[serde(flatten)]
    pub kind: EventKind,
}

/// What happened.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum EventKind {
    /// Marked ready for review.
    Ready,
    /// Converted to a draft.
    Draft,
    Labeled {
        label: String,
    },
    Unlabeled {
        label: String,
    },
    /// A submitted review; `role` is the reviewer's association.
    Review {
        state: String,
        role: String,
    },
}

/// One completed workflow run on the default branch.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunRecord {
    pub workflow_id: u64,
    /// The workflow file, e.g. `.github/workflows/post-merge.yml`.
    #[serde(default)]
    pub workflow: String,
    /// When the run was created (about when its commit was pushed); 0 when
    /// unknown, and then runs count in the order they finished.
    #[serde(default)]
    pub created_at: i64,
    /// GitHub's conclusion: `success`, `failure`, `cancelled`, ...
    pub conclusion: String,
    /// When the run finished (its last update).
    pub completed_at: i64,
}

/// A half-open time range `[start, end)` in seconds since 1970 UTC.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Range {
    pub start: i64,
    pub end: i64,
}

impl Range {
    /// A range; `end` must be after `start`.
    pub fn new(start: i64, end: i64) -> Result<Self, String> {
        if end <= start {
            return Err(format!(
                "the range ends ({}) at or before it starts ({})",
                time::format_date(end),
                time::format_date(start)
            ));
        }
        Ok(Range { start, end })
    }

    /// True when `t` is inside the range.
    pub fn contains(&self, t: i64) -> bool {
        t >= self.start && t < self.end
    }

    /// The part of `[a, b)` that lies in the range, in seconds (0 when none).
    pub fn overlap(&self, a: i64, b: i64) -> i64 {
        (b.min(self.end) - a.max(self.start)).max(0)
    }

    /// The range as `YYYY-MM-DD → YYYY-MM-DD` (the end is exclusive).
    pub fn label(&self) -> String {
        format!(
            "{} → {}",
            time::format_date(self.start),
            time::format_date(self.end)
        )
    }
}

/// The options of a report: which label marks the merge-ready queue, and
/// which workflows count for red main.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Options {
    pub merge_ready_label: String,
    /// Workflow files (a file name such as `post-merge.yml` or the full
    /// path) whose runs count for red main; empty means every workflow.
    pub workflows: Vec<String>,
}

impl Options {
    /// True when runs of this workflow file count for red main.
    pub fn counts_workflow(&self, path: &str) -> bool {
        let file = path.rsplit('/').next().unwrap_or(path);
        self.workflows.is_empty() || self.workflows.iter().any(|w| w == path || w == file)
    }
}

impl Default for Options {
    fn default() -> Self {
        Options {
            merge_ready_label: "merge-ready".to_string(),
            workflows: Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests;
