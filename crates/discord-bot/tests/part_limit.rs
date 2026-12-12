//! The time limit of a STEP check (CamCraftLabs#378, audit S5): a reader that hangs is killed
//! with everything that it started, the user gets a normal answer, and the only worker takes the
//! next job. The reader is the shell stand-in tests/slow_reader.sh; the container of the real
//! one is in tests/part_container.rs.
//! One test only: it sets process-wide environment variables before any thread starts.

#![cfg(unix)]

mod common;

use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use common::{hex, part_check, unix_now};
use discord_bot::jobs::{Followup, Jobs, MAX_WAIT, Queue};
use discord_bot::part_check::{PartCheck, Stopped};
use discord_bot::{App, Fetch, PublicKey};
use ed25519_dalek::{Signer, SigningKey};
use serde_json::{Value, json};

/// Long enough for the good part in a debug build on a busy runner.
const LIMIT: Duration = Duration::from_secs(8);

/// A part whose name starts with `hold` makes the reader hang.
struct Parts;

impl Fetch for Parts {
    fn fetch(&self, url: &str, _: usize) -> Result<Vec<u8>, String> {
        Ok(if url.contains("/hold") {
            b"HOLD".to_vec()
        } else {
            b"a part".to_vec()
        })
    }
}

struct Send(Mutex<Sender<String>>);

impl Followup for Send {
    fn edit_original(&self, _: &str, _: &str, body: &Value) -> Result<(), String> {
        let text = body["content"].as_str().unwrap_or_default().to_string();
        let tx = self.0.lock().map_err(|_| "poisoned")?;
        tx.send(text).map_err(|e| e.to_string())
    }
}

fn alive(pid: &str) -> bool {
    Command::new("kill")
        .args(["-0", pid])
        .stderr(Stdio::null())
        .status()
        .expect("kill")
        .success()
}

#[test]
fn a_reader_that_hangs_is_killed_and_the_worker_takes_the_next_job() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let pids =
        Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("slow-{}.pids", std::process::id()));
    let _ = std::fs::remove_file(&pids);
    // SAFETY: this is the only test of this binary and no thread exists yet.
    unsafe {
        std::env::set_var(
            "MACHINABILITY_READER",
            format!("sh {}", dir.join("tests/slow_reader.sh").display()),
        );
        std::env::set_var("SLOW_READER_PIDS", &pids);
    }
    let sk = SigningKey::from_bytes(&[3u8; 32]);
    let key = PublicKey::from_hex(&hex(sk.verifying_key().as_bytes())).expect("key");
    let (tx, rx) = channel();
    let app = App::load(&dir.join("../.."), Some(key), Box::new(Parts))
        .expect("load")
        .with_jobs(Jobs {
            exec: Arc::new(Queue::start(1, 4).expect("queue")),
            followup: Arc::new(Send(Mutex::new(tx))),
            part_check: part_check(LIMIT),
            max_wait: MAX_WAIT,
        });
    let ask = |file: &str| {
        let body = json!({ "type": 2, "guild_id": "g1", "member": { "user": { "id": "u1" } },
            "application_id": "1234567890", "token": "tok-en_1.x",
            "data": { "name": "machinability", "options": [{ "name": "file", "value": "a1" }],
                "resolved": { "attachments": { "a1": {
                    "url": format!("https://cdn.discordapp.com/attachments/1/2/{file}"),
                    "size": 6, "filename": file } } } } })
        .to_string();
        let ts = unix_now();
        let sig = hex(&sk.sign(format!("{ts}{body}").as_bytes()).to_bytes());
        let r = app.handle(
            Some(&sig),
            Some(&ts),
            body.as_bytes(),
            ts.parse().expect("ts"),
        );
        assert!(
            r.status == 200 && r.body.contains("\"type\":5"),
            "{}",
            r.body
        );
    };

    let start = Instant::now();
    ask("hold.step");
    ask("good.step");
    let first = rx
        .recv_timeout(LIMIT * 3)
        .expect("an answer for the killed part");
    assert!(start.elapsed() >= LIMIT, "stopped too early: {first}");
    assert!(
        first.contains("`hold.step`")
            && first.contains("longer than 8 seconds")
            && first.contains("not kept"),
        "{first}"
    );
    let second = rx.recv_timeout(LIMIT * 3).expect("the worker lives on");
    assert!(
        second.contains("`good.step`: score") && second.contains("MACH-THIN-WALL"),
        "{second}"
    );

    // The reader and the process that it started are gone.
    let started = std::fs::read_to_string(&pids).expect("the reader ran");
    let _ = std::fs::remove_file(&pids);
    assert_eq!(started.split_whitespace().count(), 2, "{started}");
    let end = Instant::now() + Duration::from_secs(5);
    while started.split_whitespace().any(alive) {
        assert!(Instant::now() < end, "still running: {started}");
        std::thread::sleep(Duration::from_millis(20));
    }

    // A reader that does not start is a normal answer in one line, not a time limit.
    // SAFETY: the worker waits for a job, and nothing else reads the environment now.
    unsafe { std::env::set_var("MACHINABILITY_READER", "/no-such-folder/reader") };
    let said = part_check(LIMIT)
        .run("a.step", b"x".to_vec())
        .expect("text");
    assert!(
        said.contains("could not analyze `a.step`") && said.contains("not kept"),
        "{said}"
    );
    assert_eq!(said.lines().count(), 1, "{said}");

    // A program that ends without an answer, or that says too much, is a failure, and at once.
    for program in ["false", "yes"] {
        let start = Instant::now();
        let check = PartCheck {
            program: program.into(),
            limit: Duration::from_secs(60),
        };
        let r = check.run("a.step", Vec::new());
        assert!(matches!(r, Err(Stopped::Failed(_))), "{program}: {r:?}");
        assert!(start.elapsed() < Duration::from_secs(30), "{program}");
    }
}
