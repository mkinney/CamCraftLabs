//! A local rehearsal of the test-server run (docs/discord-test-server.md, CamCraftLabs#44 and
//! #167): the real endpoint, downloader, job queue and follow-up on this computer, with a fake
//! Discord CDN and a fake Discord API on 127.0.0.1 and a throwaway signing key that never
//! leaves this process. It runs the preflight, a signed ping, every registered command and the
//! three refusals over HTTP, and prints the record in the form of the guide's step 7. It is
//! not the test-server run: Discord takes no part in it. Our own code.

use std::collections::BTreeSet;
use std::hash::{BuildHasher, RandomState};
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use ed25519_dalek::{Signer, SigningKey};
use serde_json::{Value, json};
use ureq::Agent;

pub use crate::rehearse_plan::uncovered;
use crate::rehearse_plan::{CDN, PROGRAM, PROJECT, plan, refusals};

use crate::https::{HttpsFetch, HttpsFollowup};
use crate::jobs::{Jobs, MAX_WAIT, Queue};
use crate::part_check::{self, PartCheck};
use crate::{App, Fetch, PublicKey, commands, preflight, server};

/// A test part of the machinability crate, read from the checkout.
const PART: &str = "data/machinability/parts/thin_wall.step";
/// How long a heavy job may take: a little more than the bot's own limit for a part, so that a
/// part that is stopped shows the bot's answer in the record.
const JOB_WAIT: Duration = Duration::from_secs(part_check::LIMIT.as_secs() + 30);

/// A signing key from the process's random hash seeds: good enough for a key that signs
/// requests to 127.0.0.1 for a few seconds and is then dropped.
fn throwaway_key() -> SigningKey {
    let mut b = [0u8; 32];
    for (i, chunk) in b.chunks_mut(8).enumerate() {
        chunk.copy_from_slice(&RandomState::new().hash_one(i).to_le_bytes());
    }
    SigningKey::from_bytes(&b)
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

/// One loopback HTTP server that answers each request with `route` and keeps the bodies.
struct Fake {
    srv: Arc<tiny_http::Server>,
    host: String,
    got: Arc<Mutex<Vec<String>>>,
    thread: Option<JoinHandle<()>>,
}

impl Fake {
    fn start(route: impl Fn(&str) -> (u16, Vec<u8>) + Send + 'static) -> Result<Self, String> {
        let srv = Arc::new(
            tiny_http::Server::http("127.0.0.1:0").map_err(|e| format!("cannot listen: {e}"))?,
        );
        let port = srv.server_addr().to_ip().map(|a| a.port()).unwrap_or(0);
        let got: Arc<Mutex<Vec<String>>> = Arc::default();
        let (s, g) = (srv.clone(), got.clone());
        let thread = std::thread::spawn(move || {
            for mut req in s.incoming_requests() {
                let mut body = String::new();
                let _ = req.as_reader().read_to_string(&mut body);
                if let Ok(mut l) = g.lock() {
                    l.push(body);
                }
                let (status, data) = route(req.url());
                let _ = req.respond(tiny_http::Response::from_data(data).with_status_code(status));
            }
        });
        Ok(Self {
            srv,
            host: format!("127.0.0.1:{port}"),
            got,
            thread: Some(thread),
        })
    }

    fn bodies(&self) -> Vec<String> {
        self.got.lock().map(|g| g.clone()).unwrap_or_default()
    }
}

impl Drop for Fake {
    fn drop(&mut self) {
        self.srv.unblock();
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

/// The real downloader, pointed from Discord's CDN at the fake one.
struct ToFake {
    inner: HttpsFetch,
    host: String,
}

impl Fetch for ToFake {
    fn fetch(&self, url: &str, max: usize) -> Result<Vec<u8>, String> {
        let local = url.replacen(CDN, &format!("http://{}", self.host), 1);
        self.inner.fetch(&local, max)
    }
}

/// The first line of an answer, with each link written `<link>` (the record of the guide's
/// step 7 holds no URL), cut to 110 characters.
fn first_line(s: &str) -> String {
    let words: Vec<&str> = s
        .lines()
        .find(|l| !l.trim().is_empty())
        .unwrap_or("")
        .split_whitespace()
        .map(|w| {
            if w.contains("://") || w.starts_with("www.") {
                "<link>"
            } else {
                w
            }
        })
        .collect();
    let l = words.join(" ");
    let cut: String = l.chars().take(110).collect();
    if cut.len() < l.len() {
        format!("{cut}...")
    } else {
        cut
    }
}

/// The names in `$TMPDIR` (or `/tmp`), only listed: the rehearsal writes nothing.
fn temp_entries() -> BTreeSet<String> {
    let dir = std::env::var_os("TMPDIR").map_or_else(|| "/tmp".into(), std::path::PathBuf::from);
    std::fs::read_dir(dir)
        .map(|d| {
            d.flatten()
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .collect()
        })
        .unwrap_or_default()
}

/// Runs the rehearsal against the data of the checkout at `root`. Returns the record, or
/// the first step that failed. `part_check` is the program that checks the STEP part.
pub fn run(root: &Path, part_check: PartCheck) -> Result<Vec<String>, String> {
    let missing = uncovered();
    if !missing.is_empty() {
        return Err(format!(
            "the rehearsal sends no request for: /{}",
            missing.join(" /")
        ));
    }
    let part = std::fs::read(root.join(PART)).map_err(|e| format!("cannot read {PART}: {e}"))?;
    let part_len = part.len();
    let before = temp_entries();
    let cdn = Fake::start(move |url| match url.rsplit('/').next().unwrap_or("") {
        "prog.nc" => (200, PROGRAM.as_bytes().to_vec()),
        "job.camproj" => (200, PROJECT.as_bytes().to_vec()),
        "thin_wall.step" => (200, part.clone()),
        _ => (404, Vec::new()),
    })?;
    let discord = Fake::start(|_| (200, b"{}".to_vec()))?;
    let sk = throwaway_key();
    let jobs = Jobs {
        exec: Arc::new(Queue::start(2, 4)?),
        followup: Arc::new(HttpsFollowup::local(&format!(
            "http://{}/api/v10",
            discord.host
        ))),
        part_check,
        max_wait: MAX_WAIT,
    };
    let fetch = ToFake {
        inner: HttpsFetch::local(&[cdn.host.as_str()]),
        host: cdn.host.clone(),
    };
    let app = Arc::new(
        App::load(
            root,
            Some(PublicKey::from_hex(&hex(sk.verifying_key().as_bytes()))?),
            Box::new(fetch),
        )?
        .with_jobs(jobs),
    );
    let srv = Arc::new(
        tiny_http::Server::http("127.0.0.1:0").map_err(|e| format!("cannot listen: {e}"))?,
    );
    let port = srv.server_addr().to_ip().map(|a| a.port()).unwrap_or(0);
    let bot = {
        let (a, s) = (app.clone(), srv.clone());
        std::thread::spawn(move || server::serve(&a, &s))
    };
    let url = format!("http://127.0.0.1:{port}/interactions");
    let result = steps(&url, &sk, &discord, part_len);
    srv.unblock();
    let _ = bot.join();
    let mut lines = result?;
    let after = temp_entries();
    let new = after.difference(&before).count();
    lines.push(if new == 0 {
        "$TMPDIR before and after: same".into()
    } else {
        format!("$TMPDIR before and after: differs ({new} new entries)")
    });
    Ok(lines)
}

fn steps(
    url: &str,
    sk: &SigningKey,
    discord: &Fake,
    part_len: usize,
) -> Result<Vec<String>, String> {
    let agent: Agent = Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(30)))
        .http_status_as_error(false)
        .build()
        .into();
    let send = |v: &Value| -> Result<Value, String> {
        let body = v.to_string();
        // A new timestamp for each request: the bot refuses one that is minutes old.
        let ts = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_secs())
            .to_string();
        let sig = hex(&sk.sign(format!("{ts}{body}").as_bytes()).to_bytes());
        let mut r = agent
            .post(url)
            .header("Content-Type", "application/json")
            .header("X-Signature-Ed25519", &sig)
            .header("X-Signature-Timestamp", &ts)
            .send(&body)
            .map_err(|e| format!("the bot did not answer: {e}"))?;
        let status = r.status().as_u16();
        let text = r.body_mut().read_to_string().map_err(|e| e.to_string())?;
        if status != 200 {
            return Err(format!("the bot answered {status}: {text}"));
        }
        serde_json::from_str(&text).map_err(|e| format!("the answer is not JSON: {e}"))
    };

    let ok = preflight::endpoint(url)?;
    if send(&json!({ "type": 1 }))? != json!({ "type": 1 }) {
        return Err("the signed ping was not answered with a pong".into());
    }
    let names: Vec<String> = commands()
        .as_array()
        .map(|l| {
            l.iter()
                .filter_map(|c| c["name"].as_str())
                .map(|n| format!("/{n}"))
                .collect()
        })
        .unwrap_or_default();
    let mut lines = vec![
        "Local rehearsal (no Discord application; not the test-server run)".to_string(),
        format!(
            "preflight: {} ok lines | signed ping: answered | Discord accepted the endpoint URL: not tried",
            ok.len()
        ),
        format!("commands registered: {} ({})", names.len(), names.join(" ")),
    ];
    let mut heavy = Vec::new();
    for step in plan(part_len) {
        let r = send(&step.body)?;
        let ephemeral = if r["data"]["flags"] == 64 {
            "yes"
        } else {
            "no"
        };
        if r["type"] == 5 {
            heavy.push((step.shown, ephemeral));
            continue;
        }
        let said = r["data"]["content"].as_str().unwrap_or("");
        lines.push(format!(
            "{}: {}, ephemeral {ephemeral}",
            step.shown,
            first_line(said)
        ));
    }
    // The heavy commands said "working"; their results come as edits to the fake API.
    let end = Instant::now() + JOB_WAIT;
    while discord.bodies().len() < heavy.len() && Instant::now() < end {
        std::thread::sleep(Duration::from_millis(50));
    }
    let edits = discord.bodies();
    for (shown, ephemeral) in heavy {
        let file = shown.rsplit(':').next().unwrap_or("");
        let said = edits
            .iter()
            .filter_map(|b| serde_json::from_str::<Value>(b).ok())
            .find_map(|v| {
                v["content"]
                    .as_str()
                    .filter(|t| t.contains(file))
                    .map(String::from)
            })
            .ok_or(format!(
                "{shown}: no follow-up within {} s",
                JOB_WAIT.as_secs()
            ))?;
        lines.push(format!(
            "{shown}: working, then {}, ephemeral {ephemeral}",
            first_line(&said)
        ));
    }
    let mut refused = Vec::new();
    for (what, v) in refusals() {
        let r = send(&v)?;
        refused.push(format!(
            "{what}: {}",
            first_line(r["data"]["content"].as_str().unwrap_or(""))
        ));
    }
    lines.push(format!("refusals: {}", refused.join(" | ")));
    Ok(lines)
}

#[cfg(test)]
mod tests {
    use super::first_line;

    #[test]
    fn the_record_line_holds_no_link_and_stays_short() {
        assert_eq!(
            first_line("\nOffer help: https://example.org/new?x=1 now\nmore"),
            "Offer help: <link> now"
        );
        let long = first_line(&"a ".repeat(100));
        assert!(
            long.ends_with("...") && long.chars().count() == 113,
            "{long}"
        );
    }
}
