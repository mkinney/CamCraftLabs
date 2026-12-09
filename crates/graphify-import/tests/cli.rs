//! Command-line tests on invented inputs: a wrong option is an error with a message,
//! as an unknown option already is.

use std::path::Path;
use std::process::Command;

fn run(args: &[&str]) -> (bool, String, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_graphify-import"))
        .args(args)
        .output()
        .expect("the binary runs");
    (
        o.status.success(),
        String::from_utf8_lossy(&o.stdout).into_owned(),
        String::from_utf8_lossy(&o.stderr).into_owned(),
    )
}

#[test]
fn kb_refuses_the_options_that_do_not_apply_to_it() {
    let (ok, _, err) = run(&["kb", "--graph", "g", "--kb", "k", "--facts", "f"]);
    assert!(!ok);
    assert!(err.contains("kb does not take --facts"));
    let (ok, _, err) = run(&["kb", "--graph", "g", "--kb", "k", "--control", "c"]);
    assert!(!ok);
    assert!(err.contains("kb does not take --control"));
}

#[test]
fn the_linker_commands_refuse_kb() {
    for cmd in ["link", "emits", "touches"] {
        let (ok, _, err) = run(&[cmd, "--graph", "g", "--kb", "k", "--facts", "f"]);
        assert!(!ok, "{cmd} must refuse --kb");
        assert!(err.contains(&format!("{cmd} does not take --kb")));
    }
}

#[test]
fn kb_still_runs_with_its_own_options() {
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let kb_dir = fixtures.join("kb");
    let graph = fixtures.to_str().expect("utf-8 path");
    let kb = kb_dir.to_str().expect("utf-8 path");
    let (ok, out, _) = run(&["kb", "--graph", graph, "--kb", kb]);
    assert!(ok);
    assert!(out.contains("sub/deep.txt"));
}
