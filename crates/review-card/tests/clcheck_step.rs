//! The optional cl-check step of record-set.sh (CamCraftLabs#181):
//! scripts/clcheck.sh against a stub `cl-check`, then the card over its
//! report. No containers, no CamCraft code.

use std::path::{Path, PathBuf};
use std::process::Command;

use review_card::checks::CheckStatus;

fn scratch(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("review-card-step-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("mkdir");
    d
}

fn write(p: &Path, text: &str) {
    std::fs::create_dir_all(p.parent().expect("parent")).expect("mkdir");
    std::fs::write(p, text).expect("write");
}

const CASES: &str = r#"[tolerance]
gouge = 0.01

[[case]]
name = "3d/a"
nc = "examples/catalog/3d/a/a.nc"
camproj = "examples/catalog/3d/a/a.camproj"

[[case.op]]
name = "Op A"

[[case]]
name = "3d/b"
nc = "examples/catalog/3d/b/b.nc"

[[case.op]]
name = "Op B"
"#;

/// A stub cl-check: records its arguments and the head program it was given,
/// and writes `$STUB_REPORT` (when set) to the --json file.
const STUB: &str = r#"#!/bin/sh
out=$(dirname "$0")
printf '%s\n' "$@" > "$out/args.txt"
cc= json=
while [ $# -gt 0 ]; do
  case $1 in
    --camcraft) cc=$2; shift ;;
    --json) json=$2; shift ;;
  esac
  shift
done
cat "$cc/examples/catalog/3d/a/a.nc" > "$out/seen.nc"
[ -f "$cc/examples/catalog/3d/a/a.camproj" ] && echo camproj >> "$out/seen.nc"
if [ -n "$STUB_REPORT" ]; then
  printf '%s\n' "$STUB_REPORT" > "$json"
  exit 1
fi
exit 2
"#;

struct Step {
    root: PathBuf,
}

impl Step {
    /// Base and head outputs: 3d/a changes, 3d/b does not, 3d/c (no case)
    /// changes.
    fn new(tag: &str) -> Step {
        let root = scratch(tag);
        write(&root.join("cases.toml"), CASES);
        write(&root.join("src/examples/catalog/3d/a/a.camproj"), "{}\n");
        write(&root.join("src/examples/catalog/3d/a/a.nc"), "G0 X0\n");
        for (side, a) in [("base", "G0 X1\n"), ("head", "G0 X2\n")] {
            let d = root.join(side).join("examples/catalog/3d");
            write(&d.join("a/a.nc"), a);
            write(&d.join("b/b.nc"), "G0 Y1\n");
            write(&d.join("c/c.nc"), a);
        }
        let stub = root.join("bin/cl-check");
        write(&stub, STUB);
        Command::new("chmod")
            .args(["+x", stub.to_str().expect("utf8")])
            .status()
            .expect("chmod");
        Step { root }
    }

    fn run(&self, report: &str) -> (i32, String) {
        let script = concat!(env!("CARGO_MANIFEST_DIR"), "/scripts/clcheck.sh");
        let r = &self.root;
        let o = Command::new("bash")
            .arg(script)
            .arg(r.join("cases.toml"))
            .arg(r.join("src"))
            .arg(r.join("base"))
            .arg(r.join("head"))
            .arg("local")
            .arg(r.join("report.json"))
            .env("CLCHECK_BIN", r.join("bin/cl-check"))
            .env("STUB_REPORT", report)
            .env_remove("CLCHECK_SIM")
            .output()
            .expect("spawn");
        (
            o.status.code().unwrap_or(-1),
            String::from_utf8_lossy(&o.stdout).into_owned() + &String::from_utf8_lossy(&o.stderr),
        )
    }

    fn read(&self, name: &str) -> String {
        std::fs::read_to_string(self.root.join(name)).unwrap_or_default()
    }
}

impl Drop for Step {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

const PASS: &str =
    r#"[{"case":"3d/a","nc":{"findings":[]},"cl":{"findings":[]},"sim":null,"errors":[]}]"#;

#[test]
#[cfg_attr(windows, ignore = "needs bash: this tool runs on Linux only")]
fn the_step_checks_only_the_changed_cases_with_the_heads_program() {
    let s = Step::new("changed");
    let (code, log) = s.run(PASS);
    assert_eq!(code, 0, "{log}");
    let args = s.read("bin/args.txt");
    let args: Vec<&str> = args.lines().collect();
    assert_eq!(args[0], "run");
    assert!(args.windows(2).any(|w| w == ["--case", "3d/a"]), "{args:?}");
    assert!(!args.contains(&"3d/b"), "{args:?}");
    assert!(args.contains(&"--no-sim"), "{args:?}");
    assert!(
        args.windows(2).any(|w| w == ["--host", "local"]),
        "{args:?}"
    );
    // The head's posted program, over the head's source catalog.
    assert_eq!(s.read("bin/seen.nc"), "G0 X2\ncamproj\n");
    // A changed 3D program that no case covers is named, not checked.
    assert!(
        log.contains("examples/catalog/3d/c/c.nc changed but no case"),
        "{log}"
    );
    // The card reads the report the step wrote.
    let k = review_card::clcheck::check(&s.read("report.json")).expect("report");
    assert_eq!(k.status, CheckStatus::Pass);
}

#[test]
#[cfg_attr(windows, ignore = "needs bash: this tool runs on Linux only")]
fn no_changed_case_writes_no_report() {
    let s = Step::new("same");
    std::fs::copy(
        s.root.join("base/examples/catalog/3d/a/a.nc"),
        s.root.join("head/examples/catalog/3d/a/a.nc"),
    )
    .expect("copy");
    let (code, log) = s.run(PASS);
    assert_eq!(code, 3, "{log}");
    assert!(!s.root.join("report.json").exists());
    assert!(
        !s.root.join("bin/args.txt").exists(),
        "cl-check must not run"
    );
}

#[test]
#[cfg_attr(windows, ignore = "needs bash: this tool runs on Linux only")]
fn a_cl_check_that_writes_no_report_is_a_failed_step() {
    let s = Step::new("noreport");
    let (code, log) = s.run("");
    assert_eq!(code, 1, "{log}");
    assert!(log.contains("cl-check wrote no report"), "{log}");
    assert!(!s.root.join("report.json").exists());
}

#[test]
#[cfg_attr(windows, ignore = "needs bash: this tool runs on Linux only")]
fn record_set_and_the_step_parse_as_bash() {
    for f in ["record-set.sh", "clcheck.sh"] {
        let p = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("scripts")
            .join(f);
        let st = Command::new("bash")
            .arg("-n")
            .arg(&p)
            .status()
            .expect("bash");
        assert!(st.success(), "{f}");
    }
}
