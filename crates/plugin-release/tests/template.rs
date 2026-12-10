//! The public plugin repository's files (release/solidcraft-machinability):
//! one repository name and plugin id everywhere, the release workflow keeps
//! its gates (plugin test before publishing, version from the tag, the
//! published release checked), and the repository holds only what the owner
//! allowed (CamCraftLabs#222). Original tests.

use std::fs;
use std::path::{Path, PathBuf};

const PLUGIN_REPO: &str = "mkinney/solidcraft-machinability";
const PLUGIN_ID: &str = "machinability";

fn release_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../release/solidcraft-machinability")
}

fn read(rel: &str) -> String {
    let path = release_dir().join(rel);
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn files(dir: &Path, rel: &str, out: &mut Vec<String>) {
    for item in fs::read_dir(dir.join(rel)).unwrap() {
        let name = item.unwrap().file_name().into_string().unwrap();
        let path = if rel.is_empty() {
            name
        } else {
            format!("{rel}/{name}")
        };
        if dir.join(&path).is_dir() {
            files(dir, &path, out);
        } else {
            out.push(path);
        }
    }
}

#[test]
fn the_repository_holds_only_the_release_files() {
    let mut list = Vec::new();
    files(&release_dir().join("repo"), "", &mut list);
    list.sort();
    // LICENSE is added from this repository's own by make-repo.sh.
    assert_eq!(
        list,
        [
            ".github/workflows/release.yml",
            "CHANGELOG.md",
            "README.md",
            "ci/install-solidcraft-cli.sh",
            "source.toml",
        ]
    );
    let make = read("make-repo.sh");
    assert!(make.contains(r#"cp "$root/LICENSE" "$out/LICENSE""#));
    let license = fs::read_to_string(release_dir().join("../../LICENSE")).unwrap();
    assert!(license.contains("Apache License") && license.contains("Version 2.0"));
}

#[test]
fn one_name_and_id_everywhere() {
    let readme = read("repo/README.md");
    assert!(readme.contains(&format!("paste `{PLUGIN_REPO}`")));
    assert!(readme.contains(&format!("`{PLUGIN_ID}-<version>.zip`")));
    let build = read("build-package.sh");
    assert!(build.contains(&format!(r#""id": "{PLUGIN_ID}""#)));
    assert!(build.contains(&format!(r#""updates": {{"github": "{PLUGIN_REPO}"}}"#)));
    let dry = read("dry_run.py");
    assert!(dry.contains(&format!(r#"PLUGIN_ID = "{PLUGIN_ID}""#)));
    let publish = read("publish.py");
    assert!(publish.contains(&format!(r#"PLUGIN_REPO = "{PLUGIN_REPO}""#)));
    assert!(publish.contains("PLUGIN_ID = dry_run.PLUGIN_ID"));
    // The source repository is this one.
    let source = read("repo/source.toml");
    let this = env!("CARGO_PKG_REPOSITORY").trim_start_matches("https://github.com/");
    assert!(
        source.contains(&format!(r#"repository = "{this}""#)),
        "{source}"
    );
}

#[test]
fn the_workflow_tests_before_it_publishes() {
    let whole = read("repo/.github/workflows/release.yml");
    // The steps, not the header comment that describes them.
    let wf = &whole[whole.find("\njobs:\n").expect("jobs:")..];
    let at = |needle: &str| {
        wf.find(needle)
            .unwrap_or_else(|| panic!("release.yml lost `{needle}`"))
    };
    // Build job: merged source, plugin test with every entry covered, package
    // from the tag, SolidCraft's own check of the zip.
    let merged = at("merge-base --is-ancestor");
    let test = at("solidcraft-cli plugin test \"$RUNNER_TEMP/package\" --require-cases");
    let pack = at("plugin-release package --dir");
    let check = at("solidcraft-cli plugin check");
    assert!(merged < test && test < pack && pack < check);
    // Release job: only on a pushed tag, after the build job, publishes the
    // tested zip as latest and then checks the release as SolidCraft reads it.
    let job = at("\n  release:\n");
    assert!(job > check);
    let rel = &wf[job..];
    assert!(rel.contains("if: github.event_name == 'push'"));
    assert!(rel.contains("needs: build"));
    let create = rel.find("gh release create").unwrap();
    let verify = rel.find("plugin-release check-release").unwrap();
    assert!(create < verify);
    assert!(rel[create..].contains("--latest"));
    assert!(rel.contains("--latest-tag"));
    // Read-only by default; write access only in the release job.
    assert_eq!(whole.matches("contents: write").count(), 1);
    assert!(rel.contains("contents: write"));
    assert!(whole[..whole.find("\njobs:\n").unwrap()].contains("contents: read"));
    // No secret beyond the job's own token.
    assert!(!whole.contains("secrets."));
    // The tag pattern admits only stable version tags.
    assert!(whole.contains(r#""v[0-9]+.[0-9]+.[0-9]+""#));
}

#[test]
fn the_solidcraft_cli_is_pinned_with_its_digest() {
    let script = read("repo/ci/install-solidcraft-cli.sh");
    let version = script
        .lines()
        .find_map(|l| l.strip_prefix("VERSION="))
        .expect("VERSION=");
    assert!(
        plugin_release::version::Version::parse(version).is_ok(),
        "{version}"
    );
    let sha = script
        .lines()
        .find_map(|l| l.strip_prefix("SHA256="))
        .expect("SHA256=");
    assert_eq!(sha.len(), 64);
    assert!(
        sha.bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
    );
    assert!(script.contains("sha256sum -c"));
}

#[test]
fn the_changelog_rules_are_the_tools_rules() {
    let log = read("repo/CHANGELOG.md");
    assert!(log.contains("## [Unreleased]"));
    // No release section yet: a tag now would be refused for want of notes.
    let v = plugin_release::version::Version::parse("1.0.0").unwrap();
    assert!(plugin_release::changelog::notes(&log, v).is_err());
}
