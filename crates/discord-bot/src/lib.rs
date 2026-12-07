//! discord-bot: the interactions endpoint of the Labs Discord bot (CamCraftLabs#44).
//! HTTP interactions only (no gateway connection). Implements the public Discord
//! interaction protocol (signature check, ping, slash commands, autocomplete) in our own
//! code, and calls the merged Labs tools: nc-lint, ncfacts, formulas and the support data.
//! It holds no token and no secret: the public key is the only credential it reads.

mod cmd_formula;
mod cmd_help;
mod cmd_ncfact;
mod cmd_nclint;
mod cmd_support;
mod limit;
mod registry;
mod reply;
pub mod server;
mod verify;

use std::path::Path;

use ncfacts::FactSet;
use serde_json::{Value, json};

pub use cmd_nclint::{Fetch, MAX_BYTES};
pub use registry::{NOT_READY, commands};
pub use verify::PublicKey;

/// Calls per user and per server in one window of `WINDOW` seconds.
const USER_LIMIT: usize = 10;
const GUILD_LIMIT: usize = 60;
const WINDOW: u64 = 60;

/// An HTTP answer: status and JSON text.
#[derive(Debug, PartialEq)]
pub struct Response {
    pub status: u16,
    pub body: String,
}

fn ok(v: &Value) -> Response {
    Response {
        status: 200,
        body: v.to_string(),
    }
}

fn refuse(status: u16, why: &str) -> Response {
    Response {
        status,
        body: json!({ "error": why }).to_string(),
    }
}

pub struct App {
    key: PublicKey,
    facts: FactSet,
    rules: cmd_nclint::Rules,
    sources: cmd_formula::Sources,
    support: cmd_support::Support,
    help: cmd_help::Help,
    fetcher: Box<dyn Fetch>,
    per_user: limit::Limiter,
    per_guild: limit::Limiter,
}

impl App {
    /// Loads the data of a checkout of this repository (`data/`, `rules/`).
    pub fn load(root: &Path, key: PublicKey, fetcher: Box<dyn Fetch>) -> Result<Self, String> {
        Ok(Self {
            key,
            facts: FactSet::load_dir(&root.join("data/ncfacts")).map_err(|e| e.to_string())?,
            rules: cmd_nclint::Rules::load(&root.join("rules"))?,
            sources: cmd_formula::Sources::load(root)?,
            support: cmd_support::Support::load(root)?,
            help: cmd_help::Help::load(root)?,
            fetcher,
            per_user: limit::Limiter::new(USER_LIMIT, WINDOW),
            per_guild: limit::Limiter::new(GUILD_LIMIT, WINDOW),
        })
    }

    /// The values of the `control` dropdown of the offer form: the posts and the ncfacts controls.
    pub(crate) fn form_controls(&self) -> Vec<String> {
        let mut v = self.support.posts.clone();
        for c in self.facts.controls() {
            // As `statuslib.controls()`: a post name wins over an id that differs only in case.
            if !v.iter().any(|x| x.eq_ignore_ascii_case(c)) {
                v.push(c.to_string());
            }
        }
        v
    }

    /// Answers one request. `now` is the time in seconds (for the rate limits).
    /// The signature is checked before the body is read as anything.
    pub fn handle(
        &self,
        signature: Option<&str>,
        timestamp: Option<&str>,
        body: &[u8],
        now: u64,
    ) -> Response {
        let (Some(sig), Some(ts)) = (signature, timestamp) else {
            return refuse(401, "missing signature headers");
        };
        if self.key.verify(sig, ts, body).is_err() {
            return refuse(401, "invalid request signature");
        }
        let Ok(v) = serde_json::from_slice::<Value>(body) else {
            return refuse(400, "body is not JSON");
        };
        match v["type"].as_u64() {
            Some(1) => ok(&json!({ "type": 1 })),
            Some(2) => ok(&self.command(&v, now)),
            Some(4) => ok(&self.autocomplete(&v)),
            _ => refuse(400, "unsupported interaction type"),
        }
    }

    fn command(&self, v: &Value, now: u64) -> Value {
        let user = v["member"]["user"]["id"]
            .as_str()
            .or(v["user"]["id"].as_str())
            .unwrap_or("?");
        let guild = v["guild_id"].as_str().unwrap_or("dm");
        // Interactions without a user id share one `u?` bucket (Discord always sends one).
        // A call is recorded only when both limits allow it.
        let (uk, gk) = (format!("u{user}"), format!("g{guild}"));
        let limited = !(self.per_user.would_allow(&uk, now)
            && self.per_guild.would_allow(&gk, now)
            && self.per_user.allow(&uk, now)
            && self.per_guild.allow(&gk, now));
        let data = &v["data"];
        let name = data["name"].as_str().unwrap_or("");
        let opts: &[Value] = data["options"].as_array().map_or(&[], |a| &a[..]);
        let reply = if limited {
            reply::Reply::new(
                "Too many requests from you or this server just now. Try again in a minute.",
            )
        } else {
            match name {
                "ncfact" => cmd_ncfact::run(&self.facts, opts),
                "formula" => cmd_formula::run(&self.sources, opts),
                "nclint" => cmd_nclint::run(&self.rules, self.fetcher.as_ref(), data, opts),
                "support" => cmd_support::run(&self.support, &self.help, opts),
                "helpwanted" => cmd_help::helpwanted(&self.help, &self.form_controls(), opts),
                "report" => cmd_help::report(
                    &self.help,
                    &self.support.posts,
                    &cmd_support::FEATURES,
                    opts,
                ),
                "ican-help" => cmd_help::ican_help(&self.help, &self.form_controls(), opts),
                other => match NOT_READY.iter().find(|(n, _)| *n == other) {
                    Some((_, waits)) => reply::Reply::new(format!(
                        "`/{other}` is not ready yet: it waits for {waits}."
                    )),
                    None => reply::Reply::new(format!("I do not know the command `/{other}`.")),
                },
            }
        };
        reply.to_json()
    }

    fn autocomplete(&self, v: &Value) -> Value {
        let data = &v["data"];
        let mut opts: &[Value] = data["options"].as_array().map_or(&[], |a| &a[..]);
        if let Some((_, inner)) = reply::subcommand(opts) {
            opts = inner;
        }
        let focused = opts.iter().find(|o| o["focused"] == true);
        let typed = focused
            .and_then(|o| o["value"].as_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        let pool: Vec<String> = match (
            data["name"].as_str(),
            focused.and_then(|o| o["name"].as_str()),
        ) {
            (Some("ncfact"), Some("control")) => self
                .facts
                .controls()
                .iter()
                .map(|s| s.to_string())
                .collect(),
            (Some("nclint"), Some("control")) => self.rules.0.keys().cloned().collect(),
            (Some("support" | "report"), Some("post")) => self.support.posts.clone(),
            (Some("helpwanted" | "ican-help"), Some("control")) => self.form_controls(),
            (Some("helpwanted"), Some("capability")) => self.help.capabilities.clone(),
            _ => Vec::new(),
        };
        let hits: Vec<String> = pool
            .into_iter()
            .filter(|s| s.to_ascii_lowercase().contains(&typed))
            .collect();
        reply::choices(&hits)
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod drift_tests;

#[cfg(test)]
mod help_tests;

#[cfg(test)]
mod nclint_tests;

#[cfg(test)]
mod limits_tests;
