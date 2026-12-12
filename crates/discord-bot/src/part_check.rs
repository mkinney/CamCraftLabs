//! Runs the STEP check of `/machinability` in a process of its own with a hard time limit
//! (CamCraftLabs#378). A hostile part can hold the reader or the analysis after it, and a
//! thread cannot be stopped from outside; a process can. The process is this program again
//! (`discord-bot check-part <name>`: the STEP text on stdin, the answer on stdout). At the
//! limit the process and everything that it started are killed, and the reader's container is
//! removed by name: killing `docker run` alone leaves the container running. Our own code
//! over the standard library and the public `docker` command line.

use std::io::{self, Read, Write};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use machinability::reader;

use crate::cmd_machinability;

/// The subcommand of this program that checks one part.
pub const SUBCOMMAND: &str = "check-part";
/// Time for one part: the reader and the analysis together.
pub const LIMIT: Duration = Duration::from_secs(120);
/// Time for `docker rm -f`, so that a stuck Docker cannot hold the worker either.
const REMOVE_LIMIT: Duration = Duration::from_secs(15);
/// Largest answer read from the process; Discord shows 2000 characters.
const MAX_ANSWER: u64 = 64 * 1024;
/// How often a process that closed its output is asked whether it has ended.
const POLL: Duration = Duration::from_millis(10);

/// The program that checks a part, and the time that it gets.
#[derive(Debug, Clone)]
pub struct PartCheck {
    pub program: PathBuf,
    pub limit: Duration,
}

/// Why there is no answer.
#[derive(Debug, PartialEq)]
pub enum Stopped {
    /// It ran longer than the limit and was killed.
    Time,
    /// It did not start, or it ended without an answer.
    Failed(String),
}

impl PartCheck {
    /// This program, with the normal limit.
    pub fn this_program() -> Result<Self, String> {
        Ok(Self {
            program: std::env::current_exe()
                .map_err(|e| format!("cannot find this program: {e}"))?,
            limit: LIMIT,
        })
    }

    /// The answer for the STEP bytes of a part, or why there is none. It returns within the
    /// limit plus the time to remove the container.
    pub fn run(&self, name: &str, step: Vec<u8>) -> Result<String, Stopped> {
        let container = container_name();
        let mut cmd = Command::new(&self.program);
        cmd.arg(SUBCOMMAND)
            .arg(name)
            .env(reader::CONTAINER_ENV, &container);
        let result = run_limited(&mut cmd, step, self.limit);
        if result.is_err() && reader::uses_container() {
            let mut rm = Command::new("docker");
            rm.args(["rm", "-f", &container]);
            // Docker's own message goes to the log. "No such container" is the normal one here:
            // the reader had ended, or had not started yet.
            if let Err(e) = run_limited(&mut rm, Vec::new(), REMOVE_LIMIT) {
                eprintln!("discord-bot: removing the STEP reader container {container}: {e:?}");
            }
        }
        result
    }
}

/// A container name that no other job has: process id, time and a counter.
fn container_name() -> String {
    static SEQ: AtomicU64 = AtomicU64::new(0);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let n = SEQ.fetch_add(1, Ordering::Relaxed);
    format!("labs-bot-step-{}-{nanos}-{n}", std::process::id())
}

/// Runs `cmd` with `input` on stdin and gives its stdout. After `limit` the process and its
/// children are killed. Its stderr goes to the log of the bot.
fn run_limited(cmd: &mut Command, input: Vec<u8>, limit: Duration) -> Result<String, Stopped> {
    let deadline = Instant::now() + limit;
    cmd.stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit());
    // A process group of its own, so that the kill reaches the reader that it started.
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(cmd, 0);
    let mut child = cmd
        .spawn()
        .map_err(|e| Stopped::Failed(format!("cannot start: {e}")))?;
    let result = finish(&mut child, input, deadline);
    if result.is_err() {
        kill(&mut child);
    }
    result
}

fn finish(child: &mut Child, input: Vec<u8>, deadline: Instant) -> Result<String, Stopped> {
    let failed = |e: String| Stopped::Failed(e);
    let (Some(mut stdin), Some(stdout)) = (child.stdin.take(), child.stdout.take()) else {
        return Err(failed("no pipe to the process".into()));
    };
    // The threads are not joined: a pipe that a stray process holds open must not hold the
    // worker. They end when the pipe closes.
    std::thread::spawn(move || {
        // A process that ends early does not read the rest; its exit status says why.
        let _ = stdin.write_all(&input);
    });
    let (tx, rx) = channel::<io::Result<Vec<u8>>>();
    std::thread::spawn(move || {
        let mut out = Vec::new();
        let read = stdout.take(MAX_ANSWER + 1).read_to_end(&mut out);
        let _ = tx.send(read.map(|_| out));
    });
    let out = receive(&rx, deadline)?;
    if out.len() as u64 > MAX_ANSWER {
        return Err(failed("the answer is too long".into()));
    }
    // The process has closed its output; it gets the rest of the time to end.
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if Instant::now() >= deadline => return Err(Stopped::Time),
            Ok(None) => std::thread::sleep(POLL),
            Err(e) => return Err(failed(e.to_string())),
        }
    };
    if !status.success() {
        return Err(failed(format!("it ended with {status}")));
    }
    String::from_utf8(out).map_err(|e| failed(e.to_string()))
}

fn receive(rx: &Receiver<io::Result<Vec<u8>>>, deadline: Instant) -> Result<Vec<u8>, Stopped> {
    match rx.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
        Ok(read) => read.map_err(|e| Stopped::Failed(e.to_string())),
        Err(RecvTimeoutError::Timeout) => Err(Stopped::Time),
        Err(RecvTimeoutError::Disconnected) => Err(Stopped::Failed("no output".into())),
    }
}

/// Kills the process group of `child`, then `child`, and collects it. A child that has ended
/// and is collected already is left alone: its number may belong to another process by now.
fn kill(child: &mut Child) {
    if matches!(child.try_wait(), Ok(Some(_))) {
        return;
    }
    // The standard library signals one process only; `kill` takes a negative number for a group.
    #[cfg(unix)]
    let _ = Command::new("kill")
        .args(["-s", "KILL", "--", &format!("-{}", child.id())])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
    let _ = child.kill();
    let _ = child.wait();
}

/// `discord-bot check-part <name>`: reads a STEP file from stdin and prints the answer.
pub fn check_stdin(name: &str) -> Result<(), String> {
    let mut step = Vec::new();
    io::stdin()
        .lock()
        .take(cmd_machinability::MAX_BYTES as u64 + 1)
        .read_to_end(&mut step)
        .map_err(|e| format!("cannot read the part: {e}"))?;
    if step.len() > cmd_machinability::MAX_BYTES {
        return Err("the part is too large".into());
    }
    io::stdout()
        .write_all(cmd_machinability::answer(name, &step).as_bytes())
        .map_err(|e| format!("cannot write the answer: {e}"))
}
