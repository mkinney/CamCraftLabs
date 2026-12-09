//! Checks that make the test-server run (docs/discord-test-server.md) fail early and
//! clearly: the command list against Discord's documented registration limits, and a
//! reachable endpoint that refuses unsigned and wrongly signed requests. Limits from
//! Discord's public developer documentation, "Application Commands", application command
//! object and option object
//! (https://discord.com/developers/docs/interactions/application-commands). Our own code.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::Value;
use ureq::Agent;

/// Name: 1 to 32 characters (Discord also allows letters of other scripts and `'`; we use
/// the stricter ASCII set, lowercase, digits, `-` and `_`).
const NAME_MAX: usize = 32;
/// Command, option and choice text: 1 to 100 characters.
const TEXT_MAX: usize = 100;
/// At most 25 options in one command or subcommand, and 25 choices in one option.
const LIST_MAX: usize = 25;
/// Option type 1 is a subcommand: its own options follow the same rules.
const SUB_COMMAND: u64 = 1;

fn name_ok(n: &str) -> bool {
    (1..=NAME_MAX).contains(&n.chars().count())
        && n.chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
}

fn text_ok(t: &str) -> bool {
    (1..=TEXT_MAX).contains(&t.chars().count())
}

fn check_named(v: &Value, at: &str, out: &mut Vec<String>) {
    let name = v["name"].as_str().unwrap_or("");
    if !name_ok(name) {
        out.push(format!(
            "{at}: name `{name}` is not 1 to {NAME_MAX} lowercase letters, digits, - or _"
        ));
    }
    let d = v["description"].as_str().unwrap_or("");
    if !text_ok(d) {
        out.push(format!(
            "{at}: description has {} characters, not 1 to {TEXT_MAX}",
            d.chars().count()
        ));
    }
}

fn check_options(list: &Value, at: &str, out: &mut Vec<String>) {
    let Some(opts) = list.as_array() else {
        return;
    };
    if opts.len() > LIST_MAX {
        out.push(format!(
            "{at}: {} options, more than {LIST_MAX}",
            opts.len()
        ));
    }
    let mut seen_optional = false;
    for o in opts {
        let here = format!("{at} {}", o["name"].as_str().unwrap_or("?"));
        check_named(o, &here, out);
        if o["type"].as_u64() == Some(SUB_COMMAND) {
            check_options(&o["options"], &here, out);
            continue;
        }
        let required = o["required"].as_bool().unwrap_or(false);
        if required && seen_optional {
            out.push(format!("{here}: a required option after an optional one"));
        }
        seen_optional |= !required;
        if let Some(choices) = o["choices"].as_array() {
            if choices.len() > LIST_MAX {
                out.push(format!(
                    "{here}: {} choices, more than {LIST_MAX}",
                    choices.len()
                ));
            }
            for c in choices {
                let n = c["name"].as_str().unwrap_or("");
                if !text_ok(n) {
                    out.push(format!(
                        "{here}: choice name `{n}` is not 1 to {TEXT_MAX} characters"
                    ));
                }
                if c["value"].as_str().is_some_and(|v| !text_ok(v)) {
                    out.push(format!(
                        "{here}: choice value of `{n}` is not 1 to {TEXT_MAX} characters"
                    ));
                }
            }
        }
    }
}

/// Every way the command list breaks Discord's registration limits; empty when it fits.
pub fn registration_problems(commands: &Value) -> Vec<String> {
    let mut out = Vec::new();
    let Some(list) = commands.as_array() else {
        return vec!["the command list is not a JSON array".into()];
    };
    let mut names: Vec<&str> = Vec::new();
    for c in list {
        let name = c["name"].as_str().unwrap_or("?");
        let at = format!("/{name}");
        if names.contains(&name) {
            out.push(format!("{at}: registered twice"));
        }
        names.push(name);
        check_named(c, &at, &mut out);
        check_options(&c["options"], &at, &mut out);
    }
    out
}

/// One preflight request: what was sent and the status that came back.
fn status(agent: &Agent, url: &str, headers: &[(&str, &str)], body: &str) -> Result<u16, String> {
    let mut req = agent.post(url).header("Content-Type", "application/json");
    for (k, v) in headers {
        req = req.header(*k, *v);
    }
    match req.send(body) {
        Ok(r) => Ok(r.status().as_u16()),
        Err(ureq::Error::Timeout(_)) => Err("the endpoint did not answer in time".into()),
        Err(_) => {
            Err("the endpoint cannot be reached (is the bot running and the tunnel up?)".into())
        }
    }
}

/// Checks a running endpoint the way Discord does before it accepts the URL: an unsigned
/// ping and a ping with a wrong signature must both be refused with 401. It needs no key
/// and sends nothing secret. Returns one line per check, or the first failure.
pub fn endpoint(url: &str) -> Result<Vec<String>, String> {
    let https_only = !(url.starts_with("http://127.0.0.1") || url.starts_with("http://localhost"));
    if https_only && !url.starts_with("https://") {
        return Err(
            "the URL must start with https:// (Discord calls the endpoint over HTTPS)".into(),
        );
    }
    let agent: Agent = Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(15)))
        .max_redirects(0)
        .https_only(https_only)
        .http_status_as_error(false)
        .user_agent("labs-discord-bot-preflight")
        .build()
        .into();
    let ping = r#"{"type":1}"#;
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
        .to_string();
    let wrong = "0".repeat(128);
    let cases: [(&str, Vec<(&str, &str)>); 2] = [
        ("unsigned ping", vec![]),
        (
            "ping with a wrong signature",
            vec![
                ("X-Signature-Ed25519", wrong.as_str()),
                ("X-Signature-Timestamp", ts.as_str()),
            ],
        ),
    ];
    let mut lines = Vec::new();
    for (what, headers) in &cases {
        let got = status(&agent, url, headers, ping)?;
        if got != 401 {
            return Err(format!(
                "{what}: the endpoint answered {got}, not 401; Discord will refuse this URL \
                 (wrong path, another server behind the tunnel, or no signature check)"
            ));
        }
        lines.push(format!("ok: {what} refused with 401"));
    }
    Ok(lines)
}
