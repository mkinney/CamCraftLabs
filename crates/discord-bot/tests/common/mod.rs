//! Helpers of the socket tests: a small fake server that records its requests, and a signed
//! POST to the bot. Everything runs on 127.0.0.1 with ports that the system picks.
#![allow(dead_code)]

use std::io::{Read, Write};
use std::net::TcpStream;
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

use tiny_http::{Header, Response, Server};

/// What a fake route answers.
pub struct Answer {
    pub status: u16,
    pub body: Vec<u8>,
    pub location: Option<String>,
}

impl Answer {
    pub fn ok(body: impl Into<Vec<u8>>) -> Self {
        Self {
            status: 200,
            body: body.into(),
            location: None,
        }
    }
    pub fn status(status: u16) -> Self {
        Self {
            status,
            body: Vec::new(),
            location: None,
        }
    }
    pub fn redirect(to: &str) -> Self {
        Self {
            status: 302,
            body: Vec::new(),
            location: Some(to.into()),
        }
    }
}

/// `(method, path, body)` of each request that the fake server got.
pub type Log = Arc<Mutex<Vec<(String, String, String)>>>;

pub struct Fake {
    pub port: u16,
    pub log: Log,
    srv: Arc<Server>,
    thread: Option<JoinHandle<()>>,
}

impl Fake {
    pub fn start(route: impl Fn(&str, &str) -> Answer + Send + 'static) -> Self {
        let srv = Arc::new(Server::http("127.0.0.1:0").expect("bind"));
        let port = srv.server_addr().to_ip().expect("ip").port();
        let log: Log = Arc::default();
        let (s, l) = (srv.clone(), log.clone());
        let thread = std::thread::spawn(move || {
            for mut req in s.incoming_requests() {
                let (method, path) = (req.method().to_string(), req.url().to_string());
                let mut body = String::new();
                let _ = req.as_reader().read_to_string(&mut body);
                if let Ok(mut g) = l.lock() {
                    g.push((method.clone(), path.clone(), body));
                }
                let a = route(&method, &path);
                let mut resp = Response::from_data(a.body).with_status_code(a.status);
                if let Some(loc) = a.location
                    && let Ok(h) = Header::from_bytes("Location", loc)
                {
                    resp.add_header(h);
                }
                let _ = req.respond(resp);
            }
        });
        Self {
            port,
            log,
            srv,
            thread: Some(thread),
        }
    }

    pub fn host(&self) -> String {
        format!("127.0.0.1:{}", self.port)
    }

    pub fn requests(&self) -> Vec<(String, String, String)> {
        self.log.lock().map(|g| g.clone()).unwrap_or_default()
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

/// The Unix time now, as Discord writes it in the timestamp header.
pub fn unix_now() -> String {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("clock")
        .as_secs()
        .to_string()
}

/// The bot program of this build, which checks one part in a process of its own.
pub fn part_check(limit: std::time::Duration) -> discord_bot::part_check::PartCheck {
    discord_bot::part_check::PartCheck {
        program: env!("CARGO_BIN_EXE_discord-bot").into(),
        limit,
    }
}

pub fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

/// One raw HTTP POST to the bot: the status line and the body.
pub fn post(port: u16, sig: &str, ts: &str, body: &str) -> (String, String) {
    let mut s = TcpStream::connect(("127.0.0.1", port)).expect("connect");
    let req = format!(
        "POST /interactions HTTP/1.1\r\nHost: localhost\r\nContent-Type: application/json\r\n\
         X-Signature-Ed25519: {sig}\r\nX-Signature-Timestamp: {ts}\r\n\
         Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    s.write_all(req.as_bytes()).expect("write");
    let mut out = String::new();
    s.read_to_string(&mut out).expect("read");
    let (head, rest) = out.split_once("\r\n\r\n").unwrap_or((&out, ""));
    (
        head.lines().next().unwrap_or("").to_string(),
        rest.to_string(),
    )
}
