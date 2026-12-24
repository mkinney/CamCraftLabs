//! A program that the check does not follow is never a clean result: the reader refuses it by its
//! line, and the CLI has an exit status of its own for it. The cases are our own data in the
//! repository, so this runs in CI.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use cl_check::multiaxis::case::{Case, run_with};
use cl_check::multiaxis::check::Kind;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn wall() -> (Case, PathBuf, String) {
    let dir = root().join("crates/camcraft-clcheck/cases");
    let read = |f: &str| std::fs::read_to_string(dir.join(f)).expect("case file");
    let case = Case::parse(&read("case.toml")).expect("case");
    let nc = read("wall.nc");
    (case, dir, nc)
}

/// The blocks of a feed down through the part, put before the retract.
const DIP: &str = "G01 X20. Y-5. Z0. F500.\n";
const RETRACT: &str = "G01 Z20. F500.\n";

fn with(nc: &str, blocks: &str) -> String {
    assert_eq!(nc.matches(RETRACT).count(), 1);
    nc.replacen(RETRACT, &format!("{blocks}{RETRACT}"), 1)
}

#[test]
fn a_block_before_a_gouge_never_hides_it() {
    let (case, dir, nc) = wall();
    let run = |blocks: &str| run_with(&case, &dir, &with(&nc, blocks));
    let gouges = |blocks: &str| {
        let out = run(blocks).expect("read");
        out.findings.iter().any(|f| f.kind == Kind::Gouge)
    };
    assert!(!gouges("") && gouges(DIP));
    for dwell in ["G04 X200.\n", "G04 P500\n"] {
        assert!(gouges(&format!("{dwell}{DIP}")), "{dwell}");
        assert!(!gouges(dwell), "{dwell} is not a move");
    }
    for blk in [
        "G10 L2 P1 X200.",
        "G16",
        "G41 D1",
        "G65 P9000 X1.",
        "G66 P9000",
        "M97 P1",
        "M98 P1",
        "M198 P1",
        "G55",
        "G01 X20. Y2.024 Y-5. F500.",
        "G01 X20. R2.",
    ] {
        let e = run(&format!("{blk}\n{DIP}")).expect_err(blk).to_string();
        assert!(e.starts_with("line 9:"), "{blk}: {e}");
    }
    let e = run_with(&case, &dir, &nc.replace('\n', "\r"));
    assert!(e.expect_err("CR").to_string().contains("carriage return"));
}

#[test]
fn the_three_axis_and_the_lathe_reader_refuse_the_same_blocks() {
    let ops = ["a - B".to_string()];
    for blk in [
        "G10 L2 P1 X200.",
        "G16",
        "G41 D1",
        "G52 X5.",
        "G92 X5.",
        "G65 P9000 X1.",
        "M98 P1",
        "G55",
        "G01 X2. X3. F1.",
        "G01 X2. R1. F1.",
    ] {
        let start = "(OPERATION: a - B - G54)\nG54\nG00 X1. Z1.\n";
        let e = cl_check::lathe::nc::read(&format!("{start}{blk}\n"), true).expect_err(blk);
        assert!(e.starts_with("line 4:"), "lathe {blk}: {e}");
        let start = "(OPERATION: a)\nG54\nG00 X1. Y0. Z1.\n";
        let ops = ["a".to_string()];
        let e = cl_check::nc::read(&format!("{start}{blk}\n"), &ops).expect_err(blk);
        assert!(e.starts_with("line 4:"), "3-axis {blk}: {e}");
    }
    assert!(cl_check::lathe::nc::read("(OPERATION: a - B - G54)\nG20\n", true).is_err());
    let nc = "(OPERATION: a - B)\nG00 X1. Y0. Z1.\nG04 X200.\nG01 X2. F1.\n";
    let moves = cl_check::nc::read(nc, &["a".to_string()]).expect("a dwell is read");
    assert_eq!(moves.len(), 2);
    assert_eq!(moves[1].from, [1.0, 0.0, 1.0]);
    let _ = ops;
    let nc = "(OPERATION: a - B - G54)\nG00 X10. Z1.\nG04 X200.\nG04 U1.\nG01 X8. F1.\n";
    let read = cl_check::lathe::nc::read(nc, true).expect("a dwell is read");
    assert_eq!(read[0].moves.len(), 2);
    assert_eq!(read[0].moves[1].from, Some([5.0, 1.0]));
}

/// Runs the CLI on the case file `toml` of `dir` with the program `nc` in its place.
fn cli(cmd: &str, dir: &Path, toml: &str, nc: &str, text: &str) -> Output {
    let tmp = std::env::temp_dir().join(format!(
        "cl-check-{cmd}-{}-{}",
        std::process::id(),
        text.len()
    ));
    std::fs::create_dir_all(&tmp).expect("folder");
    for f in std::fs::read_dir(dir).expect("case folder").flatten() {
        if f.path().is_file() {
            std::fs::copy(f.path(), tmp.join(f.file_name())).expect("copy");
        }
    }
    std::fs::write(tmp.join(nc), text).expect("program");
    let out = Command::new(env!("CARGO_BIN_EXE_cl-check"))
        .args([cmd, "--case"])
        .arg(tmp.join(toml))
        .output()
        .expect("run");
    std::fs::remove_dir_all(&tmp).expect("clean up");
    out
}

#[test]
fn the_exit_status_tells_a_program_that_was_not_checked() {
    let (_, dir, nc) = wall();
    let run = |text: &str| cli("multiaxis", &dir, "case.toml", "wall.nc", text);
    assert_eq!(run(&nc).status.code(), Some(0));
    assert_eq!(run(&with(&nc, DIP)).status.code(), Some(1));
    for text in [
        String::new(),
        "%\n(empty)\n%\n".into(),
        with(&nc, "M98 P1\n"),
    ] {
        let out = run(&text);
        assert_eq!(out.status.code(), Some(3), "{text}");
        let said = String::from_utf8_lossy(&out.stdout).to_string();
        assert!(said.contains("NOT CHECKED"), "{said}");
    }
    let dir = root().join("pilot/clcheck/lathe");
    let nc = std::fs::read_to_string(dir.join("stub.nc")).expect("program");
    let run = |text: &str| cli("lathe", &dir, "stub.toml", "stub.nc", text);
    assert_eq!(run(&nc).status.code(), Some(0));
    let deep = nc.replace("G01 X16. Z39. F0.1", "G01 X15. Z39. F0.1");
    assert_eq!(run(&deep).status.code(), Some(1));
    let call = nc.replace("G97 S1500 M03", "M98 P1");
    assert_eq!(run(&call).status.code(), Some(3));
}
