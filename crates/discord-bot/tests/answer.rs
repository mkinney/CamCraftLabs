//! The `answer` mode of the gateway hand-off (CamCraftLabs#167): every registered command
//! gives the same reply through `answer` as through the HTTP path, the file refusals are the
//! same, a bad input gives a plain error, and a file that could hold the reader is refused
//! without a hang. The commands are the ones of the rehearsal plan
//! (`discord_bot::rehearse_plan::plan`), so the test covers exactly the registered set. The
//! HTTP side runs in this process with a throwaway signing key; the command line itself is in
//! `answer_cli.rs`. Nothing is deployed.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex};

use discord_bot::jobs::{Followup, Inline, Jobs, MAX_WAIT};
use discord_bot::part_check::{LIMIT, PartCheck};
use discord_bot::rehearse_plan::{PROGRAM, PROJECT, plan, refusals};
use discord_bot::{App, Fetch, PublicKey};
use ed25519_dalek::{Signer, SigningKey};
use serde_json::{Value, json};

const NOW: u64 = 1_700_000_000;

fn signing() -> SigningKey {
    SigningKey::from_bytes(&[11u8; 32])
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn key() -> PublicKey {
    PublicKey::from_hex(&hex(signing().verifying_key().as_bytes())).expect("key")
}

/// Serves the fixture bytes of each command to the HTTP path.
struct Fixtures(Vec<(&'static str, Vec<u8>)>);

impl Fetch for Fixtures {
    fn fetch(&self, url: &str, _: usize) -> Result<Vec<u8>, String> {
        self.0
            .iter()
            .find(|(name, _)| url.ends_with(name))
            .map(|(_, b)| b.clone())
            .ok_or_else(|| "no fixture for the URL".to_string())
    }
}

/// Keeps the follow-up of a heavy job, so that its result can be compared with the reply of
/// the `answer` mode.
struct Record(Arc<Mutex<Vec<Value>>>);

impl Followup for Record {
    fn edit_original(&self, _: &str, _: &str, body: &Value) -> Result<(), String> {
        let mut got = self.0.lock().map_err(|_| "poisoned".to_string())?;
        got.push(body.clone());
        Ok(())
    }
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn part() -> Vec<u8> {
    std::fs::read(root().join("data/machinability/parts/thin_wall.step")).expect("part")
}

/// The app of both routes: the HTTP path with the queue of [`Inline`] (the job runs at once,
/// so the tests are deterministic), the `answer` mode with a STEP check of its own.
fn app(sent: &Arc<Mutex<Vec<Value>>>, step: PartCheck) -> App {
    let fixtures = Fixtures(vec![
        ("prog.nc", PROGRAM.as_bytes().to_vec()),
        ("thin_wall.step", part()),
        ("job.camproj", PROJECT.as_bytes().to_vec()),
    ]);
    App::load(&root(), Some(key()), Box::new(fixtures))
        .expect("load")
        .with_jobs(Jobs {
            exec: Arc::new(Inline),
            followup: Arc::new(Record(sent.clone())),
            part_check: step.clone(),
            max_wait: MAX_WAIT,
        })
        .with_part_check(step)
}

/// A STEP check whose program is missing: both routes answer the same failed check, and the
/// success of a real part is in `answer_cli.rs`.
fn missing_check() -> PartCheck {
    PartCheck {
        program: "/no-such-folder/discord-bot".into(),
        limit: LIMIT,
    }
}

/// The reply of the HTTP path for one interaction.
fn over_http(app: &App, v: &Value) -> Value {
    let body = v.to_string();
    let ts = NOW.to_string();
    let sig = hex(&signing().sign(format!("{ts}{body}").as_bytes()).to_bytes());
    let r = app.handle(Some(&sig), Some(&ts), body.as_bytes(), NOW);
    assert_eq!(r.status, 200, "{}", r.body);
    serde_json::from_str(&r.body).expect("json")
}

/// One scratch folder of this test, for the local files of the `answer` mode.
struct Scratch(PathBuf);

impl Scratch {
    fn new(tag: &str) -> Self {
        let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("answer-{tag}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("scratch");
        Self(dir)
    }
    fn file(&self, name: &str, bytes: &[u8]) -> PathBuf {
        let p = self.0.join(name);
        std::fs::write(&p, bytes).expect("write");
        p
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The bytes of one fixture file, by its name.
fn fixture_bytes(filename: &str) -> Vec<u8> {
    match filename {
        "prog.nc" => PROGRAM.as_bytes().to_vec(),
        "job.camproj" => PROJECT.as_bytes().to_vec(),
        "thin_wall.step" => part(),
        other => panic!("no fixture for `{other}`"),
    }
}

/// The input of the `answer` mode for one step of the plan: the same member, command and
/// options, and the file option names a local file that holds the step's bytes.
fn answer_input(step: &Value, dir: &Path) -> Value {
    let data = &step["data"];
    let mut opts: Vec<Value> = data["options"].as_array().cloned().unwrap_or_default();
    for o in opts.iter_mut() {
        if o["name"] == "file" {
            let id = o["value"]
                .as_str()
                .expect("the file option names an attachment");
            let filename = data["resolved"]["attachments"][id]["filename"]
                .as_str()
                .expect("the attachment has a name");
            let path = dir.join(filename);
            std::fs::write(&path, fixture_bytes(filename)).expect("write");
            *o = json!({ "name": "file", "path": path.to_string_lossy() });
        }
    }
    json!({ "type": 2,
            "member": step["member"].clone(),
            "data": { "name": data["name"].clone(), "options": Value::Array(opts) } })
}

/// The input of the `answer` mode for one command that is not a step of the plan.
fn answer_of(n: u32, name: &str, options: Value, file: Option<&Path>) -> Value {
    let mut opts = options;
    if let Some(path) = file {
        let mut list = opts.as_array().cloned().unwrap_or_default();
        list.insert(0, json!({ "name": "file", "path": path.to_string_lossy() }));
        opts = Value::Array(list);
    }
    json!({ "type": 2, "member": { "user": { "id": format!("{}", 200 + n) } },
            "data": { "name": name, "options": opts } })
}

fn opts(pairs: &[(&str, Value)]) -> Value {
    Value::Array(
        pairs
            .iter()
            .map(|(k, v)| json!({ "name": k, "value": v }))
            .collect(),
    )
}

/// Every registered command, one after another: the reply of the `answer` mode is the reply
/// of the HTTP path (for the heavy ones, the result the follow-up would send).
#[test]
fn every_command_answers_the_same_as_over_http() {
    let scratch = Scratch::new("same");
    let sent: Arc<Mutex<Vec<Value>>> = Arc::default();
    let app = app(&sent, missing_check());
    for step in plan(part().len()) {
        let name = step.body["data"]["name"].as_str().expect("name");
        let http = over_http(&app, &step.body);
        let answer = app
            .answer(
                &answer_input(&step.body, &scratch.0)
                    .to_string()
                    .into_bytes(),
            )
            .unwrap_or_else(|e| panic!("{name}: {e}"));
        if http["type"] == 5 {
            // Heavy: the HTTP route answers "working" and the result comes as an edit.
            let edits = sent.lock().expect("lock");
            let edit = edits
                .last()
                .unwrap_or_else(|| panic!("{name}: no follow-up"));
            assert_eq!(
                answer["data"]["content"], edit["content"],
                "{name}: the answers differ"
            );
            assert_eq!(answer["data"]["allowed_mentions"], edit["allowed_mentions"]);
            assert_eq!(answer["type"], 4, "{name}");
            assert_eq!(answer["data"]["flags"], 64, "{name}");
        } else {
            assert_eq!(answer, http, "{name}: the replies differ");
        }
    }
    assert!(
        sent.lock().expect("lock").len() >= 2,
        "the heavy commands ran on both routes"
    );
}

/// The refusals of a file are the same on both routes (the wrong kind and the too-large file;
/// the "other host" refusal is of the HTTP route alone: the `answer` mode fetches nothing).
#[test]
fn the_file_refusals_are_the_same_as_over_http() {
    let scratch = Scratch::new("refusals");
    let sent: Arc<Mutex<Vec<Value>>> = Arc::default();
    let app = app(&sent, missing_check());
    let refusals = refusals();

    let (what_other, body_other) = &refusals[0];
    let other = over_http(&app, body_other);
    assert!(
        other["data"]["content"]
            .as_str()
            .is_some_and(|t| t.contains("Discord itself hosts")),
        "{what_other}: {other}"
    );

    let (what_big, body_big) = &refusals[1];
    let big_http = over_http(&app, body_big);
    let big = scratch.file("big.nc", &vec![b'x'; discord_bot::MAX_BYTES + 1]);
    let haas = opts(&[("control", json!("haas-ngc-mill"))]);
    let big_answer = app
        .answer(
            &answer_of(0, "nclint", haas, Some(&big))
                .to_string()
                .into_bytes(),
        )
        .expect("answer");
    assert_eq!(big_answer, big_http, "{what_big}");
    assert!(
        big_answer["data"]["content"]
            .as_str()
            .is_some_and(|t| t.starts_with("The file is too large:")),
        "{big_answer}"
    );

    let (what_kind, body_kind) = &refusals[2];
    let kind_http = over_http(&app, body_kind);
    let txt = scratch.file("a.txt", b"hello");
    let kind_answer = app
        .answer(
            &answer_of(1, "audit", json!([]), Some(&txt))
                .to_string()
                .into_bytes(),
        )
        .expect("answer");
    assert_eq!(kind_answer, kind_http, "{what_kind}");
    assert!(
        kind_answer["data"]["content"]
            .as_str()
            .is_some_and(|t| t.contains(".camproj")),
        "{kind_answer}"
    );
}

/// A bad input is a plain error, never a hang and never a half answer.
#[test]
fn a_bad_input_is_a_plain_error() {
    let sent: Arc<Mutex<Vec<Value>>> = Arc::default();
    let app = app(&sent, missing_check());
    let bad = [
        "not json",
        "[]",
        "{}",
        r#"{"type":1}"#,
        r#"{"type":2}"#,
        r#"{"type":2,"data":{}}"#,
        r#"{"type":2,"data":{"name":""}}"#,
        r#"{"type":2,"data":{"name":"nclint","options":5}}"#,
        r#"{"type":2,"data":{"name":"nclint","options":[{"name":"file","value":"a1"}]}}"#,
        r#"{"type":2,"data":{"name":"nclint","options":[{"name":"file","path":5}]}}"#,
        r#"{"type":2,"data":{"name":"nclint","options":[{"name":"control","value":"haas-ngc-mill","path":"/tmp/x"}]}}"#,
    ];
    for text in bad {
        let err = app.answer(text.as_bytes()).unwrap_err();
        assert!(!err.is_empty(), "{text}");
    }
    // An unknown command is a reply, as on the HTTP path.
    let unknown = app
        .answer(
            &answer_of(2, "nosuchcommand", json!([]), None)
                .to_string()
                .into_bytes(),
        )
        .expect("answer");
    assert_eq!(
        unknown["data"]["content"],
        json!("I do not know the command `/nosuchcommand`.")
    );
    // An app without a key refuses every HTTP request.
    let no_key = App::load(&root(), None, Box::new(Fixtures(vec![]))).expect("load");
    let r = no_key.handle(Some(&"00".repeat(64)), Some(&NOW.to_string()), b"{}", NOW);
    assert_eq!(r.status, 401);
}

/// A file that could hold the reader is refused without a hang: a directory, a file that is
/// not there, and a pipe (a pipe blocks a reader that opens it).
#[test]
fn a_file_that_could_hold_is_refused_without_a_hang() {
    let scratch = Scratch::new("hold");
    let dir = scratch.0.join("adir");
    std::fs::create_dir_all(&dir).expect("dir");
    let sent: Arc<Mutex<Vec<Value>>> = Arc::default();
    let app = app(&sent, missing_check());
    let haas = opts(&[("control", json!("haas-ngc-mill"))]);

    for (n, path) in [
        (0u32, dir.clone()),
        (1, PathBuf::from("/no-such-folder/prog.nc")),
    ] {
        let r = app
            .answer(
                &answer_of(n, "nclint", haas.clone(), Some(&path))
                    .to_string()
                    .into_bytes(),
            )
            .expect("answer");
        assert!(
            r["data"]["content"]
                .as_str()
                .is_some_and(|t| t.starts_with("I could not read the attachment:")),
            "{r}"
        );
    }

    #[cfg(unix)]
    {
        let fifo = scratch.0.join("hold.fifo");
        let status = Command::new("mkfifo").arg(&fifo).status().expect("mkfifo");
        assert!(status.success(), "mkfifo failed");
        let r = app
            .answer(
                &answer_of(2, "nclint", haas, Some(&fifo))
                    .to_string()
                    .into_bytes(),
            )
            .expect("answer");
        assert!(
            r["data"]["content"]
                .as_str()
                .is_some_and(|t| t.contains("not a plain file")),
            "{r}"
        );
    }
}
