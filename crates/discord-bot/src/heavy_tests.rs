//! `/machinability` and `/audit` tests: a signed request in, "working" out at once, then the
//! follow-up that a worker sends. The executor runs the job at once so that the tests are
//! deterministic; the download is a stub that counts its calls.

use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde_json::{Value, json};

use crate::jobs::{Busy, Executor, Followup, Inline, Job, Jobs, MAX_WAIT};
use crate::part_check::{LIMIT, PartCheck};
use crate::reply::{ADVICE, MAX_CHARS};
use crate::tests::{app_with, command, options, send};
use crate::{App, Response};

type Sent = Arc<Mutex<Vec<(String, String, Value)>>>;

struct Record(Sent);

impl Followup for Record {
    fn edit_original(&self, app_id: &str, token: &str, body: &Value) -> Result<(), String> {
        self.0
            .lock()
            .map_err(|_| "poisoned")?
            .push((app_id.into(), token.into(), body.clone()));
        Ok(())
    }
}

struct Full;

impl Executor for Full {
    fn submit(&self, _: Job) -> Result<(), Busy> {
        Err(Busy)
    }
}

/// Runs the job a moment after it was queued.
struct Late;

impl Executor for Late {
    fn submit(&self, job: Job) -> Result<(), Busy> {
        std::thread::sleep(Duration::from_millis(5));
        job();
        Ok(())
    }
}

const CDN: &str = "https://cdn.discordapp.com/attachments/1/2/";
const PROJECT: &str = r#"{"entities":[
  {"kind":"tool","name":"T1","tool":{"kind":"flat","diameter":6.0,"flute_len":10.0,"number":1,"rpm":8000.0,"feed":1000.0,"plunge_feed":300.0,"flutes":3}},
  {"kind":"operation","name":"pocket1","operation":{"tool":"T1","params":{"pocket":{"stepdown":20.0}}}}]}"#;

fn jobs_app(
    bytes: &[u8],
    exec: Arc<dyn Executor>,
) -> (App, Arc<std::sync::atomic::AtomicUsize>, Sent) {
    let (app, calls) = app_with(bytes);
    let sent: Sent = Arc::default();
    (app.with_jobs(jobs(exec, &sent)), calls, sent)
}

/// The program that checks a part is missing here; tests/part_limit.rs has the real one.
fn jobs(exec: Arc<dyn Executor>, sent: &Sent) -> Jobs {
    Jobs {
        exec,
        followup: Arc::new(Record(sent.clone())),
        part_check: PartCheck {
            program: "/no-such-folder/discord-bot".into(),
            limit: LIMIT,
        },
        max_wait: MAX_WAIT,
    }
}

fn request(name: &str, file: &str, size: u64, extra: &[(&str, Value)]) -> Value {
    let mut pairs = vec![("file", json!("a1"))];
    pairs.extend_from_slice(extra);
    let mut c = command(name, options(&pairs));
    c["application_id"] = json!("1234567890");
    c["token"] = json!("tok-en_1.x");
    c["data"]["resolved"] = json!({ "attachments": { "a1": {
        "url": format!("{CDN}{file}"), "size": size, "filename": file } } });
    c
}

fn body(r: &Response) -> Value {
    assert_eq!(r.status, 200, "{}", r.body);
    serde_json::from_str(&r.body).expect("json")
}

fn text(sent: &Sent) -> String {
    let all = sent.lock().expect("lock");
    assert_eq!(all.len(), 1, "one follow-up");
    all[0].2["content"].as_str().unwrap_or_default().to_string()
}

#[test]
fn audit_says_working_then_sends_the_findings() {
    let (app, calls, sent) = jobs_app(PROJECT.as_bytes(), Arc::new(Inline));
    let r = body(&send(&app, &request("audit", "job.camproj", 400, &[]), 0));
    assert_eq!(r, json!({ "type": 5, "data": { "flags": 64 } }));
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    let (id, token, b) = sent.lock().expect("lock")[0].clone();
    assert_eq!((id.as_str(), token.as_str()), ("1234567890", "tok-en_1.x"));
    assert_eq!(b["allowed_mentions"], json!({ "parse": [] }));
    let t = text(&sent);
    assert!(
        t.contains("PRJ-OPS-01") && t.contains("`job.camproj`"),
        "{t}"
    );
    assert!(t.contains("why:") && t.contains("source:"), "{t}");
    assert!(t.contains("not kept"), "{t}");
    assert!(t.ends_with("check your control's manual."), "{t}");
}

#[test]
fn a_long_audit_answer_keeps_its_closing_lines_and_counts_the_rest() {
    // The pocket of `PROJECT` twelve times: more findings than one message holds.
    let mut project: Value = serde_json::from_str(PROJECT).expect("json");
    let all = project["entities"].as_array_mut().expect("entities");
    let pocket = all[1].clone();
    for i in 2..=12 {
        let mut p = pocket.clone();
        p["name"] = json!(format!("pocket{i}"));
        all.push(p);
    }
    let (app, _, sent) = jobs_app(project.to_string().as_bytes(), Arc::new(Inline));
    send(&app, &request("audit", "job.camproj", 4000, &[]), 0);
    let t = text(&sent);
    assert!(t.chars().count() <= MAX_CHARS, "{}", t.chars().count());
    let end = format!("more.\nThe file was checked in memory and was not kept.\n{ADVICE}");
    assert!(t.ends_with(&end), "{t}");
    let number = |before: &str| -> usize {
        let rest = &t[t.find(before).expect(before) + before.len()..];
        let digits = rest.split(' ').next().expect("a word");
        digits.parse().expect("a number")
    };
    let shown = t.matches("\n  - where: ").count();
    assert!(shown >= 1, "{t}");
    assert_eq!(number("... and ") + shown, number("`: "), "{t}");
}

#[test]
fn heavy_answer_is_public_only_when_asked() {
    let (app, _, _) = jobs_app(PROJECT.as_bytes(), Arc::new(Inline));
    let extra = [("post_to_channel", json!(true))];
    let r = body(&send(&app, &request("audit", "j.camproj", 400, &extra), 0));
    assert_eq!(r, json!({ "type": 5 }));
}

#[test]
fn audit_clean_project_is_not_called_safe_and_bad_files_get_a_clean_reply() {
    let clean = r#"{"entities":[]}"#;
    let (app, _, sent) = jobs_app(clean.as_bytes(), Arc::new(Inline));
    send(&app, &request("audit", "a.camproj", 20, &[]), 0);
    let t = text(&sent);
    assert!(
        t.contains("no findings") && t.contains("not a proof"),
        "{t}"
    );
    for (bytes, want) in [
        (&b"not json"[..], "could not audit"),
        (&[0xff, 0xfe][..], "not text"),
    ] {
        let (app, _, sent) = jobs_app(bytes, Arc::new(Inline));
        send(&app, &request("audit", "a.camproj", 8, &[]), 0);
        let t = text(&sent);
        assert!(t.contains(want), "{t}");
    }
}

#[test]
fn heavy_commands_refuse_before_any_download_or_job() {
    let (app, calls, sent) = jobs_app(b"x", Arc::new(Inline));
    let said = |v: Value| {
        let r = body(&send(&app, &v, 0));
        r["data"]["content"]
            .as_str()
            .unwrap_or_default()
            .to_string()
    };
    assert!(said(request("audit", "a.txt", 5, &[])).contains(".camproj"));
    assert!(said(request("audit", "a.camproj", 9_000_000, &[])).contains("too large"));
    assert!(said(request("machinability", "a.stl", 5, &[])).contains("STEP parts only"));
    assert!(
        said(request("machinability", "a.solidcraft", 5, &[]))
            .contains("Export the design to STEP")
    );
    assert!(said(request("machinability", "a.step", 11_000_000, &[])).contains("too large"));
    let mut v = request("audit", "a.camproj", 5, &[]);
    v["data"]["resolved"]["attachments"]["a1"]["url"] = json!("https://evil.example/a.camproj");
    assert!(said(v).contains("Discord itself hosts"));
    let mut v = request("audit", "a.camproj", 5, &[]);
    v["token"] = json!("../../x");
    assert!(said(v).contains("bad application id or token"));
    let mut v = request("audit", "a.camproj", 5, &[]);
    v["application_id"] = json!("12/34");
    assert!(said(v).contains("bad application id or token"));
    let mut v = request("audit", "a.camproj", 5, &[]);
    v.as_object_mut().expect("object").remove("token");
    assert!(said(v).contains("no application id or token"));
    let mut v = request("audit", "a.camproj", 5, &[]);
    v["data"]["options"] = json!([]);
    assert!(said(v).contains("Attach a file"));
    assert_eq!(calls.load(Ordering::SeqCst), 0, "nothing was downloaded");
    assert!(sent.lock().expect("lock").is_empty(), "no job ran");
}

#[test]
fn a_full_queue_and_a_missing_queue_say_so() {
    let (app, calls, _) = jobs_app(b"x", Arc::new(Full));
    let r = body(&send(&app, &request("audit", "a.camproj", 5, &[]), 0));
    assert!(
        r["data"]["content"].as_str().unwrap_or("").contains("busy"),
        "{r}"
    );
    assert_eq!(calls.load(Ordering::SeqCst), 0);
    let (app, _) = app_with(b"x");
    let r = body(&send(&app, &request("audit", "a.camproj", 5, &[]), 0));
    assert!(
        r["data"]["content"]
            .as_str()
            .unwrap_or("")
            .contains("no job queue"),
        "{r}"
    );
}

#[test]
fn a_job_that_waited_too_long_is_answered_and_not_run() {
    for (name, file) in [("audit", "a.camproj"), ("machinability", "a.step")] {
        let (app, calls) = app_with(b"x");
        let sent: Sent = Arc::default();
        let app = app.with_jobs(Jobs {
            max_wait: Duration::ZERO,
            ..jobs(Arc::new(Late), &sent)
        });
        let r = body(&send(&app, &request(name, file, 5, &[]), 0));
        assert_eq!(r["type"], 5);
        let t = text(&sent);
        assert!(
            t.contains("did not check") && t.contains(file) && t.contains("Try again"),
            "{t}"
        );
        assert_eq!(calls.load(Ordering::SeqCst), 0, "nothing was downloaded");
    }
}

#[test]
fn machinability_reports_a_check_that_does_not_start() {
    // The program that checks a part is not there: the bot says so and does not crash. The
    // success path runs in tests/attachments.rs, a reader that fails in tests/part_limit.rs.
    let (app, calls, sent) = jobs_app(b"ISO-10303-21;\nEND-ISO-10303-21;\n", Arc::new(Inline));
    let r = body(&send(&app, &request("machinability", "a.step", 33, &[]), 0));
    assert_eq!(r["type"], 5);
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    let t = text(&sent);
    assert!(
        t.contains("failed inside the bot") && t.contains("not kept"),
        "{t}"
    );
    assert!(!t.contains("no-such-folder"), "no path in the answer: {t}");
}

#[test]
fn machinability_refuses_a_solidcraft_design_before_any_download() {
    // The bot host does not run uploaded designs: the memory-only rule of decision 44 stands
    // until its owner answers (CamCraftLabs#33, decision 33-solidcraft-input). Both design
    // extensions are refused, before a download or a job.
    let (app, calls, sent) = jobs_app(b"x", Arc::new(Inline));
    for name in ["a.solidcraft", "a.sc"] {
        let r = body(&send(&app, &request("machinability", name, 12, &[]), 0));
        assert!(
            r["data"]["content"]
                .as_str()
                .unwrap_or_default()
                .contains("Export the design to STEP"),
            "{r}"
        );
    }
    assert_eq!(calls.load(Ordering::SeqCst), 0, "nothing was downloaded");
    assert!(sent.lock().expect("lock").is_empty(), "no job ran");
}

#[test]
fn a_failed_download_ends_the_working_state() {
    struct Down;
    impl crate::Fetch for Down {
        fn fetch(&self, _: &str, _: usize) -> Result<Vec<u8>, String> {
            Err("the server answered status 404".into())
        }
    }
    let sent: Sent = Arc::default();
    let app = App::load(
        &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."),
        Some(crate::tests::key()),
        Box::new(Down),
    )
    .expect("load")
    .with_jobs(jobs(Arc::new(Inline), &sent));
    send(&app, &request("audit", "a.camproj", 5, &[]), 0);
    let t = text(&sent);
    assert!(
        t.contains("could not read the attachment") && t.contains("404"),
        "{t}"
    );
}
