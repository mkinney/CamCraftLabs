//! Replay over merged pull requests that touch the saved-type contract.
//! Our own design (CamCraftLabs#116); CamCraft is read-only.

use std::path::Path;

use serde::Serialize;

use crate::{
    compare::{Comparison, Git, compare},
    manifest::Manifest,
};
use findings::Finding;

/// One replayed merge commit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ReplayRow {
    pub pull_request: Option<u32>,
    pub merge: String,
    pub base: String,
    pub head: String,
    pub subject: String,
    pub changed_files: usize,
    pub shape_changed: bool,
    pub changed_types: Vec<crate::compare::TypeChange>,
    pub version_changed: bool,
    pub versions_old: String,
    pub versions_new: String,
    pub fixture_present: bool,
    pub fixture_files: Vec<String>,
    pub missing_bump: bool,
    pub missing_fixture: bool,
    pub findings: Vec<Finding>,
}

/// The whole replay and its findings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ReplayReport {
    pub schema_version: u32,
    pub revision: String,
    pub requested_count: usize,
    pub rows: Vec<ReplayRow>,
    pub changes_found: usize,
    pub missing_bumps: usize,
    pub missing_fixtures: usize,
    pub findings: Vec<Finding>,
}

impl ReplayReport {
    /// True when at least one finding is reported.
    pub fn has_findings(&self) -> bool {
        !self.findings.is_empty()
    }
}

/// Replays the last `count` first-parent merge commits that touch the saved
/// type roots, comparing each merge base with its merged head.
pub fn replay(
    checkout: &Path,
    manifest: &Manifest,
    revision: &str,
    count: usize,
) -> Result<ReplayReport, String> {
    if count == 0 {
        return Err("count must be greater than zero".to_string());
    }
    let git = Git::new(checkout);
    // A merge can touch the project directory without touching a saved-type
    // source file. Scan a wider window, keep the merges that do, then compare
    // only those; this keeps the replay to the requested count.
    let scan_count = count.saturating_mul(6).max(count + 10);
    let merges = git.merge_log(revision, scan_count, &manifest.replay_path)?;
    let mut selected = Vec::with_capacity(count);
    for merge in merges {
        if selected.len() == count {
            break;
        }
        let base = git.merge_base(&merge.base, &merge.head)?;
        let changed_files = git.diff_names(&base, &merge.head)?;
        if changed_files
            .iter()
            .any(|path| touches_saved_source(manifest, path))
        {
            selected.push((merge, base, changed_files.len()));
        }
    }
    let mut rows = Vec::with_capacity(selected.len());
    let mut findings = Vec::new();
    for (merge, base, changed_files) in selected {
        let comparison = compare(&git, manifest, &base, &merge.head)?;
        let missing_bump = comparison.shape_changed && !comparison.version_changed;
        let missing_fixture = comparison.shape_changed && !comparison.fixture_present;
        findings.extend(comparison.findings.iter().cloned());
        rows.push(ReplayRow {
            pull_request: merge.pull_request(),
            merge: merge.commit,
            base,
            head: merge.head,
            subject: merge.subject,
            changed_files,
            shape_changed: comparison.shape_changed,
            changed_types: comparison.changed_types,
            version_changed: comparison.version_changed,
            versions_old: crate::findings::version_summary(&comparison.versions_old),
            versions_new: crate::findings::version_summary(&comparison.versions_new),
            fixture_present: comparison.fixture_present,
            fixture_files: comparison.fixture_files,
            missing_bump,
            missing_fixture,
            findings: comparison.findings,
        });
    }
    let changes_found = rows.iter().filter(|row| row.shape_changed).count();
    let missing_bumps = rows.iter().filter(|row| row.missing_bump).count();
    let missing_fixtures = rows.iter().filter(|row| row.missing_fixture).count();
    Ok(ReplayReport {
        schema_version: crate::manifest::SCHEMA_VERSION,
        revision: revision.to_string(),
        requested_count: count,
        rows,
        changes_found,
        missing_bumps,
        missing_fixtures,
        findings,
    })
}

fn touches_saved_source(manifest: &Manifest, path: &str) -> bool {
    if !path.ends_with(".rs") || path.ends_with("_tests.rs") || path.contains("/tests/") {
        return false;
    }
    manifest.source_roots.iter().any(|root| {
        let root = root.trim_end_matches('/');
        path == root || path.starts_with(&format!("{root}/"))
    })
}

/// Keeps the comparison type reachable from this module for callers that
/// build a report from one comparison.
pub fn row_from_comparison(
    git: &Git<'_>,
    merge_commit: &str,
    base: &str,
    head: &str,
    subject: &str,
    comparison: Comparison,
) -> Result<ReplayRow, String> {
    let changed_files = git.diff_names(base, head)?.len();
    let missing_bump = comparison.shape_changed && !comparison.version_changed;
    let missing_fixture = comparison.shape_changed && !comparison.fixture_present;
    Ok(ReplayRow {
        pull_request: None,
        merge: merge_commit.to_string(),
        base: base.to_string(),
        head: head.to_string(),
        subject: subject.to_string(),
        changed_files,
        shape_changed: comparison.shape_changed,
        changed_types: comparison.changed_types,
        version_changed: comparison.version_changed,
        versions_old: crate::findings::version_summary(&comparison.versions_old),
        versions_new: crate::findings::version_summary(&comparison.versions_new),
        fixture_present: comparison.fixture_present,
        fixture_files: comparison.fixture_files,
        missing_bump,
        missing_fixture,
        findings: comparison.findings,
    })
}
