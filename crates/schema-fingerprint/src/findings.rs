//! Shared-form findings of schema-fingerprint. The form is CamCraftLabs#34;
//! the rules are our own design (CamCraftLabs#116).

use std::collections::BTreeMap;

pub use findings::Finding;
use findings::{Confidence, Location, Severity, Source, Suggestion, Why};

pub const RULE_SHAPE_NO_VERSION: &str = "SCHEMA-FP-SHAPE-NO-VERSION";
pub const RULE_NO_MIGRATION_FIXTURE: &str = "SCHEMA-FP-NO-MIGRATION-FIXTURE";

/// Builds the findings for one comparison.
pub fn for_comparison(
    changed_types: &[crate::compare::TypeChange],
    shape_changed: bool,
    version_changed: bool,
    versions_new: &BTreeMap<String, u32>,
    fixture_present: bool,
    fixture_paths: &[String],
) -> Vec<Finding> {
    let mut out = Vec::new();
    if !shape_changed {
        return out;
    }
    let version_limit = version_summary(versions_new);
    if !version_changed {
        for change in changed_types {
            out.push(shape_without_version(change, &version_limit));
        }
    }
    if !fixture_present {
        out.push(no_migration_fixture(changed_types, fixture_paths));
    }
    out
}

fn shape_without_version(change: &crate::compare::TypeChange, version_limit: &str) -> Finding {
    Finding {
        tool: "schema-fingerprint".to_string(),
        rule_id: RULE_SHAPE_NO_VERSION.to_string(),
        severity: Severity::Costly,
        what: format!(
            "Saved type {} changed shape without a version bump",
            change.name
        ),
        location: Location {
            file: Some(change.file.clone()),
            line: None,
            block: None,
            detail: Some(format!(
                "{}: {} -> {}",
                change_kind(change),
                short_hash(change.old_hash.as_deref()),
                short_hash(change.new_hash.as_deref())
            )),
        },
        why: Why {
            text: "A saved type is the contract between a file and a later build. An old reader can accept a new file and drop a key, or refuse it with a confusing error, because its version check still passes.".to_string(),
            measured: Some(format!(
                "{} shape hash {}",
                change.name,
                full_hash(change.new_hash.as_deref().or(change.old_hash.as_deref()))
            )),
            limit: Some(format!("version must change; it stayed {version_limit}")),
            source: Source {
                document: Some("CamCraftLabs#116".to_string()),
                page: None,
                ncfact: None,
            },
        },
        suggestions: vec![
            Suggestion {
                fix: "Bump the project version and carry old files through an explicit load migration.".to_string(),
                trade_off: "Older builds then refuse the new file; the migration code and its test grow.".to_string(),
                confidence: Confidence::Sure,
            },
            Suggestion {
                fix: "Keep the version only if the change is provably inert, and record that proof with a migration fixture.".to_string(),
                trade_off: "This relies on the default being exactly the old behaviour; a missed key can still load wrong.".to_string(),
                confidence: Confidence::Unsure,
            },
        ],
        no_safe_suggestion: None,
    }
}

fn no_migration_fixture(
    changed_types: &[crate::compare::TypeChange],
    fixture_paths: &[String],
) -> Finding {
    let names: Vec<&str> = changed_types
        .iter()
        .map(|change| change.name.as_str())
        .collect();
    Finding {
        tool: "schema-fingerprint".to_string(),
        rule_id: RULE_NO_MIGRATION_FIXTURE.to_string(),
        severity: Severity::Costly,
        what: "A saved shape changed without a migration fixture".to_string(),
        location: Location {
            file: Some(changed_types.first().map(|change| change.file.clone()).unwrap_or_default()),
            line: None,
            block: None,
            detail: Some(names.join(", ")),
        },
        why: Why {
            text: "Without an old-file fixture, CI cannot show that a saved file from an earlier build still loads, migrates or is refused as intended.".to_string(),
            measured: Some(format!("{} changed saved types", changed_types.len())),
            limit: Some(format!(
                "one changed fixture under {}",
                fixture_paths.join(", ")
            )),
            source: Source {
                document: Some("CamCraftLabs#116".to_string()),
                page: None,
                ncfact: None,
            },
        },
        suggestions: vec![
            Suggestion {
                fix: "Add or change a fixture that loads an older saved file and checks the migrated or refused result.".to_string(),
                trade_off: "The fixture must be kept as history grows; a vague fixture proves little.".to_string(),
                confidence: Confidence::Sure,
            },
            Suggestion {
                fix: "Record why no fixture is needed when the shape change is covered by an existing compatibility law.".to_string(),
                trade_off: "A written reason does not run in CI, so a later refactor can break it silently.".to_string(),
                confidence: Confidence::Unsure,
            },
        ],
        no_safe_suggestion: None,
    }
}

fn change_kind(change: &crate::compare::TypeChange) -> &'static str {
    match change.kind {
        crate::compare::ChangeKind::Added => "added",
        crate::compare::ChangeKind::Removed => "removed",
        crate::compare::ChangeKind::Changed => "changed",
    }
}

pub fn version_summary(versions: &BTreeMap<String, u32>) -> String {
    if versions.is_empty() {
        return "no version constants".to_string();
    }
    versions
        .iter()
        .map(|(name, value)| format!("{name}={value}"))
        .collect::<Vec<_>>()
        .join(", ")
}

fn short_hash(hash: Option<&str>) -> String {
    hash.map(|hash| hash.chars().take(12).collect())
        .unwrap_or_else(|| "-".to_string())
}

fn full_hash(hash: Option<&str>) -> String {
    hash.unwrap_or("-").to_string()
}
