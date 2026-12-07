//! `/helpwanted`, `/report` and `/ican-help`, and the help lines of `/support`: the open help asks
//! and the stage of each post from `data/support/status.toml` (CamCraftLabs#40), and links to the
//! two issue forms. The link only pre-fills pick-list values that exist in the form (a test reads
//! the form files). The bot sends nothing and stores nothing. Our own code; the pre-fill query
//! parameters are from GitHub's public documentation of issue forms.

use std::path::Path;

use serde_json::Value;

use crate::reply::{ADVICE, Reply, opt_bool, opt_str};

/// The ask types of `status.toml` (the same as `ASK_TYPES` in `support/statuslib.py`).
pub const ASK_TYPES: [&str; 6] = [
    "air-cut",
    "measured-part",
    "control-check",
    "machine-data",
    "manual-pages",
    "review",
];
/// At most this many asks in one answer; the rest are counted.
const SHOWN: usize = 5;

#[derive(Debug, Clone)]
pub struct Ask {
    pub id: String,
    pub post: String,
    pub kind: String,
    pub who: String,
    pub time: String,
    pub machine: Option<String>,
    pub control: Option<String>,
    pub capability: Option<String>,
}

#[derive(Default)]
pub struct Help {
    /// Post name, stage.
    pub stages: Vec<(String, String)>,
    pub asks: Vec<Ask>,
    pub capabilities: Vec<String>,
    /// The repository URL of the forms (`repository` of the workspace manifest).
    pub repo: String,
}

fn load(path: &Path) -> Result<toml::Table, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    text.parse().map_err(|e| format!("{}: {e}", path.display()))
}

fn s(v: &toml::Value, key: &str) -> Option<String> {
    v.get(key).and_then(toml::Value::as_str).map(str::to_string)
}

fn rows(t: &toml::Table, key: &str) -> Vec<toml::Value> {
    t.get(key)
        .and_then(|v| v.as_array().cloned())
        .unwrap_or_default()
}

impl Help {
    pub fn load(root: &Path) -> Result<Self, String> {
        let dir = root.join("data/support");
        let status = load(&dir.join("status.toml"))?;
        let stage_rows = rows(&status, "status");
        let stages: Vec<(String, String)> = stage_rows
            .iter()
            .filter_map(|r| Some((s(r, "post")?, s(r, "stage")?)))
            .collect();
        if stages.len() != stage_rows.len() {
            return Err("status.toml: a [[status]] row lacks `post` or `stage`".to_string());
        }
        let ask_rows = rows(&status, "ask");
        let all: Vec<Ask> = ask_rows
            .iter()
            .filter_map(|r| {
                Some(Ask {
                    id: s(r, "id")?,
                    post: s(r, "post")?,
                    kind: s(r, "type")?,
                    who: s(r, "who")?,
                    time: s(r, "time")?,
                    machine: s(r, "machine"),
                    control: s(r, "control"),
                    capability: s(r, "capability"),
                })
            })
            .collect();
        if all.len() != ask_rows.len() {
            return Err(
                "status.toml: an [[ask]] row lacks `id`, `post`, `type`, `who` or `time`"
                    .to_string(),
            );
        }
        // An ask without status is open; any other value is closed.
        let asks = all
            .into_iter()
            .zip(&ask_rows)
            .filter(|(_, r)| s(r, "status").is_none_or(|x| x == "open"))
            .map(|(a, _)| a)
            .collect();
        let capabilities = rows(&load(&dir.join("capabilities.toml"))?, "capability")
            .iter()
            .filter_map(|r| s(r, "name"))
            .collect();
        let manifest = load(&root.join("Cargo.toml"))?;
        let repo = manifest
            .get("workspace")
            .and_then(|w| w.get("package"))
            .and_then(|p| p.get("repository"))
            .and_then(toml::Value::as_str)
            .filter(|r| !r.is_empty())
            .ok_or("Cargo.toml: `workspace.package.repository` is missing; the form links need it")?
            .trim_end_matches('/')
            .to_string();
        Ok(Self {
            stages,
            asks,
            capabilities,
            repo,
        })
    }

    pub fn stage(&self, post: &str) -> Option<&str> {
        self.stages
            .iter()
            .find(|(p, _)| p == post)
            .map(|(_, st)| st.as_str())
    }

    pub fn asks_for<'a>(&'a self, post: &'a str) -> impl Iterator<Item = &'a Ask> {
        self.asks.iter().filter(move |a| a.post == post)
    }

    /// The `/support` lines: stage and the open asks of one post.
    pub fn support_lines(&self, post: &str) -> String {
        let mut t = String::new();
        if let Some(stage) = self.stage(post) {
            t.push_str(&format!("Stage: {stage}.\n"));
        }
        let asks: Vec<&Ask> = self.asks_for(post).collect();
        if asks.is_empty() {
            t.push_str("Open help asks for this post: none. Use `/ican-help` to offer help.\n");
        } else {
            let kinds: Vec<String> = ASK_TYPES
                .iter()
                .filter_map(|k| {
                    let n = asks.iter().filter(|a| a.kind == *k).count();
                    (n > 0).then(|| format!("{k} {n}"))
                })
                .collect();
            t.push_str(&format!(
                "Open help asks for this post: {} ({}). See them with `/helpwanted control:{post}`.\n",
                asks.len(),
                kinds.join(", ")
            ));
        }
        t
    }
}

fn line(a: &Ask) -> String {
    let at = a
        .machine
        .as_deref()
        .map(|m| format!(", {m}"))
        .unwrap_or_default();
    // `who` often ends with `(<time>)` already; show `time` only when it does not.
    // An exact suffix test: `5 minutes` must not hide in `about 15 minutes`.
    let tail = format!("({})", a.time);
    let time = if a.who.trim_end_matches('.').ends_with(&tail) {
        String::new()
    } else {
        format!(" Time: {}.", a.time)
    };
    format!(
        "- `{}` ({}, {}{at}): {}{time}\n",
        a.id, a.kind, a.post, a.who
    )
}

/// Percent-encodes everything except the unreserved characters of RFC 3986.
fn enc(v: &str) -> String {
    v.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                (b as char).to_string()
            }
            _ => format!("%{b:02X}"),
        })
        .collect()
}

/// A link to an issue form with pick-list values filled in.
pub fn form_link(repo: &str, template: &str, fields: &[(&str, &str)]) -> String {
    let mut url = format!("{repo}/issues/new?template={template}");
    for (k, v) in fields {
        url.push_str(&format!("&{k}={}", enc(v)));
    }
    url
}

/// `/helpwanted [type] [capability] [control]`.
pub fn helpwanted(h: &Help, controls: &[String], options: &[Value]) -> Reply {
    let public = opt_bool(options, "post_to_channel");
    let kind = opt_str(options, "type");
    let cap = opt_str(options, "capability");
    let control = opt_str(options, "control");
    if let Some(k) = kind
        && !ASK_TYPES.contains(&k)
    {
        return Reply::new("Unknown type. Pick one from the list.");
    }
    let cap = match cap {
        Some(c) => match h.capabilities.iter().find(|x| x.eq_ignore_ascii_case(c)) {
            Some(x) => Some(x.as_str()),
            None => {
                return Reply::new(
                    "Unknown capability. Pick one from the list that appears while you type.",
                );
            }
        },
        None => None,
    };
    // A control is a post name or an ncfacts control id, as in the dropdown of the offer form.
    let control = match control {
        Some(c) => match controls.iter().find(|p| p.eq_ignore_ascii_case(c)) {
            Some(p) => Some(p.as_str()),
            None => {
                return Reply::new(format!(
                    "No post or control named `{c}`. Pick one from the list that appears while you type."
                ));
            }
        },
        None => None,
    };
    let hits: Vec<&Ask> = h
        .asks
        .iter()
        .filter(|a| kind.is_none_or(|k| a.kind == k))
        .filter(|a| cap.is_none_or(|c| a.capability.as_deref() == Some(c)))
        .filter(|a| {
            control.is_none_or(|c| {
                a.post == c
                    || a.control
                        .as_deref()
                        .is_some_and(|x| x.eq_ignore_ascii_case(c))
            })
        })
        .collect();
    if hits.is_empty() {
        return Reply::new(
            "No open help ask matches. Try fewer filters, or offer help with `/ican-help`.",
        )
        .visible(public);
    }
    let mut t = format!("{} open help ask(s) match:\n", hits.len());
    for a in hits.iter().take(SHOWN) {
        t.push_str(&line(a));
    }
    if hits.len() > SHOWN {
        t.push_str(&format!(
            "... and {} more: add a filter to see them.\n",
            hits.len() - SHOWN
        ));
    }
    t.push_str("You can say no to any ask. A first run is always an air cut, never on a part that matters. Offer help with `/ican-help`.\n");
    t.push_str(ADVICE);
    Reply::new(t).visible(public)
}

/// `/report [post] [feature]`: a link to the support report form.
pub fn report(h: &Help, posts: &[String], features: &[&str], options: &[Value]) -> Reply {
    let public = opt_bool(options, "post_to_channel");
    let mut fields: Vec<(&str, &str)> = Vec::new();
    if let Some(p) = opt_str(options, "post") {
        let Some(p) = posts.iter().find(|x| x.eq_ignore_ascii_case(p)) else {
            return Reply::new(
                "No post with that name. Pick one from the list that appears while you type.",
            );
        };
        fields.push(("post", p));
    }
    if let Some(f) = opt_str(options, "feature") {
        let Some(f) = features.iter().find(|x| **x == f) else {
            return Reply::new("Unknown feature. Pick one from the list.");
        };
        fields.push(("feature", f));
    }
    let link = form_link(&h.repo, "support-report.yml", &fields);
    Reply::new(format!(
        "Report what happened with a post: {link}\nThe form fills in what you picked; check it and finish it on GitHub. A tier is not a safety certificate. Do not write an e-mail address or a phone number in it.\n{ADVICE}"
    ))
    .visible(public)
}

/// `/ican-help [control]`: a link to the "I can help" form.
pub fn ican_help(h: &Help, controls: &[String], options: &[Value]) -> Reply {
    let public = opt_bool(options, "post_to_channel");
    let mut fields: Vec<(&str, &str)> = Vec::new();
    if let Some(c) = opt_str(options, "control") {
        let Some(p) = controls.iter().find(|x| x.eq_ignore_ascii_case(c)) else {
            return Reply::new(
                "No post or control with that name. Pick one from the list that appears while you type.",
            );
        };
        fields.push(("control", p));
    }
    let link = form_link(&h.repo, "help-offer.yml", &fields);
    Reply::new(format!(
        "Offer help: {link}\nThe form fills in the control; pick your machine and what you can do on GitHub. You can say no to any ask later. Use a GitHub handle, never an e-mail address or a phone number.\n{ADVICE}"
    ))
    .visible(public)
}
