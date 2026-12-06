//! A small local HTTP server around [`App::handle`]: `POST /interactions` only. For the
//! test server on this computer; nothing here deploys anything. Our own code.

use std::io::Read;
use std::time::{SystemTime, UNIX_EPOCH};

use tiny_http::{Header, Method, Request, Server};

use crate::App;

/// Largest request body read (Discord's interaction bodies are far smaller).
const MAX_BODY: u64 = 1 << 20;

fn header(req: &Request, name: &str) -> Option<String> {
    req.headers()
        .iter()
        .find(|h| h.field.as_str().as_str().eq_ignore_ascii_case(name))
        .map(|h| h.value.as_str().to_string())
}

fn handle(app: &App, mut req: Request) {
    let (status, body) = if req.method() != &Method::Post || req.url() != "/interactions" {
        (404, r#"{"error":"not found"}"#.to_string())
    } else {
        let mut body = Vec::new();
        let read = req.as_reader().take(MAX_BODY + 1).read_to_end(&mut body);
        if read.is_err() || body.len() as u64 > MAX_BODY {
            (
                413,
                r#"{"error":"body too large or unreadable"}"#.to_string(),
            )
        } else {
            let now = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |d| d.as_secs());
            let sig = header(&req, "X-Signature-Ed25519");
            let ts = header(&req, "X-Signature-Timestamp");
            let r = app.handle(sig.as_deref(), ts.as_deref(), &body, now);
            (r.status, r.body)
        }
    };
    let mut resp = tiny_http::Response::from_string(body).with_status_code(status);
    if let Ok(h) = Header::from_bytes("Content-Type", "application/json") {
        resp.add_header(h);
    }
    // A failed write means the client went away; there is nobody to tell.
    let _ = req.respond(resp);
}

/// Answers requests until the server is unblocked or dropped.
pub fn serve(app: &App, server: &Server) {
    for req in server.incoming_requests() {
        handle(app, req);
    }
}
