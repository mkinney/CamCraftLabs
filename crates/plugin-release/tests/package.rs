//! Packaging a plugin folder and the command end to end (CamCraftLabs#222).
//! Original tests.

use plugin_release::{package, sha256_hex, zip};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

const REPO: &str = "owner/solidcraft-machinability";

fn scratch() -> PathBuf {
    static N: AtomicUsize = AtomicUsize::new(0);
    let dir = std::env::temp_dir().join(format!(
        "plugin-release-test-{}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::SeqCst)
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn manifest(version: &str) -> String {
    serde_json::json!({
        "id": "machinability", "name": "Machinability", "version": version,
        "min_host_version": "0.60.0", "updates": {"github": REPO},
        "capabilities": ["commands@0.2"],
        "runtime": {"module": "machinability.wasm", "commands": [], "entries": []}
    })
    .to_string()
}

/// A package folder: manifest, component, an icon, a test case and a hidden file.
fn plugin_folder(version: &str) -> PathBuf {
    let dir = scratch().join("package");
    fs::create_dir_all(dir.join("icons")).unwrap();
    fs::create_dir_all(dir.join("tests")).unwrap();
    fs::write(dir.join("plugin.json"), manifest(version)).unwrap();
    fs::write(dir.join("machinability.wasm"), b"\0asm\x0d\0\x01\0").unwrap();
    fs::write(dir.join("icons/rate.svg"), b"<svg/>").unwrap();
    fs::write(dir.join("tests/rate.json"), b"{}").unwrap();
    fs::write(dir.join(".DS_Store"), b"x").unwrap();
    dir
}

#[test]
fn the_zip_holds_the_package_without_tests_or_hidden_files() {
    let dir = plugin_folder("1.2.3");
    let p = package::package(&dir, "v1.2.3", REPO).unwrap();
    assert_eq!(p.asset_name, "machinability-1.2.3.zip");
    assert_eq!(
        p.entries,
        ["plugin.json", "icons/rate.svg", "machinability.wasm"]
    );
    assert_eq!(p.sha256, sha256_hex(&p.zip));
    let back = zip::read(&p.zip).unwrap();
    assert_eq!(back[0].1, manifest("1.2.3").into_bytes());
    // The same folder gives the same bytes.
    assert_eq!(package::package(&dir, "1.2.3", REPO).unwrap().zip, p.zip);
}

#[test]
fn a_tag_that_is_not_the_manifest_version_is_refused() {
    let dir = plugin_folder("1.2.3");
    let e = package::package(&dir, "v1.3.0", REPO).unwrap_err();
    assert!(e.0.contains("1.2.3") && e.0.contains("v1.3.0"), "{e}");
    assert!(package::package(&dir, "v1.2.3", "someone/else").is_err());
}

#[test]
fn a_missing_manifest_or_component_is_refused() {
    let dir = plugin_folder("1.0.0");
    fs::remove_file(dir.join("machinability.wasm")).unwrap();
    let e = package::package(&dir, "v1.0.0", REPO).unwrap_err();
    assert!(e.0.contains("runtime.module"), "{e}");
    fs::remove_file(dir.join("plugin.json")).unwrap();
    assert!(
        package::package(&dir, "v1.0.0", REPO)
            .unwrap_err()
            .0
            .contains("no plugin.json")
    );
}

#[test]
fn the_installer_limits_are_checked_before_upload() {
    let dir = plugin_folder("1.0.0");
    fs::create_dir_all(dir.join("many")).unwrap();
    for i in 0..package::MAX_ENTRIES {
        fs::write(dir.join(format!("many/{i:03}.txt")), b"").unwrap();
    }
    let e = package::package(&dir, "v1.0.0", REPO).unwrap_err();
    assert!(e.0.contains("256"), "{e}");

    let dir = plugin_folder("1.0.0");
    fs::write(dir.join("big.bin"), vec![0u8; package::MAX_FILE + 1]).unwrap();
    let e = package::package(&dir, "v1.0.0", REPO).unwrap_err();
    assert!(e.0.contains("per file"), "{e}");
}

#[cfg(unix)]
#[test]
fn a_link_in_the_package_is_refused() {
    let dir = plugin_folder("1.0.0");
    std::os::unix::fs::symlink(dir.join("plugin.json"), dir.join("link.json")).unwrap();
    let e = package::package(&dir, "v1.0.0", REPO).unwrap_err();
    assert!(e.0.contains("link"), "{e}");
}

fn bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_plugin-release"))
}

fn ok(cmd: &mut Command) -> String {
    let out = cmd.output().unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

#[test]
fn the_command_packages_and_checks_a_release() {
    let dir = plugin_folder("2.0.1");
    let out = dir.parent().unwrap().join("dist");
    let printed = ok(bin()
        .args(["package", "--dir"])
        .arg(&dir)
        .args(["--tag", "v2.0.1", "--repo", REPO, "--out"])
        .arg(&out));
    assert!(
        printed.contains("asset=machinability-2.0.1.zip\n"),
        "{printed}"
    );
    let zip_path = out.join("machinability-2.0.1.zip");
    let sha = sha256_hex(&fs::read(&zip_path).unwrap());
    assert!(printed.contains(&format!("sha256={sha}\n")), "{printed}");

    let release = dir.parent().unwrap().join("release.json");
    let reply = serde_json::json!({
        "tagName": "v2.0.1", "isDraft": false, "isPrerelease": false,
        "assets": [{"name": "machinability-2.0.1.zip", "digest": format!("sha256:{sha}")}]
    });
    fs::write(&release, reply.to_string()).unwrap();
    let check = |latest: &str| {
        bin()
            .args(["check-release", "--release"])
            .arg(&release)
            .arg("--zip")
            .arg(&zip_path)
            .args([
                "--id",
                "machinability",
                "--tag",
                "v2.0.1",
                "--latest-tag",
                latest,
            ])
            .output()
            .unwrap()
    };
    assert!(check("v2.0.1").status.success());
    let bad = check("v1.0.0");
    assert!(!bad.status.success());
    assert!(String::from_utf8_lossy(&bad.stderr).contains("latest"));

    // The same release as a draft, checked before the workflow publishes it.
    let draft = dir.parent().unwrap().join("draft.json");
    let mut reply = reply;
    reply["isDraft"] = serde_json::json!(true);
    fs::write(&draft, reply.to_string()).unwrap();
    let stage = |json: &Path, stage: &str| {
        bin()
            .args(["check-release", "--release"])
            .arg(json)
            .arg("--zip")
            .arg(&zip_path)
            .args(["--id", "machinability", "--tag", "v2.0.1", "--stage", stage])
            .output()
            .unwrap()
    };
    let good = stage(&draft, "draft");
    assert!(good.status.success());
    assert!(String::from_utf8_lossy(&good.stdout).starts_with("ok (draft): "));
    assert!(!stage(&draft, "published").status.success());
    assert!(!stage(&release, "draft").status.success());
    assert!(!stage(&draft, "maybe").status.success());
}

#[test]
fn the_command_refuses_a_tag_that_is_not_newer() {
    let newer = |tag: &str, released: &str| {
        bin()
            .args(["newer", "--tag", tag, "--released", released])
            .output()
            .unwrap()
    };
    assert!(newer("v1.0.0", "").status.success());
    // `gh release list` prints one tag per line; a comma list works too.
    assert!(newer("v1.2.0", "v1.0.0\nv1.1.0\n").status.success());
    assert!(newer("v1.2.0", "v1.0.0,v1.1.0").status.success());
    let out = newer("v1.0.2", "v1.0.0\nv1.1.0\n");
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("not newer"));
    assert!(
        !bin()
            .args(["newer", "--tag", "v1.0.0"])
            .output()
            .unwrap()
            .status
            .success()
    );
}

#[test]
fn the_command_refuses_bad_input_with_a_message() {
    assert_eq!(ok(bin().args(["version", "v3.4.5"])).trim(), "3.4.5");
    for args in [
        vec!["version", "v3.4"],
        vec!["package", "--dir"],
        vec!["package", "--bogus", "x"],
        vec!["nope"],
        vec![],
    ] {
        let out = bin().args(&args).output().unwrap();
        assert!(!out.status.success(), "{args:?}");
        assert!(!out.stderr.is_empty(), "{args:?}");
    }
}

#[test]
fn the_fixture_package_of_the_ci_job_stays_valid() {
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/sample-plugin");
    let p = package::package(&fixture, "v0.1.0", "owner/sample-plugin").unwrap();
    assert_eq!(p.asset_name, "sample-0.1.0.zip");
    assert!(!p.entries.iter().any(|e| e.starts_with("tests/")));
}
