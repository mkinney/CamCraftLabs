//! The stub harness of the record-real-run.sh tests (CamCraftLabs#184): stubs
//! of gh, docker, ssh, cargo, the containers script and record-set.sh, and a
//! temp root to run the script in. No containers, no CamCraft code. Our own
//! test code.
#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::process::Command;

pub const HEAD_A: &str = "68b6326abf5ae7526faa74a79b69ed6d8ec857e2";
pub const HEAD_B: &str = "1111111111111111111111111111111111111111";

/// Every stub appends one line to `$STUB_LOG`. The containers and record
/// stubs add a `suffix` and a `cases` line only when the run sets them.
const GH: &str = r#"#!/bin/sh
echo "gh $*" >> "$STUB_LOG"
eval "v=\${STUB_GH_$3:-}"
printf '%s\n' "$v"
"#;
const DOCKER: &str = r#"#!/bin/sh
echo "docker $*" >> "$STUB_LOG"
[ -n "${STUB_DOCKER_FAIL:-}" ] && exit 1
printf '%s\n' "${STUB_DOCKER_NAMES:-}"
"#;
const SSH: &str = r#"#!/bin/sh
for a; do last=$a; done
echo "ssh $*" >> "$STUB_LOG"
sh -c "$last"
"#;
const CARGO: &str = r#"#!/bin/sh
echo "cargo $* require=${REAL_RUN_REQUIRE_CARDS:-}" >> "$STUB_LOG"
"#;
const CONTAINERS: &str = r#"#!/bin/sh
echo "containers $*" >> "$STUB_LOG"
[ -n "${CLCHECK_SUFFIX:-}" ] && echo "suffix $1 $CLCHECK_SUFFIX" >> "$STUB_LOG"
[ "$1" = up ] && [ -n "${STUB_UP_FAIL:-}" ] && exit 1
exit 0
"#;
const RECORD: &str = r#"#!/bin/sh
echo "record $* host=$RECORD_CLCHECK_HOST" >> "$STUB_LOG"
[ -n "${RECORD_CLCHECK_CASES:-}" ] && echo "cases $RECORD_CLCHECK_CASES" >> "$STUB_LOG"
[ -n "${STUB_RECORD_FAIL:-}" ] && exit 1
eval "g=\${STUB_GH_$5:-}"
head=${STUB_RECORD_HEAD:-${g##* }}
if [ -z "${STUB_NO_CARD:-}" ]; then
  mkdir -p "$4/cards/pr-$5/$head"
  echo '{}' > "$4/cards/pr-$5/$head/card.json"
fi
[ -z "${STUB_NO_REPORT:-}" ] && echo "record: PR $5 cl-check report written (log: x)"
exit 0
"#;

pub struct Run {
    pub root: PathBuf,
}

impl Drop for Run {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

fn write_exe(p: &Path, text: &str) {
    std::fs::create_dir_all(p.parent().expect("parent")).expect("mkdir");
    std::fs::write(p, text).expect("write");
    let st = Command::new("chmod")
        .arg("+x")
        .arg(p)
        .status()
        .expect("chmod");
    assert!(st.success());
}

impl Run {
    pub fn new(tag: &str) -> Run {
        let root = std::env::temp_dir().join(format!(
            "review-tui-real-run-script-{tag}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        for (name, text) in [
            ("bin/gh", GH),
            ("bin/docker", DOCKER),
            ("bin/ssh", SSH),
            ("bin/cargo", CARGO),
            ("containers.sh", CONTAINERS),
            ("record-set.sh", RECORD),
        ] {
            write_exe(&root.join(name), text);
        }
        Run { root }
    }

    /// Runs the script with `args` after the docker host; `env` adds stub
    /// settings. Returns the exit code, the output and the stub log.
    pub fn run(
        &self,
        host: &str,
        prs: &[&str],
        env: &[(&str, &str)],
    ) -> (i32, String, Vec<String>) {
        let script = concat!(env!("CARGO_MANIFEST_DIR"), "/scripts/record-real-run.sh");
        let r = &self.root;
        let path = format!(
            "{}:{}",
            r.join("bin").display(),
            std::env::var("PATH").unwrap_or_default()
        );
        let mut c = Command::new("bash");
        c.arg(script)
            .arg(host)
            .arg(r.join("clone"))
            .arg(r.join("out"))
            .args(prs)
            .env("PATH", path)
            .env("STUB_LOG", r.join("log"))
            .env("REAL_RUN_CONTAINERS", r.join("containers.sh"))
            .env("REAL_RUN_RECORD", r.join("record-set.sh"))
            .env("REAL_RUN_FIXTURES", r.join("fixtures"))
            .env("STUB_GH_6381", format!("OPEN {HEAD_A}"))
            .env("STUB_GH_6184", format!("OPEN {HEAD_B}"))
            .env_remove("REAL_RUN_SUFFIX")
            .env_remove("CLCHECK_SUFFIX")
            .env_remove("RECORD_CLCHECK_CASES");
        for (k, v) in env {
            c.env(k, v);
        }
        let o = c.output().expect("spawn");
        let log = std::fs::read_to_string(r.join("log")).unwrap_or_default();
        (
            o.status.code().unwrap_or(-1),
            String::from_utf8_lossy(&o.stdout).into_owned() + &String::from_utf8_lossy(&o.stderr),
            log.lines().map(str::to_string).collect(),
        )
    }

    pub fn fixture_cards(&self) -> usize {
        std::fs::read_dir(self.root.join("fixtures")).map_or(0, |d| d.count())
    }
}

/// The log lines that start with `prefix`.
pub fn calls<'a>(log: &'a [String], prefix: &str) -> Vec<&'a str> {
    log.iter()
        .filter(|l| l.starts_with(prefix))
        .map(String::as_str)
        .collect()
}
