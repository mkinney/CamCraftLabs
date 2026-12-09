#![allow(dead_code)] // each test file uses part of these helpers

//! Fixture git repositories for the patch-id-check tests. git is run here as
//! an external program to build the fixtures and to cross-check the
//! fingerprints; the tool itself only reads. Each fixture is a throwaway
//! directory with a hermetic git config.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

static COUNTER: AtomicUsize = AtomicUsize::new(0);

/// A throwaway git repository, removed when the test ends.
pub struct Fixture {
    pub dir: PathBuf,
}

impl Fixture {
    /// A fresh repository on branch `main`, with a hermetic git config.
    pub fn new(tag: &str) -> Fixture {
        let n = COUNTER.fetch_add(1, Ordering::SeqCst);
        let dir =
            std::env::temp_dir().join(format!("patch-id-check-{tag}-{}-{n}", std::process::id()));
        std::fs::create_dir_all(&dir).ok();
        let f = Fixture { dir: dir.clone() };
        f.git(&["init", "-q", "-b", "main"]);
        f.git_cfg(&["config", "user.name", "t"]);
        f.git_cfg(&["config", "user.email", "t@t"]);
        f.git_cfg(&["config", "commit.gpgsign", "false"]);
        f
    }

    /// The hermetic environment every git call in this file runs with.
    pub fn env(cmd: &mut Command) -> &mut Command {
        cmd.env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_SYSTEM", "/dev/null")
    }

    /// `git -C <fixture> <args>`; panics on failure (a test may panic).
    pub fn git(&self, args: &[&str]) -> String {
        let mut cmd = Command::new("git");
        cmd.arg("-C").arg(&self.dir).args(args);
        Self::env(&mut cmd);
        let out = cmd.output().expect("git runs");
        assert!(
            out.status.success(),
            "git {args:?} failed: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8_lossy(&out.stdout).into_owned()
    }

    /// `git -C <fixture> <args>` with the config written into the fixture.
    fn git_cfg(&self, args: &[&str]) {
        self.git(args);
    }

    /// Writes a text file into the repository.
    pub fn write(&self, name: &str, content: &str) {
        std::fs::write(self.dir.join(name), content).expect("write the file");
    }

    /// Writes bytes into the repository.
    pub fn write_bytes(&self, name: &str, bytes: &[u8]) {
        std::fs::write(self.dir.join(name), bytes).expect("write the file");
    }

    /// Commits everything and returns the new head's sha.
    pub fn commit(&self, msg: &str) -> String {
        self.git(&["add", "-A"]);
        self.git(&["commit", "-q", "-m", msg]);
        self.head()
    }

    /// The current head's sha.
    pub fn head(&self) -> String {
        self.git(&["rev-parse", "HEAD"]).trim().to_string()
    }

    /// Creates and checks out a branch.
    pub fn branch(&self, name: &str) {
        self.git(&["checkout", "-q", "-b", name]);
    }

    /// Checks out a branch or tag.
    pub fn checkout(&self, name: &str) {
        self.git(&["checkout", "-q", name]);
    }

    /// Rebases the current branch onto `onto`.
    pub fn rebase(&self, onto: &str) {
        self.git(&["rebase", onto]);
    }

    /// Stages everything and amends the head commit.
    pub fn amend(&self, msg: &str) -> String {
        self.git(&["add", "-A"]);
        self.git(&["commit", "-q", "--amend", "-m", msg]);
        self.head()
    }

    /// The oracle patch-id of one commit: git's own diff piped into git's own
    /// patch-id, with the same pinned settings the tool uses.
    pub fn oracle_patch_id(&self, commit: &str) -> String {
        let diff = self.git(&[
            "diff",
            "--no-color",
            "--no-ext-diff",
            "--no-textconv",
            "--find-renames",
            "--binary",
            "--unified=3",
            "--src-prefix=a/",
            "--dst-prefix=b/",
            &format!("{commit}^"),
            commit,
        ]);
        let mut cmd = Command::new("git");
        cmd.arg("-C")
            .arg(&self.dir)
            .args(["patch-id", "--stable"])
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped());
        Self::env(&mut cmd);
        let mut child = cmd.spawn().expect("git patch-id runs");
        use std::io::Write;
        child
            .stdin
            .as_mut()
            .expect("stdin")
            .write_all(diff.as_bytes())
            .expect("write the patch");
        let out = child.wait_with_output().expect("git patch-id finishes");
        assert!(out.status.success(), "git patch-id failed");
        let text = String::from_utf8_lossy(&out.stdout).into_owned();
        text.lines()
            .next()
            .and_then(|l| l.split_whitespace().next())
            .expect("one patch-id line")
            .to_string()
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.dir).ok();
    }
}

/// The git config environment for a direct `git` call in a test.
pub fn hermetic(cmd: &mut Command) -> &mut Command {
    Fixture::env(cmd)
}

/// Runs git in `dir` and returns stdout, panicking on failure.
pub fn git_in(dir: &Path, args: &[&str]) -> String {
    let mut cmd = Command::new("git");
    cmd.arg("-C").arg(dir).args(args);
    hermetic(&mut cmd);
    let out = cmd.output().expect("git runs");
    assert!(
        out.status.success(),
        "git {args:?} failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).into_owned()
}

/// Runs the patch-id-check binary with the hermetic git environment; returns
/// the exit code, stdout and stderr.
pub fn run_bin(args: &[&str]) -> (i32, String, String) {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_patch-id-check"));
    cmd.args(args);
    hermetic(&mut cmd);
    let out = cmd.output().expect("the binary runs");
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

/// A scene with two heads of one PR and the base branch commit.
pub struct Scene {
    pub fx: Fixture,
    pub old: String,
    pub new: String,
    pub base: String,
}

/// main -> m1; pr -> c1, c2 (old); main -> m2; pr rebased onto main (new).
pub fn rebase_scene() -> Scene {
    let fx = Fixture::new("rebase");
    fx.write("base.txt", "a\n");
    fx.commit("m1");
    fx.branch("pr");
    fx.write("x.txt", "x\n");
    fx.commit("c1");
    fx.write("y.txt", "y\n");
    fx.commit("c2");
    let old = fx.head();
    fx.checkout("main");
    fx.write("z.txt", "z\n");
    fx.commit("m2");
    let base = fx.head();
    fx.checkout("pr");
    fx.rebase("main");
    let new = fx.head();
    Scene { fx, old, new, base }
}
