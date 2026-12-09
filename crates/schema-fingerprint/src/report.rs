//! Text, Markdown and JSON reports. Our own design (CamCraftLabs#116); the
//! finding rendering comes from the shared findings crate.

use std::fmt::Write as _;

use crate::{compare::Comparison, replay::ReplayReport};

/// Renders one comparison as plain text.
pub fn compare_text(comparison: &Comparison) -> String {
    let mut out = String::new();
    let _ = writeln!(
        out,
        "schema-fingerprint: {} -> {}",
        comparison.old_commit, comparison.new_commit
    );
    let _ = writeln!(
        out,
        "saved types: {} -> {}; shape changed: {} ({} changed)",
        comparison.old_type_count,
        comparison.new_type_count,
        yes_no(comparison.shape_changed),
        comparison.changed_types.len()
    );
    let _ = writeln!(
        out,
        "version: {}; {}",
        yes_no(comparison.version_changed),
        crate::findings::version_summary(&comparison.versions_new)
    );
    let _ = writeln!(
        out,
        "migration fixture: {} ({})",
        yes_no(comparison.fixture_present),
        if comparison.fixture_files.is_empty() {
            "none changed".to_string()
        } else {
            comparison.fixture_files.join(", ")
        }
    );
    for change in &comparison.changed_types {
        let _ = writeln!(
            out,
            "  {:<7} {}::{} {} -> {}",
            change_kind(&change.kind),
            change.file,
            change.name,
            short(change.old_hash.as_deref()),
            short(change.new_hash.as_deref())
        );
    }
    if !comparison.skipped.is_empty() {
        let _ = writeln!(out, "skipped items: {}", comparison.skipped.len());
        for item in &comparison.skipped {
            let _ = writeln!(out, "  {}:{}: {}", item.file, item.line, item.reason);
        }
    }
    for finding in &comparison.findings {
        out.push_str(&findings::render_text(finding));
    }
    out
}

/// Renders one comparison as Markdown.
pub fn compare_markdown(comparison: &Comparison) -> String {
    let mut out = String::new();
    let _ = writeln!(
        out,
        "## schema-fingerprint: `{}` -> `{}`\n",
        comparison.old_ref, comparison.new_ref
    );
    let _ = writeln!(
        out,
        "- shape changed: **{}** ({} changed types)\n- version changed: **{}** ({})\n- migration fixture: **{}**\n",
        yes_no(comparison.shape_changed),
        comparison.changed_types.len(),
        yes_no(comparison.version_changed),
        crate::findings::version_summary(&comparison.versions_new),
        yes_no(comparison.fixture_present)
    );
    if comparison.changed_types.is_empty() {
        out.push_str("No saved type shape changed.\n");
    } else {
        out.push_str("| File | Type | Change | Old hash | New hash |\n|---|---|---|---|---|\n");
        for change in &comparison.changed_types {
            let _ = writeln!(
                out,
                "| `{}` | `{}` | {} | `{}` | `{}` |",
                change.file,
                change.name,
                change_kind(&change.kind),
                short(change.old_hash.as_deref()),
                short(change.new_hash.as_deref())
            );
        }
    }
    if !comparison.skipped.is_empty() {
        out.push_str("\nSkipped items the extractor could not read:\n\n");
        for item in &comparison.skipped {
            let _ = writeln!(out, "- `{}` line {}: {}", item.file, item.line, item.reason);
        }
    }
    if !comparison.findings.is_empty() {
        out.push_str(&findings::render_markdown(&comparison.findings));
    }
    out
}

/// Renders a replay as Markdown, including the findings in shared form.
pub fn replay_markdown(report: &ReplayReport) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "## schema-fingerprint replay: `{}`\n", report.revision);
    let _ = writeln!(
        out,
        "Rows: {} requested, {} returned. Changes found: {}. Missing bumps: {}. Missing fixtures: {}.\n",
        report.requested_count,
        report.rows.len(),
        report.changes_found,
        report.missing_bumps,
        report.missing_fixtures
    );
    out.push_str("| PR | Merge | Shape changed | Types | Version | Fixture | Missing bump |\n|---:|---|---|---:|---|---|---|\n");
    for row in &report.rows {
        let _ = writeln!(
            out,
            "| {} | `{}` | {} | {} | {} | {} | {} |",
            row.pull_request
                .map(|pr| format!("#{pr}"))
                .unwrap_or_else(|| "-".to_string()),
            short_hash(&row.merge),
            yes_no(row.shape_changed),
            row.changed_types.len(),
            yes_no(row.version_changed),
            yes_no(row.fixture_present),
            yes_no(row.missing_bump)
        );
    }
    if !report.findings.is_empty() {
        out.push_str(&findings::render_markdown(&report.findings));
    }
    out
}

/// Renders a replay as plain text.
pub fn replay_text(report: &ReplayReport) -> String {
    let mut out = String::new();
    let _ = writeln!(
        out,
        "schema-fingerprint replay {}\nrows: {}\nchanges found: {}\nmissing bumps: {}\nmissing fixtures: {}\n",
        report.revision,
        report.rows.len(),
        report.changes_found,
        report.missing_bumps,
        report.missing_fixtures
    );
    for row in &report.rows {
        let _ = writeln!(
            out,
            "{} {} shape={} types={} version={} fixture={} missing_bump={}",
            row.pull_request
                .map(|pr| format!("#{pr}"))
                .unwrap_or_else(|| "-".to_string()),
            short_hash(&row.merge),
            yes_no(row.shape_changed),
            row.changed_types.len(),
            yes_no(row.version_changed),
            yes_no(row.fixture_present),
            yes_no(row.missing_bump)
        );
    }
    for finding in &report.findings {
        out.push_str(&findings::render_text(finding));
    }
    out
}

fn yes_no(value: bool) -> &'static str {
    if value { "yes" } else { "no" }
}

fn change_kind(kind: &crate::compare::ChangeKind) -> &'static str {
    match kind {
        crate::compare::ChangeKind::Added => "added",
        crate::compare::ChangeKind::Removed => "removed",
        crate::compare::ChangeKind::Changed => "changed",
    }
}

fn short(hash: Option<&str>) -> String {
    hash.map(|hash| hash.chars().take(12).collect())
        .unwrap_or_else(|| "-".to_string())
}

fn short_hash(hash: &str) -> String {
    hash.chars().take(12).collect()
}
