//! A build script runs again when a file that it read changes (CamCraftLabs#1633): the shared
//! helpers and the plugins' build scripts read only through build-support/inputs.rs, which names
//! each folder and file to cargo, and the real build scripts make `REVIEWED` again when only the
//! catalog of another crate changes. Provenance: our own tests.

use std::path::{Path, PathBuf};
use std::process::Command;

#[path = "../../../build-support/review.rs"]
mod review;

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn entries(dir: &Path) -> Vec<PathBuf> {
    let read = std::fs::read_dir(dir).unwrap_or_else(|e| panic!("{dir:?}: {e}"));
    let mut out: Vec<PathBuf> = read.map(|e| e.expect("entry").path()).collect();
    out.sort();
    out
}

fn text(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{path:?}: {e}"))
}

/// The files of the modules that the build script `script` declares, with or without a `#[path]`.
fn modules(script: &Path) -> Vec<PathBuf> {
    let dir = script.parent().expect("folder");
    let (mut out, mut named) = (Vec::new(), None);
    for line in text(script).lines().map(str::trim) {
        let path = line.strip_prefix("#[path = \"");
        if let Some(path) = path.and_then(|p| p.strip_suffix("\"]")) {
            named = Some(dir.join(path));
        } else if let Some(name) = line.strip_prefix("mod ").and_then(|m| m.strip_suffix(';')) {
            let file = named.take();
            out.push(file.unwrap_or_else(|| dir.join(format!("{name}.rs"))));
        }
    }
    out
}

/// Only inputs.rs opens a folder or a file, so each one that a build script or a module of it reads
/// is registered.
#[test]
fn the_build_scripts_read_only_through_the_shared_helper() {
    let mut scripts = entries(&repo().join("build-support"));
    let mut plugins = 0;
    for krate in entries(&repo().join("crates")) {
        let script = krate.join("build.rs");
        if !script.is_file() {
            continue;
        }
        let plugin = krate.to_string_lossy().ends_with("-plugin");
        if plugin || text(&script).contains("build-support/") {
            plugins += usize::from(plugin);
            scripts.extend(modules(&script));
            scripts.push(script);
        }
    }
    scripts.retain(|p| !p.ends_with("build-support/inputs.rs"));
    assert!(plugins >= 3, "{plugins} plugins with a build script");
    let module = |p: &PathBuf| p.ends_with("mold/build_catalog.rs");
    assert!(scripts.iter().any(module), "no module of a build script");
    for script in scripts {
        for read in ["read_dir", "read_to_string", "fs::read(", "File::open"] {
            assert!(
                !text(&script).contains(read),
                "{script:?}: `{read}`: read with build-support/inputs.rs, which tells cargo"
            );
        }
    }
}

fn copy(from: &Path, to: &Path) {
    if from.is_dir() {
        std::fs::create_dir_all(to).expect("folder");
        for path in entries(from) {
            copy(&path, &to.join(path.file_name().expect("name")));
        }
    } else {
        std::fs::create_dir_all(to.parent().expect("parent")).expect("folder");
        std::fs::write(to, text(from)).expect("copy");
    }
}

/// Writes in each catalog file of `tag` in `locales` whether a native speaker reviewed it.
fn mark(locales: &Path, tag: &str, reviewed: bool) {
    let one = locales.join(format!("{tag}.json"));
    let files = if one.is_file() {
        vec![one]
    } else {
        entries(&locales.join(tag))
    };
    assert!(!files.is_empty(), "{locales:?} {tag}");
    for file in files {
        let plain = text(&file).replace(review::NOT_REVIEWED, review::REVIEWED);
        let new = if reviewed {
            plain
        } else {
            plain.replace(review::REVIEWED, review::NOT_REVIEWED)
        };
        assert_eq!(review::reviewed(&new), Ok(reviewed), "{file:?}");
        std::fs::write(&file, new).expect("write");
    }
}

/// The English texts of the `mold` crate that the build script of the moldability plugin reads.
const SILICONE: &str = "crates/mold/src/catalog/en/silicone_check.rs";

/// A package with the build script of `plugin` as it is, in folders like the repository's, with the
/// German and French catalogs of `catalogs`. Its program prints `REVIEWED`, or the file of the
/// build script that its argument names. `case` keeps the folders of two tests apart.
struct Fixture {
    root: PathBuf,
    plugin: &'static str,
}

impl Fixture {
    fn new(case: &str, plugin: &'static str, catalogs: &[&str]) -> Self {
        let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
            "build-inputs-{case}-{plugin}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        copy(&repo().join("build-support"), &root.join("build-support"));
        for table in ["materials", "processes"] {
            let path = format!("data/mold/{table}.json");
            copy(&repo().join(&path), &root.join(&path));
        }
        copy(&repo().join(SILICONE), &root.join(SILICONE));
        for krate in catalogs {
            for name in ["en.json", "de.json", "fr.json", "de", "fr"] {
                let path = format!("crates/{krate}/locales/{name}");
                if repo().join(&path).exists() {
                    copy(&repo().join(&path), &root.join(&path));
                }
            }
        }
        let here = root.join("crates").join(plugin);
        let script = format!("crates/{plugin}/build.rs");
        copy(&repo().join(&script), &root.join(&script));
        // The lock file of the repository: the versions that this build has already, no network.
        copy(&repo().join("Cargo.lock"), &here.join("Cargo.lock"));
        let manifest = "[package]\nname = \"fixture\"\nversion = \"0.0.0\"\nedition = \"2024\"\n\
                        [workspace]\n[build-dependencies]\nserde_json = \"1\"\n";
        std::fs::write(here.join("Cargo.toml"), manifest).expect("manifest");
        std::fs::create_dir_all(here.join("src")).expect("src");
        let main = "include!(concat!(env!(\"OUT_DIR\"), \"/reviewed.rs\"));\n\
                    fn main() { match std::env::args().nth(1) {\n\
                    None => print!(\"{}\", REVIEWED.join(\" \")),\n\
                    Some(name) => print!(\"{}\", std::fs::read_to_string(\n\
                    format!(\"{}/{name}\", env!(\"OUT_DIR\"))).expect(\"file\")),\n} }\n";
        std::fs::write(here.join("src/main.rs"), main).expect("main");
        Self { root, plugin }
    }

    fn locales(&self, krate: &str) -> PathBuf {
        self.root.join("crates").join(krate).join("locales")
    }

    /// Builds again what cargo finds changed, and gives the languages of `REVIEWED`.
    fn reviewed(&self) -> String {
        self.run(&[])
    }

    /// Builds again what cargo finds changed, and gives the file `name` that the build script wrote.
    fn written(&self, name: &str) -> String {
        self.run(&["--", name])
    }

    fn run(&self, args: &[&str]) -> String {
        let out = Command::new(env!("CARGO"))
            .args(["run", "--quiet", "--offline"])
            .args(args)
            .current_dir(self.root.join("crates").join(self.plugin))
            .env("CARGO_TARGET_DIR", self.root.join("target"))
            .output()
            .expect("cargo");
        let said = String::from_utf8_lossy(&out.stderr);
        assert!(out.status.success(), "{}: {said}", self.plugin);
        String::from_utf8(out.stdout).expect("UTF-8")
    }
}

/// Each catalog alone takes a language out of `REVIEWED` and brings it back, in one target folder.
fn each_catalog_counts(plugin: &'static str, catalogs: &[&str]) {
    let fixture = Fixture::new("catalogs", plugin, catalogs);
    for krate in catalogs {
        mark(&fixture.locales(krate), "de", true);
        mark(&fixture.locales(krate), "fr", false);
    }
    assert_eq!(fixture.reviewed(), "de", "{plugin}: a mixed set");
    for krate in catalogs {
        mark(&fixture.locales(krate), "de", false);
        assert_eq!(fixture.reviewed(), "", "{plugin}: {krate} not reviewed");
        mark(&fixture.locales(krate), "de", true);
        assert_eq!(fixture.reviewed(), "de", "{plugin}: {krate} reviewed");
    }
    let _ = std::fs::remove_dir_all(&fixture.root);
}

/// The case of the review of the pull request: only the catalogs of `machinability` change.
#[test]
fn machinability_builds_again_when_only_one_catalog_changes() {
    each_catalog_counts(
        "machinability-plugin",
        &["machinability-plugin", "machinability"],
    );
}

const MOLDABILITY: [&str; 4] = [
    "moldability-plugin",
    "mold",
    "machinability",
    "machinability-plugin",
];

#[test]
fn moldability_builds_again_when_only_one_catalog_changes() {
    each_catalog_counts("moldability-plugin", &MOLDABILITY);
}

/// The names of the user's own resin and filled mix come from a source file of the `mold` crate
/// (CamCraftLabs#961): a new name there is in the table after the next build.
#[test]
fn moldability_builds_again_when_only_the_silicone_texts_change() {
    let fixture = Fixture::new("silicone", "moldability-plugin", &MOLDABILITY);
    let file = fixture.root.join(SILICONE);
    for id in ["silicone.check.own.resin", "silicone.check.own.filled"] {
        let (old, start) = (text(&file), format!("(\"{id}\", \""));
        assert!(old.contains(&start), "{SILICONE}: {id}");
        let name = format!("Changed {id} ");
        assert!(!fixture.written("row_names.rs").contains(&name), "{id}");
        std::fs::write(&file, old.replace(&start, &format!("{start}{name}"))).expect("write");
        assert!(fixture.written("row_names.rs").contains(&name), "{id}");
    }
    let _ = std::fs::remove_dir_all(&fixture.root);
}
