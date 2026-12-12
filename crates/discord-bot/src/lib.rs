//! discord-bot: the interactions endpoint of the Labs Discord bot (CamCraftLabs#44).
//! HTTP interactions only (no gateway connection). Implements the public Discord
//! interaction protocol (signature check, ping, slash commands, autocomplete) in our own
//! code, and calls the merged Labs tools: nc-lint, ncfacts, formulas and the support data.
//! It holds no token and no secret: the public key is the only credential it reads.

mod attach;
mod cmd_audit;
mod cmd_formula;
mod cmd_help;
mod cmd_machinability;
mod cmd_machine;
mod cmd_ncfact;
mod cmd_nclint;
mod cmd_report;
mod cmd_report_reply;
mod cmd_support;
pub mod https;
pub mod jobs;
mod limit;
pub mod part_check;
pub mod preflight;
mod registry;
pub mod rehearse;
mod rehearse_plan;
mod reply;
pub mod server;
mod verify;

use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

use ncfacts::FactSet;
use serde_json::{Value, json};

pub use attach::Fetch;
pub use cmd_nclint::MAX_BYTES;
pub use registry::{NOT_READY, commands};
pub use verify::{MAX_SKEW, PublicKey};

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
    machines: cmd_machine::Machines,
    report: cmd_report::Report,
    help: cmd_help::Help,
    fetcher: Arc<dyn Fetch>,
    jobs: Option<jobs::Jobs>,
    per_user: limit::Limiter,
    per_guild: limit::Limiter,
}

impl App {
    /// Loads the data of a checkout of this repository (`data/`, `rules/generated/`).
    pub fn load(root: &Path, key: PublicKey, fetcher: Box<dyn Fetch>) -> Result<Self, String> {
        Ok(Self {
            key,
            facts: FactSet::load_dir(&root.join("data/ncfacts")).map_err(|e| e.to_string())?,
            rules: cmd_nclint::Rules::load(&root.join("rules/generated"))?,
            sources: cmd_formula::Sources::load(root)?,
            support: cmd_support::Support::load(root)?,
            machines: cmd_machine::Machines::load(root)?,
            report: cmd_report::Report::load(root)?,
            help: cmd_help::Help::load(root)?,
            fetcher: Arc::from(fetcher),
            jobs: None,
            per_user: limit::Limiter::new(USER_LIMIT, WINDOW),
            per_guild: limit::Limiter::new(GUILD_LIMIT, WINDOW),
        })
    }

    /// Gives the app a queue and a way to send results. Without it, `/machinability` and
    /// `/audit` answer that this server cannot run them.
    pub fn with_jobs(mut self, jobs: jobs::Jobs) -> Self {
        self.jobs = Some(jobs);
        self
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

    /// Answers one request. `now` is the Unix time in seconds (for the age of the request and
    /// the rate limits). The signature, then the signed timestamp, are checked before the body
    /// is read as anything: a captured request is refused once it is older than `MAX_SKEW`.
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
        if !verify::fresh(ts, now) {
            return refuse(
                401,
                "the request's timestamp is too far from this server's clock",
            );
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
                "support" => cmd_support::run(&self.support, &self.machines, &self.help, opts),
                "helpwanted" => cmd_help::helpwanted(&self.help, &self.form_controls(), opts),
                "report" => {
                    // The username first: it is a handle (lowercase letters, digits, `_`, `.`),
                    // which the support row rule `handle` accepts; a display name may not be.
                    let tester = v["member"]["user"]["username"]
                        .as_str()
                        .or(v["member"]["user"]["global_name"].as_str())
                        .unwrap_or("?");
                    cmd_report_reply::run(&self.report, &self.help.repo, tester, opts)
                }
                "ican-help" => cmd_help::ican_help(&self.help, &self.form_controls(), opts),
                "machinability" | "audit" => return self.heavy(name, v, opts),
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

    /// `/machinability` and `/audit`: check the request, answer "working", and queue the job.
    fn heavy(&self, name: &str, v: &Value, opts: &[Value]) -> Value {
        let audit = name == "audit";
        let max = if audit {
            cmd_audit::MAX_BYTES
        } else {
            cmd_machinability::MAX_BYTES
        };
        let at = match attach::locate(&v["data"], opts, max) {
            Ok(a) => a,
            Err(r) => return r.to_json(),
        };
        let kind = if audit {
            cmd_audit::check(&at)
        } else {
            cmd_machinability::check(&at)
        };
        if let Err(r) = kind {
            return r.to_json();
        }
        let Some(jobs) = &self.jobs else {
            return reply::Reply::new(format!(
                "This server cannot run `/{name}`: it has no job queue."
            ))
            .to_json();
        };
        let (Some(app_id), Some(token)) = (v["application_id"].as_str(), v["token"].as_str())
        else {
            return reply::Reply::new("The request has no application id or token.").to_json();
        };
        if !jobs::ids_ok(app_id, token) {
            return reply::Reply::new("The request has a bad application id or token.").to_json();
        }
        let public = reply::opt_bool(opts, "post_to_channel");
        let (app_id, token) = (app_id.to_string(), token.to_string());
        let (fetcher, followup) = (self.fetcher.clone(), jobs.followup.clone());
        let (part_check, max_wait) = (jobs.part_check.clone(), jobs.max_wait);
        let queued = Instant::now();
        let job: jobs::Job = Box::new(move || {
            // A panic in a tool must still end the "working" state.
            let done = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                if queued.elapsed() > max_wait {
                    reply::Reply::new(format!(
                        "I was busy with other files for too long and did not check `{}`. Try again in a few minutes.",
                        at.name
                    ))
                } else if audit {
                    cmd_audit::run(fetcher.as_ref(), &at)
                } else {
                    cmd_machinability::run(fetcher.as_ref(), &at, &part_check)
                }
            }));
            let r = done.unwrap_or_else(|_| {
                reply::Reply::new("The check failed inside the bot. Nothing was kept.")
            });
            // The token is a secret: only the reason is logged, never the URL or the token.
            if let Err(e) = followup.edit_original(&app_id, &token, &r.to_followup()) {
                eprintln!("discord-bot: follow-up failed: {e}");
            }
        });
        match jobs.exec.submit(job) {
            Ok(()) => reply::deferred(public),
            Err(jobs::Busy) => {
                reply::Reply::new("I am busy with other files. Try again in a minute.").to_json()
            }
        }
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
            (Some("report"), Some("machine")) => self.report.machine_options(),
            (Some("support"), Some(f @ ("vendor" | "model"))) => {
                cmd_machine::autocomplete(&self.machines, f, opts)
            }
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
mod fresh_tests;

#[cfg(test)]
mod heavy_tests;

#[cfg(test)]
mod help_tests;

#[cfg(test)]
mod jobs_tests;

#[cfg(test)]
mod length_tests;

#[cfg(test)]
mod machine_tests;

#[cfg(test)]
mod machine_tier_tests;

#[cfg(test)]
mod no_disk_tests;

#[cfg(test)]
mod nclint_tests;

#[cfg(test)]
mod report_tests;

#[cfg(test)]
mod limits_tests;
