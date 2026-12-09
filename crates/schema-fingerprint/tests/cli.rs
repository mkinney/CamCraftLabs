//! CLI tests over a small generated git repository. Seeded cases of
//! CamCraftLabs#116; no outside source.

use std::{fs, path::PathBuf, process::Command};

use serde_json::Value;

struct Repo {
    root: PathBuf,
}

impl Repo {
    fn new(tag: &str) -> Self {
        let root = std::env::temp_dir().join(format!(
            "schema-fingerprint-{tag}-{}-{}",
            std::process::id(),
            nanos()
        ));
        if root.exists() {
            fs::remove_dir_all(&root).unwrap();
        }
        fs::create_dir_all(&root).unwrap();
        let repo = Self { root };
        repo.git(&["init"]);
        repo.git(&["config", "user.name", "q116-test"]);
        repo.git(&["config", "user.email", "q116@example.invalid"]);
        repo.write("manifest.toml", MANIFEST);
        repo.write("src/version.rs", "pub const PROJECT_VERSION: u32 = 1;\n");
        repo.write(
            "src/types.rs",
            r#"#[derive(Serialize, Deserialize)]
pub struct Saved {
    pub version: u32,
}
"#,
        );
        repo.write("tests/base.camproj", "{}\n");
        repo.git(&["add", "."]);
        repo.git(&["commit", "-m", "base"]);
        repo
    }

    fn git(&self, args: &[&str]) -> std::process::Output {
        let output = Command::new("git")
            .arg("-C")
            .arg(&self.root)
            .args(args)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        output
    }

    fn write(&self, path: &str, text: &str) {
        let path = self.root.join(path);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(path, text).unwrap();
    }

    fn commit_all(&self, message: &str) {
        self.git(&["add", "."]);
        self.git(&["commit", "-m", message]);
    }

    fn rev_parse(&self, revision: &str) -> String {
        let output = self.git(&["rev-parse", revision]);
        String::from_utf8(output.stdout).unwrap().trim().to_string()
    }

    fn manifest_path(&self) -> String {
        self.root.join("manifest.toml").display().to_string()
    }

    fn schema(&self, args: &[&str]) -> std::process::Output {
        let (command, args) = args.split_first().unwrap();
        Command::new(env!("CARGO_BIN_EXE_schema-fingerprint"))
            .arg(command)
            .arg("--checkout")
            .arg(&self.root)
            .args(args)
            .output()
            .unwrap()
    }
}

impl Drop for Repo {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn nanos() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos()
}

const MANIFEST: &str = r#"version = 1
source_roots = ["src"]
version_file = "src/version.rs"
fixture_paths = ["tests"]
fixture_markers = [".camproj", "fixture"]
replay_path = "src"
"#;

#[test]
fn compare_reports_a_bumped_shape_with_a_fixture_as_clean() {
    let repo = Repo::new("clean");
    let base = repo.rev_parse("HEAD");
    repo.write(
        "src/types.rs",
        r#"#[derive(Serialize, Deserialize)]
pub struct Saved {
    pub version: u32,
    #[serde(default)]
    pub name: String,
}
"#,
    );
    repo.write("src/version.rs", "pub const PROJECT_VERSION: u32 = 2;\n");
    repo.write("tests/bumped_fixture.camproj", "{}\n");
    repo.commit_all("bump");
    let head = repo.rev_parse("HEAD");
    let output = repo.schema(&[
        "compare",
        "--old",
        &base,
        "--new",
        &head,
        "--manifest",
        &repo.manifest_path(),
        "--format",
        "json",
    ]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["schema_version"], Value::from(1));
    assert_eq!(report["shape_changed"], Value::Bool(true));
    assert_eq!(report["version_changed"], Value::Bool(true));
    assert_eq!(report["fixture_present"], Value::Bool(true));
    assert_eq!(report["changed_types"].as_array().unwrap().len(), 1);
    assert_eq!(report["findings"].as_array().unwrap().len(), 0);
}

#[test]
fn compare_reports_missing_version_and_fixture_as_findings() {
    let repo = Repo::new("missing");
    let base = repo.rev_parse("HEAD");
    repo.write(
        "src/types.rs",
        r#"#[derive(Serialize, Deserialize)]
pub struct Saved {
    pub version: u32,
    #[serde(default)]
    pub name: String,
}
"#,
    );
    repo.commit_all("shape without a bump");
    let head = repo.rev_parse("HEAD");
    let output = repo.schema(&[
        "compare",
        "--old",
        &base,
        "--new",
        &head,
        "--manifest",
        &repo.manifest_path(),
        "--format",
        "json",
    ]);
    assert_eq!(output.status.code(), Some(1));
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    let findings = report["findings"].as_array().unwrap();
    assert_eq!(findings.len(), 2);
    let rules: Vec<&str> = findings
        .iter()
        .map(|finding| finding["rule_id"].as_str().unwrap())
        .collect();
    assert!(rules.contains(&"SCHEMA-FP-SHAPE-NO-VERSION"));
    assert!(rules.contains(&"SCHEMA-FP-NO-MIGRATION-FIXTURE"));
    assert_eq!(report["version_changed"], Value::Bool(false));
    assert_eq!(report["fixture_present"], Value::Bool(false));
}

#[test]
fn compare_reports_items_the_extractor_could_not_read() {
    let repo = Repo::new("skipped");
    let base = repo.rev_parse("HEAD");
    repo.write(
        "src/types.rs",
        r#"#[derive(Serialize)]
pub struct Open {
    pub a: u32,
"#,
    );
    repo.commit_all("unclosed type");
    let head = repo.rev_parse("HEAD");
    let output = repo.schema(&[
        "compare",
        "--old",
        &base,
        "--new",
        &head,
        "--manifest",
        &repo.manifest_path(),
        "--format",
        "json",
        "--allow-findings",
    ]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    let skipped = report["skipped"].as_array().unwrap();
    assert_eq!(skipped.len(), 1);
    assert_eq!(skipped[0]["file"], Value::from("src/types.rs"));
    assert_eq!(skipped[0]["line"], Value::from(1));
    assert!(
        skipped[0]["reason"]
            .as_str()
            .unwrap()
            .contains("never closed")
    );
}

#[test]
fn replay_finds_the_last_merged_pull_request_that_touches_saved_types() {
    let repo = Repo::new("replay");
    repo.git(&["checkout", "-b", "feature"]);
    repo.write(
        "src/types.rs",
        r#"#[derive(Serialize, Deserialize)]
pub struct Saved {
    pub version: u32,
    #[serde(default)]
    pub name: String,
}
"#,
    );
    repo.write("src/version.rs", "pub const PROJECT_VERSION: u32 = 2;\n");
    repo.write("tests/feature_fixture.camproj", "{}\n");
    repo.commit_all("feature");
    repo.git(&["checkout", "-"]);
    repo.git(&[
        "merge",
        "--no-ff",
        "feature",
        "-m",
        "Merge pull request #7 from tester/feature",
    ]);
    let output = repo.schema(&[
        "replay",
        "--ref",
        "HEAD",
        "--count",
        "1",
        "--manifest",
        &repo.manifest_path(),
        "--format",
        "json",
    ]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["rows"].as_array().unwrap().len(), 1);
    let row = &report["rows"][0];
    assert_eq!(row["pull_request"], Value::from(7));
    assert_eq!(row["shape_changed"], Value::Bool(true));
    assert_eq!(row["version_changed"], Value::Bool(true));
    assert_eq!(row["fixture_present"], Value::Bool(true));
    assert_eq!(row["missing_bump"], Value::Bool(false));
    assert_eq!(report["findings"].as_array().unwrap().len(), 0);
}

#[test]
fn replay_skips_merges_that_do_not_touch_saved_type_sources() {
    let repo = Repo::new("skip");
    repo.git(&["checkout", "-b", "docs-only"]);
    repo.write("docs/notes.md", "not a saved type\n");
    repo.commit_all("docs only");
    repo.git(&["checkout", "-"]);
    repo.git(&[
        "merge",
        "--no-ff",
        "docs-only",
        "-m",
        "Merge pull request #8 from tester/docs-only",
    ]);
    let output = repo.schema(&[
        "replay",
        "--ref",
        "HEAD",
        "--count",
        "1",
        "--manifest",
        &repo.manifest_path(),
        "--format",
        "json",
    ]);
    assert!(output.status.success());
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["rows"].as_array().unwrap().len(), 0);
    assert_eq!(report["changes_found"], Value::from(0));
}
