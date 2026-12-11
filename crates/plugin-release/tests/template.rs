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
            "ci/install-tools.sh",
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
    // Build job: merged source, a tag newer than every release, the pinned
    // tools (wasm-tools for the plugin's package.sh), package from the tag,
    // plugin test on the zip's own files with every entry covered, then
    // SolidCraft's own check of the zip.
    // First of all: the tagged commit is on this repository's main, and the
    // source is always CamCraftLabs, whatever source.toml says
    // (CamCraftLabs#376; release/test_release_guard.py runs these steps).
    let on_main = at("git merge-base --is-ancestor \"$SHA\" refs/remotes/origin/main");
    let source = at("source.toml");
    let source_repo = at("repository: mkinney/CamCraftLabs\n");
    let merged = at("git -C src merge-base --is-ancestor");
    let newer = at("plugin-release newer --tag");
    let tools = at("sh ci/install-tools.sh");
    let build = at("build-package.sh");
    let pack = at("plugin-release package --dir");
    let unzip = at("unzip -q \"dist/zip/$ASSET\" -d \"$shipped\"");
    let test = at("solidcraft-cli plugin test \"$shipped\" --require-cases");
    let check = at("solidcraft-cli plugin check");
    let order = [
        on_main,
        source,
        source_repo,
        merged,
        newer,
        tools,
        build,
        pack,
        unzip,
        test,
        check,
    ];
    assert!(order.windows(2).all(|w| w[0] < w[1]), "{order:?}");
    assert!(!wf.contains("plugin test \"$RUNNER_TEMP/package\""));
    // Release job: only on a pushed tag, after the build job. The tested zip
    // goes to a draft; the draft is checked; only then is it published as the
    // latest release and checked again.
    let job = at("\n  release:\n");
    assert!(job > check);
    let rel = &wf[job..];
    assert!(rel.contains("if: github.event_name == 'push'"));
    assert!(rel.contains("needs: build"));
    assert!(rel.contains("\n    environment: release\n"));
    let at_rel = |needle: &str| {
        rel.find(needle)
            .unwrap_or_else(|| panic!("release job lost `{needle}`"))
    };
    let again = at_rel("plugin-release newer --tag");
    let create = at_rel("gh release create");
    let draft = at_rel("--stage draft");
    let publish = at_rel("gh release edit \"$TAG\" --repo \"$REPO\" --draft=false --latest");
    let published = at_rel("--stage published --latest-tag");
    let steps = [again, create, draft, publish, published];
    assert!(steps.windows(2).all(|w| w[0] < w[1]), "{steps:?}");
    let create_line = &rel[create..create + rel[create..].find("\n            --title").unwrap()];
    assert!(create_line.contains("--draft") && !create_line.contains("--latest"));
    assert_eq!(rel.matches("gh release create").count(), 1);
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
fn the_tools_are_pinned_with_their_digests() {
    let script = read("repo/ci/install-tools.sh");
    let value = |key: &str| {
        script
            .lines()
            .find_map(|l| l.strip_prefix(key))
            .unwrap_or_else(|| panic!("install-tools.sh lost {key}"))
    };
    for tool in ["SOLIDCRAFT", "WASM_TOOLS"] {
        let version = value(&format!("{tool}_VERSION="));
        assert!(
            plugin_release::version::Version::parse(version).is_ok(),
            "{tool}: {version}"
        );
        let sha = value(&format!("{tool}_SHA256="));
        assert_eq!(sha.len(), 64, "{tool}");
        assert!(
            sha.bytes()
                .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()),
            "{tool}"
        );
    }
    assert!(script.contains("sha256sum -c"));
    assert!(script.contains("\nfetch solidcraft-cli \\\n"));
    assert!(script.contains("\nfetch wasm-tools \\\n"));
}

#[test]
fn the_changelog_rules_are_the_tools_rules() {
    let log = read("repo/CHANGELOG.md");
    assert!(log.contains("## [Unreleased]"));
    // No release section yet: a tag now would be refused for want of notes.
    let v = plugin_release::version::Version::parse("1.0.0").unwrap();
    assert!(plugin_release::changelog::notes(&log, v).is_err());
}
