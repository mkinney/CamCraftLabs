//! Attachments are deleted after use (CamCraftLabs#44): the whole path over sockets, with the
//! real downloader, the real queue and the real follow-up, against fake servers on
//! 127.0.0.1. After the answers, the temporary directory of the process is empty and no
//! file of the test parts is left anywhere that the bot could have written.
//! One test only: it sets process-wide environment variables before any thread starts.

#![cfg(unix)]

mod common;

use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use common::{Answer, Fake, hex, part_check, post, unix_now};
use discord_bot::https::{HttpsFetch, HttpsFollowup};
use discord_bot::jobs::{Jobs, MAX_WAIT, Queue};
use discord_bot::part_check::LIMIT;
use discord_bot::{App, Fetch, PublicKey, server};
use ed25519_dalek::{Signer, SigningKey};
use serde_json::{Value, json};

/// Maps the Discord CDN URL of the request to the fake CDN, then downloads for real.
struct ToFake {
    inner: HttpsFetch,
    host: String,
}

impl Fetch for ToFake {
    fn fetch(&self, url: &str, max: usize) -> Result<Vec<u8>, String> {
        let local = url.replacen(
            "https://cdn.discordapp.com",
            &format!("http://{}", self.host),
            1,
        );
        self.inner.fetch(&local, max)
    }
}

const PROJECT: &str = r#"{"entities":[
  {"kind":"tool","name":"T1","tool":{"kind":"flat","diameter":6.0,"flute_len":10.0,"number":1,"rpm":8000.0,"feed":1000.0,"plunge_feed":300.0,"flutes":3}},
  {"kind":"operation","name":"pocket1","operation":{"tool":"T1","params":{"pocket":{"stepdown":20.0}}}}]}"#;

fn data(name: &str) -> Vec<u8> {
    let p = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../data/machinability/parts")
        .join(name);
    std::fs::read(p).expect("part")
}

fn interaction(name: &str, file: &str, size: usize, extra: &[(&str, &str)]) -> String {
    let mut opts = vec![json!({ "name": "file", "value": "a1" })];
    for (k, v) in extra {
        opts.push(json!({ "name": k, "value": v }));
    }
    json!({ "type": 2, "guild_id": "g1", "member": { "user": { "id": "u1" } },
        "application_id": "1234567890", "token": "tok-en_1.x",
        "data": { "name": name, "options": opts, "resolved": { "attachments": { "a1": {
            "url": format!("https://cdn.discordapp.com/attachments/1/2/{file}"),
            "size": size, "filename": file } } } } })
    .to_string()
}

fn wait_for(fake: &Fake, n: usize) -> Vec<(String, String, String)> {
    let end = Instant::now() + Duration::from_secs(20);
    loop {
        let got = fake.requests();
        if got.len() >= n || Instant::now() > end {
            return got;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn content(body: &str) -> String {
    let v: Value = serde_json::from_str(body).expect("json");
    v["content"].as_str().unwrap_or_default().to_string()
}

#[test]
fn attachments_are_gone_after_the_answer() {
    // A fresh, empty temporary directory for this process. The STEP reader stand-in is a
    // shell script that prints the B-rep JSON of a test part.
    let scratch =
        Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("attach-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&scratch);
    std::fs::create_dir_all(&scratch).expect("scratch");
    let reader = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fake_reader.sh");
    // SAFETY: this is the only test of this binary and no thread exists yet.
    unsafe {
        std::env::set_var("TMPDIR", &scratch);
        std::env::set_var("MACHINABILITY_READER", format!("sh {}", reader.display()));
    }

    let step = data("thin_wall.step");
    let step_len = step.len();
    let cdn = Fake::start(move |_, path| match path.rsplit('/').next().unwrap_or("") {
        "thin_wall.step" => Answer::ok(step.clone()),
        "job.camproj" => Answer::ok(PROJECT),
        "prog.nc" => Answer::ok("%\nO0001\nG90 G54\nG01 X10 Y5. F100.\nM30\n%\n"),
        _ => Answer::status(404),
    });
    let discord = Fake::start(|_, _| Answer::ok("{}"));

    let sk = SigningKey::from_bytes(&[5u8; 32]);
    let key = PublicKey::from_hex(&hex(sk.verifying_key().as_bytes())).expect("key");
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let fetch = ToFake {
        inner: HttpsFetch::local(&[cdn.host().as_str()]),
        host: cdn.host(),
    };
    let jobs = Jobs {
        exec: Arc::new(Queue::start(2, 4).expect("queue")),
        followup: Arc::new(HttpsFollowup::local(&format!(
            "http://{}/api/v10",
            discord.host()
        ))),
        part_check: part_check(LIMIT),
        max_wait: MAX_WAIT,
    };
    let app = Arc::new(
        App::load(&root, Some(key), Box::new(fetch))
            .expect("load")
            .with_jobs(jobs),
    );
    let srv = Arc::new(tiny_http::Server::http("127.0.0.1:0").expect("bind"));
    let port = srv.server_addr().to_ip().expect("ip").port();
    let t = {
        let (a, s) = (app.clone(), srv.clone());
        std::thread::spawn(move || server::serve(&a, &s))
    };
    let ask = |b: &str| {
        let ts = unix_now();
        let sig = hex(&sk.sign(format!("{ts}{b}").as_bytes()).to_bytes());
        post(port, &sig, &ts, b)
    };

    // /nclint answers at once.
    let (status, body) = ask(&interaction(
        "nclint",
        "prog.nc",
        40,
        &[("control", "haas-ngc-mill")],
    ));
    assert!(status.contains("200"), "{status}");
    let r: Value = serde_json::from_str(&body).expect("json");
    let t1 = r["data"]["content"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    assert!(
        t1.contains("HAAS-NGC-MILL-01") && t1.contains("not kept"),
        "{t1}"
    );

    // /audit and /machinability answer "working", then the follow-up arrives.
    let (_, body) = ask(&interaction("audit", "job.camproj", PROJECT.len(), &[]));
    assert_eq!(
        serde_json::from_str::<Value>(&body).expect("json"),
        json!({ "type": 5, "data": { "flags": 64 } })
    );
    let (_, body) = ask(&interaction(
        "machinability",
        "thin_wall.step",
        step_len,
        &[],
    ));
    assert_eq!(
        serde_json::from_str::<Value>(&body).expect("json"),
        json!({ "type": 5, "data": { "flags": 64 } })
    );

    let sent = wait_for(&discord, 2);
    assert_eq!(sent.len(), 2, "two follow-ups: {sent:?}");
    for (method, path, _) in &sent {
        assert_eq!(method, "PATCH");
        assert_eq!(
            path,
            "/api/v10/webhooks/1234567890/tok-en_1.x/messages/@original"
        );
    }
    let texts: Vec<String> = sent.iter().map(|s| content(&s.2)).collect();
    let audit = texts
        .iter()
        .find(|t| t.contains("job.camproj"))
        .expect("audit text");
    assert!(
        audit.contains("PRJ-OPS-01") && audit.contains("not kept"),
        "{audit}"
    );
    let mach = texts
        .iter()
        .find(|t| t.contains("thin_wall.step"))
        .expect("machinability text");
    assert!(
        mach.contains("MACH-THIN-WALL") && mach.contains("score") && mach.contains("not kept"),
        "{mach}"
    );
    assert!(mach.ends_with("check your control's manual."), "{mach}");

    srv.unblock();
    t.join().expect("server thread");

    // The proof of the issue: the answers are out, and nothing is left on disk.
    let left: Vec<_> = std::fs::read_dir(&scratch)
        .expect("scratch")
        .flatten()
        .map(|e| e.path())
        .collect();
    assert!(left.is_empty(), "temporary files left behind: {left:?}");
    let _ = std::fs::remove_dir_all(&scratch);
}
