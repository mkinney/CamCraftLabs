//! What the local rehearsal sends (see `rehearse`): one signed interaction for each registered
//! command, in the form Discord sends it, and the three refusals of the test-server guide
//! (docs/discord-test-server.md, "What a good run shows"). The sample files are the ones of
//! the bot's own tests. Our own code.

use std::collections::BTreeSet;

use serde_json::{Value, json};

use crate::{MAX_BYTES, commands};

/// A small program from the nc-lint tests: one Haas NGC finding (a whole X value).
pub(crate) const PROGRAM: &str = "%\nO0001\nG90 G54\nG01 X10 Y5. F100.\nM30\n%\n";
/// A small project from the audit tests: one finding (a stepdown longer than the flutes).
pub(crate) const PROJECT: &str = r#"{"entities":[
  {"kind":"tool","name":"T1","tool":{"kind":"flat","diameter":6.0,"flute_len":10.0,"number":1,"rpm":8000.0,"feed":1000.0,"plunge_feed":300.0,"flutes":3}},
  {"kind":"operation","name":"pocket1","operation":{"tool":"T1","params":{"pocket":{"stepdown":20.0}}}}]}"#;
/// Discord's attachment host; the rehearsal points the downloader at a fake one.
pub(crate) const CDN: &str = "https://cdn.discordapp.com";
/// Placeholders that pass the bot's id and token checks; nothing is sent to Discord.
const APP_ID: &str = "1234567890";
const TOKEN: &str = "rehearsal-token";

/// One step of the rehearsal: the command line as a user types it, and the interaction.
pub(crate) struct Step {
    pub shown: String,
    pub body: Value,
}

fn interaction(n: usize, name: &str, options: Value) -> Value {
    // A user per request, so the per-user rate limit never answers instead.
    json!({ "type": 2, "guild_id": "1", "application_id": APP_ID, "token": TOKEN,
            "member": { "user": { "id": format!("{}", 100 + n) } },
            "data": { "name": name, "options": options } })
}

fn with_file(mut v: Value, url: &str, size: usize, file: &str) -> Value {
    let mut opts = v["data"]["options"].as_array().cloned().unwrap_or_default();
    opts.insert(0, json!({ "name": "file", "value": "a1" }));
    v["data"]["options"] = Value::Array(opts);
    v["data"]["resolved"] = json!({ "attachments": { "a1": {
        "url": url, "size": size, "filename": file } } });
    v
}

fn opts(pairs: &[(&str, Value)]) -> Value {
    Value::Array(
        pairs
            .iter()
            .map(|(k, v)| json!({ "name": k, "value": v }))
            .collect(),
    )
}

fn cdn(file: &str) -> String {
    format!("{CDN}/attachments/1/2/{file}")
}

/// One request for each registered command (both forms of `/support`). `part_len` is the
/// size of the STEP part that the fake CDN serves.
pub(crate) fn plan(part_len: usize) -> Vec<Step> {
    let haas = || opts(&[("control", json!("haas-ngc-mill"))]);
    let list: Vec<(&str, Value)> = vec![
        (
            "/ncfact control:haas-ngc-mill code:G01",
            interaction(
                0,
                "ncfact",
                opts(&[("control", json!("haas-ngc-mill")), ("code", json!("G01"))]),
            ),
        ),
        (
            "/formula rpm surface_speed:200 diameter:10",
            interaction(
                1,
                "formula",
                json!([{ "name": "rpm", "type": 1, "options":
                opts(&[("surface_speed", json!(200.0)), ("diameter", json!(10.0))]) }]),
            ),
        ),
        (
            "/nclint file:prog.nc control:haas-ngc-mill",
            with_file(
                interaction(2, "nclint", haas()),
                &cdn("prog.nc"),
                PROGRAM.len(),
                "prog.nc",
            ),
        ),
        (
            "/machinability file:thin_wall.step",
            with_file(
                interaction(3, "machinability", json!([])),
                &cdn("thin_wall.step"),
                part_len,
                "thin_wall.step",
            ),
        ),
        (
            "/audit file:job.camproj",
            with_file(
                interaction(4, "audit", json!([])),
                &cdn("job.camproj"),
                PROJECT.len(),
                "job.camproj",
            ),
        ),
        (
            "/support post:Haas",
            interaction(5, "support", opts(&[("post", json!("Haas"))])),
        ),
        (
            "/support model:Tormach 770MX",
            interaction(6, "support", opts(&[("model", json!("Tormach 770MX"))])),
        ),
        ("/helpwanted", interaction(7, "helpwanted", json!([]))),
        (
            "/report post:Tormach PathPilot machine:Tormach 770MX x:1.251 y:0.757 bore:0.371 depth:0.099",
            interaction(
                8,
                "report",
                opts(&[
                    ("post", json!("Tormach PathPilot")),
                    ("machine", json!("Tormach 770MX")),
                    ("x", json!(1.251)),
                    ("y", json!(0.757)),
                    ("bore", json!(0.371)),
                    ("depth", json!(0.099)),
                ]),
            ),
        ),
        (
            "/ican-help control:Haas",
            interaction(9, "ican-help", opts(&[("control", json!("Haas"))])),
        ),
    ];
    list.into_iter()
        .map(|(shown, body)| Step {
            shown: shown.into(),
            body,
        })
        .collect()
}

/// The three refusals of the guide: another host, too big, the wrong kind.
pub(crate) fn refusals() -> Vec<(&'static str, Value)> {
    let nclint = |n| interaction(n, "nclint", opts(&[("control", json!("haas-ngc-mill"))]));
    vec![
        (
            "other host",
            with_file(nclint(10), "https://example.com/prog.nc", 40, "prog.nc"),
        ),
        (
            "too big",
            with_file(nclint(11), &cdn("big.nc"), MAX_BYTES + 1, "big.nc"),
        ),
        (
            "wrong kind",
            with_file(
                interaction(12, "audit", json!([])),
                &cdn("a.txt"),
                5,
                "a.txt",
            ),
        ),
    ]
}

/// The registered command names that no step of the plan sends; empty when all are covered.
pub fn uncovered() -> Vec<String> {
    let sent: BTreeSet<String> = plan(0)
        .iter()
        .filter_map(|s| s.body["data"]["name"].as_str().map(String::from))
        .collect();
    commands()
        .as_array()
        .map(|l| {
            l.iter()
                .filter_map(|c| c["name"].as_str())
                .filter(|n| !sent.contains(*n))
                .map(String::from)
                .collect()
        })
        .unwrap_or_default()
}
