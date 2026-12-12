//! The heavy commands `/machinability` and `/audit` of [`crate::App`]: on the HTTP route a job
//! runs on the queue after the bot answered "working", and the result goes out as an edit of
//! the first answer; on the `answer` route (CamCraftLabs#167) the job runs at once and its
//! result is the answer. Rules from CamCraftLabs#44 (long jobs answer "working" first, heavy
//! tools run through a queue) and #378 (a STEP part has a hard time limit). Our own code.

use std::time::Instant;

use serde_json::Value;

use crate::Route;
use crate::{attach, cmd_audit, cmd_machinability, jobs, reply};

impl crate::App {
    /// `/machinability` and `/audit`: check the request, then answer. On the HTTP route the
    /// bot answers "working" at once and queues the job, the result going out as an edit of
    /// the first answer; on the `answer` route the job runs at once and its result is the
    /// answer (CamCraftLabs#167).
    pub(crate) fn heavy(&self, name: &str, v: &Value, opts: &[Value], route: Route) -> Value {
        let audit = name == "audit";
        let max = if audit {
            cmd_audit::MAX_BYTES
        } else {
            cmd_machinability::MAX_BYTES
        };
        let located = match route {
            Route::Http => attach::locate(&v["data"], opts, max),
            Route::Answer => attach::locate_local(opts, max),
        };
        let at = match located {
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
        if route == Route::Answer {
            return self.heavy_now(name, audit, &at, opts);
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

    /// The heavy commands at once, for the `answer` route (CamCraftLabs#167): the same
    /// handlers, the same size limits and the same time limit for a STEP part as the queued
    /// job (CamCraftLabs#378), but there is no queue to wait in and no follow-up to send. A
    /// panic in a tool gives the answer of the panic guard of the queued job.
    fn heavy_now(&self, name: &str, audit: bool, at: &attach::Located, opts: &[Value]) -> Value {
        let public = reply::opt_bool(opts, "post_to_channel");
        let check = self.part_check.clone();
        let done = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let run = if audit {
                Some(cmd_audit::run(self.fetcher.as_ref(), at))
            } else {
                check
                    .as_ref()
                    .map(|c| cmd_machinability::run(self.fetcher.as_ref(), at, c))
            };
            match run {
                Some(r) => r.visible(public).to_json(),
                None => reply::Reply::new(format!(
                    "This server cannot run `/{name}`: it has no STEP check."
                ))
                .to_json(),
            }
        }));
        done.unwrap_or_else(|_| {
            reply::Reply::new("The check failed inside the bot. Nothing was kept.").to_json()
        })
    }
}
