//! End to end over a real local socket: a signed POST in, the reply out. The server is
//! started on 127.0.0.1 with a port the system picks; nothing is deployed.

use std::io::{Read, Write};
use std::net::TcpStream;
use std::sync::Arc;

use discord_bot::{App, Fetch, PublicKey, server};
use ed25519_dalek::{Signer, SigningKey};

struct Never;
impl Fetch for Never {
    fn fetch(&self, _: &str, _: usize) -> Result<Vec<u8>, String> {
        Err("no downloads in this test".into())
    }
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn post(port: u16, path: &str, sig: &str, ts: &str, body: &str) -> (String, String) {
    let mut s = TcpStream::connect(("127.0.0.1", port)).expect("connect");
    let req = format!(
        "POST {path} HTTP/1.1\r\nHost: localhost\r\nContent-Type: application/json\r\n\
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

#[test]
fn signed_requests_over_http() {
    let sk = SigningKey::from_bytes(&[9u8; 32]);
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let key = PublicKey::from_hex(&hex(sk.verifying_key().as_bytes())).expect("key");
    let app = Arc::new(App::load(&root, Some(key), Box::new(Never)).expect("load"));
    let srv = Arc::new(tiny_http::Server::http("127.0.0.1:0").expect("bind"));
    let port = srv.server_addr().to_ip().expect("ip").port();
    let t = {
        let (a, s) = (app.clone(), srv.clone());
        std::thread::spawn(move || server::serve(&a, &s))
    };
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("clock")
        .as_secs();
    let ts = now.to_string();
    let ts = ts.as_str();
    let sign_at = |ts: &str, b: &str| hex(&sk.sign(format!("{ts}{b}").as_bytes()).to_bytes());
    let sign = |b: &str| sign_at(ts, b);

    let ping = r#"{"type":1}"#;
    let (status, body) = post(port, "/interactions", &sign(ping), ts, ping);
    assert!(status.contains("200"), "{status}");
    assert_eq!(body, r#"{"type":1}"#);

    let cmd = r#"{"type":2,"guild_id":"g","member":{"user":{"id":"u"}},"data":{"name":"formula","options":[{"type":1,"name":"rpm","options":[{"name":"surface_speed","value":100.0},{"name":"diameter","value":10.0}]}]}}"#;
    let (status, body) = post(port, "/interactions", &sign(cmd), ts, cmd);
    assert!(status.contains("200"), "{status}");
    assert!(body.contains("3183.0989 rev/min"), "{body}");
    assert!(
        body.contains("\"flags\":64"),
        "ephemeral by default: {body}"
    );

    let (status, _) = post(port, "/interactions", &sign(ping), ts, cmd);
    assert!(
        status.contains("401"),
        "signature of another body: {status}"
    );
    let (status, _) = post(port, "/interactions", "00", ts, ping);
    assert!(status.contains("401"), "{status}");
    // A captured request, sent again ten minutes later (CamCraftLabs#378).
    let old = (now - 600).to_string();
    let (status, _) = post(port, "/interactions", &sign_at(&old, ping), &old, ping);
    assert!(status.contains("401"), "old timestamp: {status}");
    let (status, _) = post(port, "/other", &sign(ping), ts, ping);
    assert!(status.contains("404"), "{status}");

    srv.unblock();
    t.join().expect("server thread");
}
