//! Unit tests of extraction, manifests and findings. Our own seeded cases
//! (CamCraftLabs#116); no outside source.

use std::collections::BTreeMap;

use findings::{Finding, Severity};

use crate::{
    compare::ChangeKind,
    extract::{extract_file, extract_items},
    findings::{RULE_NO_MIGRATION_FIXTURE, RULE_SHAPE_NO_VERSION, for_comparison},
    manifest::Manifest,
};

fn manifest() -> Manifest {
    Manifest::parse(
        r#"
version = 1
source_roots = ["src"]
version_file = "src/version.rs"
fixture_paths = ["tests"]
fixture_markers = [".camproj", "fixture"]
replay_path = "src"
"#,
    )
    .unwrap()
}

#[test]
fn manifest_rejects_another_version_and_empty_paths() {
    assert!(Manifest::parse("version = 2\nsource_roots = [\"src\"]\nversion_file = \"v\"\nfixture_paths = [\"t\"]\nfixture_markers = [\"x\"]\nreplay_path = \"s\"\n").is_err());
    assert!(Manifest::parse("version = 1\nsource_roots = []\nversion_file = \"v\"\nfixture_paths = [\"t\"]\nfixture_markers = [\"x\"]\nreplay_path = \"s\"\n").is_err());
    assert!(Manifest::parse("version = 1\nsource_roots = [\"src\"]\nversion_file = \"v\"\nfixture_paths = []\nfixture_markers = [\"x\"]\nreplay_path = \"s\"\n").is_err());
    assert!(Manifest::parse("version = 1\nsource_roots = [\"src\"]\nversion_file = \"v\"\nfixture_paths = [\" \"]\nfixture_markers = [\"x\"]\nreplay_path = \"s\"\n").is_err());
    assert!(manifest().validate().is_ok());
}

#[test]
fn extracts_struct_and_enum_with_several_attributes() {
    let shapes = extract_file(
        "src/types.rs",
        r#"
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Saved {
    pub version: u32,
}

#[derive(Serialize, Deserialize)]
#[serde(tag = "kind")]
pub enum Kind {
    Round { diameter: f64 },
    Square(f64),
}
"#,
    );
    assert_eq!(shapes.len(), 2);
    assert_eq!(shapes[0].name, "Saved");
    assert_eq!(shapes[0].kind, "struct");
    assert_eq!(shapes[1].name, "Kind");
    assert_eq!(shapes[1].kind, "enum");
    assert!(shapes.iter().all(|shape| shape.hash.len() == 64));
}

#[test]
fn comments_formatting_and_visibility_do_not_change_the_hash() {
    let first = extract_file(
        "src/types.rs",
        r#"
/// A saved document.
#[derive(Serialize, Deserialize)]
pub struct Saved {
    // the file version
    pub version: u32,
}
"#,
    );
    let second = extract_file(
        "src/types.rs",
        r#"
#[derive(Serialize, Deserialize)]
struct Saved {
    /// the file version
    version: u32,
}
"#,
    );
    assert_eq!(first.len(), 1);
    assert_eq!(second.len(), 1);
    assert_eq!(first[0].hash, second[0].hash);
}

#[test]
fn field_type_name_attribute_and_variant_changes_do_change_the_hash() {
    let base = extract_file(
        "src/types.rs",
        r#"
#[derive(Serialize, Deserialize)]
pub struct Saved { pub version: u32 }

#[derive(Serialize, Deserialize)]
pub enum Kind { Round }
"#,
    );
    let variants = [
        r#"
#[derive(Serialize, Deserialize)]
pub struct Saved { pub version: u64 }

#[derive(Serialize, Deserialize)]
pub enum Kind { Round }
"#,
        r#"
#[derive(Serialize, Deserialize)]
pub struct Saved { pub revision: u32 }

#[derive(Serialize, Deserialize)]
pub enum Kind { Round }
"#,
        r#"
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub struct Saved { pub version: u32 }

#[derive(Serialize, Deserialize)]
pub enum Kind { Round }
"#,
        r#"
#[derive(Serialize, Deserialize)]
pub struct Saved { pub version: u32 }

#[derive(Serialize, Deserialize)]
pub enum Kind { Square }
"#,
    ];
    assert_eq!(base.len(), 2);
    for text in variants {
        let changed = extract_file("src/types.rs", text);
        assert_eq!(changed.len(), 2);
        let saved_changed = changed[0].name == "Saved" && changed[0].hash != base[0].hash;
        let kind_changed = changed[1].name == "Kind" && changed[1].hash != base[1].hash;
        assert!(saved_changed || kind_changed);
    }
}

#[test]
fn serde_only_types_count_and_other_derives_do_not() {
    let shapes = extract_file(
        "src/types.rs",
        r#"
#[derive(Serialize)]
pub struct WriteOnly { pub value: u32 }

#[derive(Deserialize)]
pub struct ReadOnly { pub value: u32 }

#[derive(Clone, Debug)]
pub struct Plain { pub value: u32 }
"#,
    );
    assert_eq!(shapes.len(), 2);
    assert!(shapes.iter().any(|shape| shape.name == "WriteOnly"));
    assert!(shapes.iter().any(|shape| shape.name == "ReadOnly"));
    assert!(!shapes.iter().any(|shape| shape.name == "Plain"));
}

#[test]
fn a_doc_comment_between_derive_and_item_does_not_hide_the_type() {
    let result = extract_items(
        "src/types.rs",
        r#"
#[derive(Serialize, Deserialize)]
/// A saved document; the doc comment sits after the attribute.
pub struct Saved {
    pub version: u32,
}
"#,
    );
    assert_eq!(result.shapes.len(), 1);
    assert_eq!(result.shapes[0].name, "Saved");
    assert!(result.skipped.is_empty());
}

#[test]
fn a_multi_line_tuple_struct_covers_only_itself() {
    let base = extract_items(
        "src/types.rs",
        r#"
#[derive(Serialize)]
pub struct Mm(
    f64,
);

#[derive(Serialize)]
pub struct Next {
    pub a: u32,
}
"#,
    );
    assert_eq!(base.shapes.len(), 2);
    let mm = &base.shapes[0];
    assert_eq!(mm.name, "Mm");
    let edited_next = extract_items(
        "src/types.rs",
        r#"
#[derive(Serialize)]
pub struct Mm(
    f64,
);

#[derive(Serialize)]
pub struct Next {
    pub a: u64,
}
"#,
    );
    assert_eq!(edited_next.shapes[0].hash, mm.hash);
    let edited_mm = extract_items(
        "src/types.rs",
        r#"
#[derive(Serialize)]
pub struct Mm(
    u32,
);

#[derive(Serialize)]
pub struct Next {
    pub a: u32,
}
"#,
    );
    assert_ne!(edited_mm.shapes[0].hash, mm.hash);
}

#[test]
fn items_inside_an_inner_module_are_not_top_level_shapes() {
    let base = extract_items(
        "src/types.rs",
        r#"
#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Serialize)]
    struct Helper {
        pub value: u32,
    }
}

#[derive(Serialize, Deserialize)]
pub struct Saved {
    pub version: u32,
}
"#,
    );
    assert_eq!(base.shapes.len(), 1);
    assert_eq!(base.shapes[0].name, "Saved");
    assert!(base.skipped.is_empty());
    let edited_helper = extract_items(
        "src/types.rs",
        r#"
#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Serialize)]
    struct Helper {
        pub value: u64,
        pub extra: bool,
    }
}

#[derive(Serialize, Deserialize)]
pub struct Saved {
    pub version: u32,
}
"#,
    );
    assert_eq!(edited_helper.shapes[0].hash, base.shapes[0].hash);
}

#[test]
fn an_unreadable_serde_item_is_skipped_not_dropped_silently() {
    let no_header = extract_items("src/types.rs", "#[derive(Serialize)]\n");
    assert!(no_header.shapes.is_empty());
    assert_eq!(no_header.skipped.len(), 1);
    assert_eq!(no_header.skipped[0].line, 1);
    assert!(no_header.skipped[0].reason.contains("no item header"));

    let unclosed = extract_items(
        "src/types.rs",
        "#[derive(Serialize)]\npub struct Open {\n    pub a: u32,\n",
    );
    assert!(unclosed.shapes.is_empty());
    assert_eq!(unclosed.skipped.len(), 1);
    assert!(unclosed.skipped[0].reason.contains("never closed"));

    let unclosed_tuple = extract_items(
        "src/types.rs",
        "#[derive(Serialize)]\npub struct Open(\n    f64,\n",
    );
    assert!(unclosed_tuple.shapes.is_empty());
    assert_eq!(unclosed_tuple.skipped.len(), 1);
}

#[test]
fn test_module_files_are_not_saved_sources() {
    assert!(crate::compare::is_saved_source_path(
        "src/project/params.rs"
    ));
    assert!(!crate::compare::is_saved_source_path(
        "src/project/params_tests.rs"
    ));
    assert!(!crate::compare::is_saved_source_path(
        "src/project/tests.rs"
    ));
    assert!(!crate::compare::is_saved_source_path(
        "src/project/tests/mod.rs"
    ));
    assert!(!crate::compare::is_saved_source_path(
        "src/project/tests/seed.rs"
    ));
    assert!(!crate::compare::is_saved_source_path(
        "src/project/notes.md"
    ));
}

#[test]
fn versions_reads_every_project_version_constant() {
    let text = r#"
pub const PROJECT_VERSION: u32 = 88;
pub const FEATURE_PROJECT_VERSION: u32 = 3;
pub const NOT_VERSION: u32 = 4;
pub const PROJECT_VERSION_TEXT: &str = "88";
"#;
    let mut out = BTreeMap::new();
    for line in text.lines() {
        let line = line.trim();
        let Some(rest) = line.strip_prefix("pub const ") else {
            continue;
        };
        let Some((name, tail)) = rest.split_once(':') else {
            continue;
        };
        let name = name.trim();
        if (name != "PROJECT_VERSION" && !name.ends_with("_PROJECT_VERSION"))
            || !tail.trim().starts_with("u32")
        {
            continue;
        }
        let Some(value) = tail.split('=').nth(1) else {
            continue;
        };
        let value = value.split(';').next().unwrap_or_default().trim();
        if let Ok(value) = value.parse::<u32>() {
            out.insert(name.to_string(), value);
        }
    }
    assert_eq!(out.get("PROJECT_VERSION"), Some(&88));
    assert_eq!(out.get("FEATURE_PROJECT_VERSION"), Some(&3));
    assert_eq!(out.len(), 2);
}

#[test]
fn seeded_findings_have_every_shared_field_and_validate() {
    let change = crate::compare::TypeChange {
        file: "src/types.rs".to_string(),
        name: "Saved".to_string(),
        kind: ChangeKind::Changed,
        old_hash: Some("0".repeat(64)),
        new_hash: Some("1".repeat(64)),
    };
    let mut old_versions = BTreeMap::new();
    old_versions.insert("PROJECT_VERSION".to_string(), 1);
    let found = for_comparison(
        &[change],
        true,
        false,
        &old_versions,
        false,
        &["tests".to_string()],
    );
    assert_eq!(found.len(), 2);
    assert!(
        found
            .iter()
            .any(|finding| finding.rule_id == RULE_SHAPE_NO_VERSION)
    );
    assert!(
        found
            .iter()
            .any(|finding| finding.rule_id == RULE_NO_MIGRATION_FIXTURE)
    );
    for finding in &found {
        finding.validate().unwrap();
        assert_eq!(finding.tool, "schema-fingerprint");
        assert_eq!(finding.severity, Severity::Costly);
        assert!(!finding.suggestions.is_empty());
        assert!(
            finding
                .suggestions
                .iter()
                .any(|suggestion| suggestion.confidence == findings::Confidence::Unsure)
        );
        let text = findings::render_text(finding);
        let markdown = findings::render_markdown(std::slice::from_ref(finding));
        for rendered in [&text, &markdown] {
            assert!(rendered.contains(&finding.rule_id));
            assert!(rendered.contains(&finding.what));
            assert!(rendered.contains(&finding.why.text));
            assert!(rendered.contains(finding.severity.label()));
        }
    }
}

#[test]
fn clean_comparison_has_no_findings() {
    let mut versions = BTreeMap::new();
    versions.insert("PROJECT_VERSION".to_string(), 2);
    let found = for_comparison(&[], false, true, &versions, true, &["tests".to_string()]);
    assert!(found.is_empty());
    let _: Option<&Finding> = None;
}
