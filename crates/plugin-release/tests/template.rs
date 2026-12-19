//! The public plugin repositories' files (release/solidcraft-machinability,
//! CamCraftLabs#222, release/solidcraft-moldability, CamCraftLabs#371, and
//! release/solidcraft-make-parametric, CamCraftLabs#742):
//! one repository name and plugin id everywhere, the release workflow keeps
//! its gates (plugin test before publishing, version from the tag, the
//! published release checked), and the repository holds only what the owner
//! allowed. Each test runs on all of them. Original tests.

use std::cell::Cell;
use std::fs;
use std::path::{Path, PathBuf};

/// Each plugin: its release folder, its repository and its id.
const PLUGINS: [(&str, &str, &str); 3] = [
    (
        "solidcraft-machinability",
        "mkinney/solidcraft-machinability",
        "machinability",
    ),
    (
        "solidcraft-moldability",
        "mkinney/solidcraft-moldability",
        "moldability",
    ),
    (
        "solidcraft-make-parametric",
        "mkinney/solidcraft-make-parametric",
        "make-parametric",
    ),
];

thread_local! {
    /// The plugin the helpers below read, set by [`each`].
    static AT: Cell<usize> = const { Cell::new(0) };
}

/// Runs `test` once for each plugin, with its repository and id.
fn each(test: impl Fn(&str, &str)) {
    for (k, (_, repo, id)) in PLUGINS.iter().enumerate() {
        AT.with(|a| a.set(k));
        test(repo, id);
    }
}

fn release_dir() -> PathBuf {
    let dir = PLUGINS[AT.with(Cell::get)].0;
    Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../release/{dir}"))
}

fn read(rel: &str) -> String {
    let path = release_dir().join(rel);
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn read_root(rel: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(rel);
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
    each(|repo, id| {
        let mut list = Vec::new();
        files(&release_dir().join("repo"), "", &mut list);
        // The README's install screenshots (CamCraftLabs#319) may go public too;
        // repo_files.py checks each one (test_readme.py).
        list.retain(|f| !(f.starts_with("docs/install/") && f.ends_with(".png")));
        list.sort();
        // The template holds no LICENSE (make-repo.sh copies ours) and no
        // solidcraft-workshop.json (publish.py makes it, CamCraftLabs#558).
        let mut expected: Vec<&str> = vec![
            ".github/workflows/release.yml",
            "CHANGELOG.md",
            "README.md",
            "ci/install-tools.sh",
            "source.toml",
        ];
        // Machinability also ships README screenshots and issue forms (#222), and
        // its Workshop cover and gallery (#558); repo_files.py allows the same set.
        if id == "machinability" {
            expected.extend_from_slice(&[
                ".github/ISSUE_TEMPLATE/bug.yml",
                ".github/ISSUE_TEMPLATE/config.yml",
                ".github/ISSUE_TEMPLATE/idea.yml",
                "docs/cover.png",
                "docs/images/02-install-from-github.png",
                "docs/images/03-permission-screen.png",
                "docs/images/05-rated-score-and-findings.png",
                "docs/images/06-findings-marked-on-model.png",
                "docs/images/07-apply-fix-result.png",
                "docs/images/08-clean-part-no-problems.png",
                "docs/images/workshop-05-rated-score-and-findings.png",
                "docs/images/workshop-07-apply-fix-result.png",
                "docs/images/workshop-08-clean-part-no-problems.png",
            ]);
        }
        // Make Parametric: the issue forms, the cover and the two headless pictures (#742).
        if id == "make-parametric" {
            expected.extend_from_slice(&[
                ".github/ISSUE_TEMPLATE/bug.yml",
                ".github/ISSUE_TEMPLATE/config.yml",
                ".github/ISSUE_TEMPLATE/idea.yml",
                "docs/cover.png",
                "docs/images/01-plate-as-drawn.png",
                "docs/images/02-plate-after-the-change.png",
            ]);
        }
        // CamCraftLabs#431: the moldability README's screenshots, all or none
        // (they are taken on a desktop, docs/moldability-plugin.md).
        if id == "moldability" && list.iter().any(|f| f.starts_with("docs/images/")) {
            expected.extend_from_slice(&[
                "docs/images/02-install-from-github.png",
                "docs/images/03-permission-screen.png",
                "docs/images/05-checked-count-and-findings.png",
                "docs/images/06-draft-marked-on-model.png",
                "docs/images/07-undercut-marked-on-model.png",
                "docs/images/08-thin-wall-marked-on-model.png",
                "docs/images/09-clean-part-no-problems.png",
            ]);
        }
        // Its Workshop cover, when taken (test_workshop.py: in EXTRAS only if it ships).
        if id == "moldability" && list.iter().any(|f| f == "docs/cover.png") {
            expected.push("docs/cover.png");
        }
        expected.sort();
        assert_eq!(list, expected, "{repo}");
        let make = read("make-repo.sh");
        assert!(make.contains(r#"cp "$root/LICENSE" "$out/LICENSE""#));
        let license = fs::read_to_string(release_dir().join("../../LICENSE")).unwrap();
        assert!(license.contains("Apache License") && license.contains("Version 2.0"));
    });
}

#[test]
fn one_name_and_id_everywhere() {
    each(|repo, id| {
        let readme = read("repo/README.md");
        assert!(readme.contains(&format!("paste `{repo}`")), "{repo}");
        assert!(readme.contains(&format!("`{id}-<version>.zip`")), "{repo}");
        let build = read("build-package.sh");
        assert!(build.contains(&format!(r#""id": "{id}""#)), "{repo}");
        assert!(
            build.contains(&format!(r#""updates": {{"github": "{repo}"}}"#)),
            "{repo}"
        );
        assert!(build.contains(&format!("crates/{id}-plugin")), "{repo}");
        // The plugin crate's manifest names the same id and repository.
        let manifest = read_root(&format!("crates/{id}-plugin/src/manifest.rs"));
        assert!(
            manifest.contains(&format!(r#"ID: &str = "{id}";"#)),
            "{repo}"
        );
        assert!(
            manifest.contains(&format!(r#"UPDATES_REPO: &str = "{repo}";"#)),
            "{repo}"
        );
        // The release workflow builds this plugin.
        let wf = read("repo/.github/workflows/release.yml");
        let dir = release_dir();
        let name = dir.file_name().unwrap().to_str().unwrap();
        assert!(
            wf.contains(&format!("sh src/release/{name}/build-package.sh")),
            "{repo}"
        );
        // publish.py (kept in the machinability folder) releases each plugin by name, from
        // the table of plugins.py; its default is the dry run's id, machinability.
        let table = read_root("release/solidcraft-machinability/plugins.py");
        assert!(
            table.contains(&format!(r#""{id}": ("release/{name}", "{repo}", "{id}","#)),
            "{repo}"
        );
        let publish = read_root("release/solidcraft-machinability/publish.py");
        assert!(publish.contains(
            "REL, PLUGIN_REPO, PLUGIN_ID, DESCRIPTION = plugins.PLUGINS[dry_run.PLUGIN_ID]"
        ));
        let dry = read_root("release/solidcraft-machinability/dry_run.py");
        assert!(dry.contains(r#"PLUGIN_ID = "machinability""#));
        // The source repository is this one.
        let source = read("repo/source.toml");
        let this = env!("CARGO_PKG_REPOSITORY").trim_start_matches("https://github.com/");
        assert!(
            source.contains(&format!(r#"repository = "{this}""#)),
            "{source}"
        );
    });
}

#[test]
fn the_workflow_tests_before_it_publishes() {
    each(|_, _| workflow_tests_before_it_publishes());
}

fn workflow_tests_before_it_publishes() {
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
    each(|_, _| tools_are_pinned_with_their_digests());
    // These two are tested with the same SolidCraft and wasm-tools; make-parametric needs a newer one.
    let pins = |dir: &str| -> Vec<String> {
        read_root(&format!("release/{dir}/repo/ci/install-tools.sh"))
            .lines()
            .filter(|l| l.contains("_VERSION=") || l.contains("_SHA256="))
            .map(String::from)
            .collect()
    };
    assert_eq!(
        pins("solidcraft-machinability"),
        pins("solidcraft-moldability")
    );
}

fn tools_are_pinned_with_their_digests() {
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
    each(|_, _| {
        let log = read("repo/CHANGELOG.md");
        assert!(log.contains("## [Unreleased]"));
        // No release section yet: a tag now would be refused for want of notes.
        for v in ["0.1.0", "1.0.0"] {
            let v = plugin_release::version::Version::parse(v).unwrap();
            assert!(plugin_release::changelog::notes(&log, v).is_err());
        }
    });
}

#[test]
fn the_moldability_readme_has_what_the_issue_asks() {
    // CamCraftLabs#371: install steps, what each check means, limits, and an About section.
    AT.with(|a| a.set(1));
    let readme = read("repo/README.md");
    for heading in [
        "## Install",
        "## Use it",
        "## What each check means",
        "## Limits",
        "## About",
    ] {
        assert!(readme.contains(&format!("\n{heading}\n")), "{heading}");
    }
    assert!(readme.contains("**Preferences > Plugins**"));
    // The button's name in every SolidCraft build the plugin supports except the Mac App
    // Store build (CamCraftLabs#307), and that minimum (CamCraftLabs#431: the words stand
    // beside the screenshots).
    assert!(readme.contains("**Install from URL…**"));
    // The Mac App Store exception carries its source, as the machinability guide's does
    // (CamCraftLabs#307): the moldability guide has no Install section, so the README, the
    // plugin's only install guide, carries the exception (CamCraftLabs#431).
    for source in ["Mac App Store", "2.5.2", "from_addresses()", "0.52.0"] {
        assert!(readme.contains(source), "{source}");
    }
    let manifest = read_root("crates/moldability-plugin/src/manifest.rs");
    let min = manifest
        .split_once("MIN_HOST_VERSION: &str = \"")
        .and_then(|(_, rest)| rest.split('"').next())
        .expect("MIN_HOST_VERSION");
    assert!(
        readme.contains(&format!("You need SolidCraft {min} or later")),
        "{min}"
    );
    // Every rule the injection check fires, and every CAST-* part rule, is explained.
    for rule in mold_part_rules() {
        assert!(readme.contains(&format!("`{rule}`")), "{rule}");
    }
    for name in [
        "github.com/NeoTech/Camcraft",
        "NeoTech",
        "solidcraft.io",
        "Tangency",
        "independent",
        "https://labs.craftydevs.org/moldability/",
    ] {
        assert!(readme.contains(name), "{name}");
    }
    // Make mold (CamCraftLabs#576) makes the simple mold of `mold make` only.
    assert!(readme.contains("**Make\nmold**"));
    assert!(readme.contains("It does not make a mold with slides"));
}

/// The rules the part checks can fire, from the mold crate's sources: the MOLD-* rules of
/// docs/mold.md's table and the CAST-* part rules of `cast::PART_RULES`.
fn mold_part_rules() -> Vec<String> {
    let guide = read_root("docs/mold.md");
    let mut rules: Vec<String> = guide
        .lines()
        .filter_map(|l| l.strip_prefix("| `MOLD-"))
        .filter_map(|l| l.split('`').next())
        .map(|r| format!("MOLD-{r}"))
        .collect();
    let cast = read_root("crates/mold/src/cast.rs");
    let at = cast.find("pub const PART_RULES").expect("PART_RULES");
    let end = at + cast[at..].find("];").expect("end");
    rules.extend(
        cast[at..end]
            .split('"')
            .filter(|s| s.starts_with("CAST-"))
            .map(String::from),
    );
    assert!(rules.len() >= 20, "{rules:?}");
    rules
}
