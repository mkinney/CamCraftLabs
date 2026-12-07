//! The real network parts: the attachment download and the follow-up edit. HTTPS with
//! rustls (through `ureq`). Rules: only Discord's attachment hosts, no redirects (a redirect
//! could leave the allowed hosts), a size cap while reading, a time limit, and no URL in an
//! error text (an attachment URL and an interaction token are secrets). Our own code over
//! the public `ureq` API.

use std::time::Duration;

use serde_json::Value;
use ureq::Agent;

use crate::attach::{Fetch, HOSTS, host_ok};
use crate::jobs::{Followup, ids_ok};

/// Discord's API base for interaction webhooks.
const DISCORD_API: &str = "https://discord.com/api/v10";
const CLIENT: &str = "labs-discord-bot";

fn agent(https_only: bool) -> Agent {
    Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(20)))
        .max_redirects(0)
        .https_only(https_only)
        .user_agent(CLIENT)
        .build()
        .into()
}

/// A short reason that holds no URL.
fn why(e: &ureq::Error) -> String {
    match e {
        ureq::Error::StatusCode(c) => format!("the server answered status {c}"),
        ureq::Error::Timeout(_) => "the request timed out".into(),
        ureq::Error::BodyExceedsLimit(n) => format!("the file is larger than {n} bytes"),
        _ => "network error".into(),
    }
}

/// Downloads attachments from Discord's own hosts.
pub struct HttpsFetch {
    agent: Agent,
    hosts: Vec<String>,
    https_only: bool,
}

impl HttpsFetch {
    /// The real one: `cdn.discordapp.com` and `media.discordapp.net`, HTTPS only.
    pub fn discord() -> Self {
        Self {
            agent: agent(true),
            hosts: HOSTS.iter().map(|h| h.to_string()).collect(),
            https_only: true,
        }
    }

    /// For tests: plain HTTP, and the given hosts (with port) instead of Discord's.
    pub fn local(hosts: &[&str]) -> Self {
        Self {
            agent: agent(false),
            hosts: hosts.iter().map(|h| h.to_string()).collect(),
            https_only: false,
        }
    }
}

impl Fetch for HttpsFetch {
    fn fetch(&self, url: &str, max: usize) -> Result<Vec<u8>, String> {
        let hosts: Vec<&str> = self.hosts.iter().map(String::as_str).collect();
        if !host_ok(url, &hosts, self.https_only) {
            return Err("that host is not allowed".into());
        }
        let mut resp = self.agent.get(url).call().map_err(|e| why(&e))?;
        // With redirects off, ureq hands back a 3xx answer as it is; only 200 is a file.
        if resp.status().as_u16() != 200 {
            return Err(format!(
                "the server answered status {}",
                resp.status().as_u16()
            ));
        }
        resp.body_mut()
            .with_config()
            .limit(max as u64)
            .read_to_vec()
            .map_err(|e| why(&e))
    }
}

/// Edits the first answer of an interaction. It needs no bot token: the interaction token
/// in the path is the credential, and it is valid for 15 minutes.
pub struct HttpsFollowup {
    agent: Agent,
    base: String,
}

impl HttpsFollowup {
    pub fn discord() -> Self {
        Self {
            agent: agent(true),
            base: DISCORD_API.into(),
        }
    }

    /// For tests: another base URL, for example `http://127.0.0.1:PORT/api/v10`.
    pub fn local(base: &str) -> Self {
        Self {
            agent: agent(false),
            base: base.trim_end_matches('/').into(),
        }
    }
}

impl Followup for HttpsFollowup {
    fn edit_original(&self, application_id: &str, token: &str, body: &Value) -> Result<(), String> {
        if !ids_ok(application_id, token) {
            return Err("the application id or the token has a bad form".into());
        }
        let url = format!(
            "{}/webhooks/{application_id}/{token}/messages/@original",
            self.base
        );
        self.agent
            .patch(&url)
            .send_json(body)
            .map_err(|e| why(&e))
            .and_then(|r| match r.status().as_u16() {
                200..=299 => Ok(()),
                c => Err(format!("the server answered status {c}")),
            })
    }
}
