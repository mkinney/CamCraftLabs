//! What differs for the nc2sc plugin (CamCraftLabs#1166): its code is in mkinney/nc2sc, so its
//! release workflow checks out two repositories. Original tests.

use super::{PLUGINS, read_root};

/// The repository of the plugin's code.
pub const SOURCE: &str = "mkinney/nc2sc";

/// The files of its template besides those of every plugin: the issue forms, and the cover and the
/// three pictures of mkinney/nc2sc#143.
pub const FILES: [&str; 7] = [
    ".github/ISSUE_TEMPLATE/bug.yml",
    ".github/ISSUE_TEMPLATE/config.yml",
    ".github/ISSUE_TEMPLATE/idea.yml",
    "docs/cover.png",
    "docs/images/01-program-as-part.png",
    "docs/images/02-toolpath-by-tool.png",
    "docs/images/03-fault-and-message.png",
];

fn file(rel: &str) -> String {
    read_root(&format!("release/solidcraft-nc2sc/{rel}"))
}

#[test]
fn the_build_script_takes_the_package_of_nc2sc() {
    let build = file("build-package.sh");
    assert!(build.contains(r#"sh "$source/plugin/package.sh" "$out""#));
    assert!(!build.contains("crates/"));
}

#[test]
fn both_source_commits_are_on_main_before_anything_is_built() {
    let wf = file("repo/.github/workflows/release.yml");
    let wf = &wf[wf.find("\njobs:\n").unwrap()..];
    let at = |needle: &str| {
        wf.find(needle)
            .unwrap_or_else(|| panic!("release.yml lost `{needle}`"))
    };
    let order = [
        at(r#"if repo != "mkinney/nc2sc":"#),
        at(
            "          repository: mkinney/nc2sc\n          ref: ${{ steps.source.outputs.commit }}\n          path: src\n",
        ),
        at(
            "          repository: mkinney/CamCraftLabs\n          ref: ${{ steps.source.outputs.labs_commit }}\n          path: labs\n",
        ),
        at(r#"git -C src merge-base --is-ancestor "$COMMIT" origin/main"#),
        at(r#"git -C labs merge-base --is-ancestor "$LABS_COMMIT" origin/main"#),
        at("--manifest-path labs/Cargo.toml -p plugin-release"),
        at("sh labs/release/solidcraft-nc2sc/build-package.sh \"$RUNNER_TEMP/package\" src\n"),
    ];
    assert!(order.windows(2).all(|w| w[0] < w[1]), "{order:?}");
}

#[test]
fn only_nc2sc_names_another_source() {
    for (dir, _, id) in PLUGINS {
        let source = read_root(&format!("release/{dir}/repo/source.toml"));
        let wf = read_root(&format!("release/{dir}/repo/.github/workflows/release.yml"));
        assert_eq!(source.contains(SOURCE), id == "nc2sc", "{dir}");
        assert_eq!(wf.contains(SOURCE), id == "nc2sc", "{dir}");
    }
    let table = read_root("release/solidcraft-machinability/plugins.py");
    assert!(table.contains(r#"SOURCES = {"nc2sc": "mkinney/nc2sc"}"#));
}
