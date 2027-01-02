//! The `check-mold` entry, for other plugins (CamCraftLabs#961): a look at a silicone mold as it
//! is built in the design, for the plugin that built it. It takes the bodies by name (the
//! master, the pieces of silicone, the rigid inserts, the halves of the shell with the way each
//! comes off, and the part with its shrinkage) and gives back what `mold finished` and
//! `mold shell` measure: the thinnest silicone, the silicone to an opening, the inserts, the
//! scale of the master, and whether each half of the shell comes off. Like `check-part` it writes
//! no file, keeps no settings, shows no panel and changes nothing; what it refuses comes back as
//! a normal reply (`checked: false`).
//! Provenance: our own contract (docs/tools/moldability-reply.md); the measures are the `mold`
//! crate's `finished` and `shell`.

use crate::text::{t, tf};
use machinability::brep::Brep;
use machinability::geom::V;
use mold::finished::{Body, Mold, finished};
use mold::shell::{Half, shell};
use serde_json::{Value, json};
use std::collections::BTreeMap;

/// What a call asks for.
#[derive(Debug, Clone, PartialEq)]
pub struct Wanted {
    pub master: String,
    pub silicone: Vec<String>,
    pub inserts: Vec<String>,
    /// The halves of the shell in the order in which they come off, each with its way off when
    /// the caller gives one.
    pub shell: Vec<(String, Option<V>)>,
    /// The part as it should come out, with the shrinkage in per cent (below 0: it grows).
    pub part: Option<(String, f64)>,
}

fn names(params: &Value, key: &str) -> Result<Vec<String>, String> {
    match params.get(key) {
        None | Some(Value::Null) => Ok(Vec::new()),
        Some(v) => v
            .as_array()
            .and_then(|a| a.iter().map(|b| b.as_str().map(String::from)).collect())
            .ok_or_else(|| tf("error.check_mold.names", &[("field", &key)])),
    }
}

fn name(params: &Value, key: &str) -> Result<Option<String>, String> {
    match params.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(v) => {
            let text = v.as_str().map(str::trim).filter(|x| !x.is_empty());
            let text = text.ok_or_else(|| tf("error.check_part.text", &[("field", &key)]))?;
            Ok(Some(text.to_string()))
        }
    }
}

/// Reads the parameters: `master` (a body name, needed), `silicone`, `inserts` and `shell` (lists
/// of body names), `shell_pulls` (one direction for each half, as `check` takes a pull; left out:
/// the best of the axes), `part` and `shrink` (together).
pub fn wanted(params: &Value) -> Result<Wanted, String> {
    let master = name(params, "master")?.ok_or(t("error.check_mold.master"))?;
    let halves = names(params, "shell")?;
    let pulls = names(params, "shell_pulls")?;
    if !pulls.is_empty() && pulls.len() != halves.len() {
        return Err(t("error.check_mold.pulls").into());
    }
    let pull = |k: usize| {
        pulls
            .get(k)
            .map(|p| mold::settings::parse_pull(p))
            .transpose()
    };
    let shell = halves
        .into_iter()
        .enumerate()
        .map(|(k, half)| Ok((half, pull(k)?)))
        .collect::<Result<_, String>>()?;
    let shrink = match params.get("shrink") {
        None | Some(Value::Null) => None,
        Some(v) => Some(
            v.as_f64()
                .filter(|x| x.is_finite())
                .ok_or_else(|| tf("error.number", &[("field", &"shrink")]))?,
        ),
    };
    let part = match (name(params, "part")?, shrink) {
        (Some(part), Some(pct)) => Some((part, pct)),
        (None, None) => None,
        _ => return Err(t("error.check_mold.pair").into()),
    };
    Ok(Wanted {
        master,
        silicone: names(params, "silicone")?,
        inserts: names(params, "inserts")?,
        shell,
        part,
    })
}

impl Wanted {
    /// Every body that the call names, each once, in the order of the parameters.
    pub fn bodies(&self) -> Vec<String> {
        let mut out = vec![self.master.clone()];
        let rest = self.silicone.iter().chain(&self.inserts);
        let rest = rest.chain(self.shell.iter().map(|(name, _)| name));
        for name in rest.chain(self.part.iter().map(|(name, _)| name)) {
            if !out.contains(name) {
                out.push(name.clone());
            }
        }
        out
    }
}

/// The first body of `asked` that `design` does not have.
pub fn missing(asked: &[String], design: &[String]) -> Result<(), String> {
    match asked.iter().find(|b| !design.contains(b)) {
        Some(b) => Err(tf("error.check_part.no_such_body", &[("body", b)])),
        None => Ok(()),
    }
}

fn severity(f: &findings::Finding) -> String {
    plugin_panel::severity_id(&f.severity)
}

fn finding(f: &findings::Finding) -> Value {
    json!({
        "rule_id": f.rule_id,
        "severity": severity(f),
        "what": f.what,
        "where": f.location.detail,
        "body": f.location.file,
        "measured": f.why.measured,
        "limit": f.why.limit,
        "fix": f.suggestions.first().map(|s| s.fix.clone()),
    })
}

/// The look at the mold, with each body as it was read. The volumes are of meshes, so the scale
/// of the master is judged with the wider limit of `mold finished`.
pub fn check(w: &Wanted, read: &BTreeMap<String, Brep>) -> Result<Value, String> {
    found(w, read).map(|(reply, _)| reply)
}

/// [`check`] with its findings, for the check of the part that stands beside the mold.
pub fn found(
    w: &Wanted,
    read: &BTreeMap<String, Brep>,
) -> Result<(Value, Vec<findings::Finding>), String> {
    let body = |name: &String| -> Result<Body, String> {
        let brep = read.get(name);
        let mut brep = brep
            .cloned()
            .ok_or_else(|| tf("error.check_part.no_such_body", &[("body", name)]))?;
        // Not a volume of exact surfaces: `finished` then takes it from the mesh and says so.
        brep.volume = 0.0;
        Ok(Body {
            name: name.clone(),
            brep,
        })
    };
    let all = |list: &[String]| list.iter().map(body).collect::<Result<Vec<_>, _>>();
    let rules = mold::rules::rules()?;
    let mold = Mold {
        master: body(&w.master)?,
        silicone: all(&w.silicone)?,
        inserts: all(&w.inserts)?,
        part: match &w.part {
            Some((name, pct)) => Some((body(name)?, *pct)),
            None => None,
        },
    };
    let done = finished(&rules, &mold)?;
    let mut found: Vec<&findings::Finding> = done.report.findings.iter().collect();
    let halves = w
        .shell
        .iter()
        .map(|(name, pull)| {
            Ok(Half {
                body: body(name)?,
                pull: *pull,
            })
        })
        .collect::<Result<Vec<_>, String>>()?;
    // The shell is looked at only when the design has one.
    let off = match halves.is_empty() {
        true => None,
        false => Some(shell(&rules, &mold.silicone, &halves)?),
    };
    found.extend(off.iter().flat_map(|s| &s.report.findings));
    found.sort_by_key(|f| f.severity);
    let owned: Vec<findings::Finding> = found.iter().map(|f| (*f).clone()).collect();
    let rating = mold::score::rate(&owned, &mold::score::weights()?);
    let reply = json!({
        "schema": crate::reply::SCHEMA,
        "checked": true,
        "rating": rating,
        "finding_count": owned.len(),
        "findings": owned.iter().map(finding).collect::<Vec<_>>(),
        "silicone": done.silicone,
        "inserts": done.inserts,
        "scale": done.scale,
        "shell": off.map(|s| s.halves),
    });
    Ok((reply, owned))
}
