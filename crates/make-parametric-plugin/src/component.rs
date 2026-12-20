//! The glue to SolidCraft's plugin contract: the entries `scan`, `apply`, `tick` and `rename`,
//! and the panel's declarations (component/describe.rs). Only the WebAssembly build has it;
//! everything it calls is tested natively in the other modules. The WIT file is the
//! machinability plugin's copy of SolidCraft's (crates/machinability-plugin/wit), world
//! `panel-plugin`.
//! Provenance: our own code against SolidCraft's WIT (Apache-2.0), commands as of v0.67.0.

wit_bindgen::generate!({ path: "../machinability-plugin/wit", world: "panel-plugin", generate_all });

use crate::group::Group;
use crate::panel::{self, PANEL};
use crate::plan::{self, Refusal};
use crate::text::{t, tf};
use crate::{scan, state};
use craft::plugin::types::{Datum, FieldFailure, PluginError, Value as WitValue};
use craft::plugin::{commands, design_state, forms, ui, user_storage};
use serde_json::{Value, json};

struct Plugin;

fn invalid(field: &str, reason: impl ToString) -> PluginError {
    PluginError::InvalidInput(FieldFailure {
        field: field.into(),
        reason: reason.to_string(),
    })
}

fn run(command: &str, args: &Value) -> Result<Value, PluginError> {
    let reply = commands::run(command, &args.to_string())?;
    serde_json::from_str(&reply).map_err(|e| invalid(command, format!("reply: {e}")))
}

// `fn to_wit`: the panel's cells as `ui.set-data` takes them (shared, CamCraftLabs#575).
plugin_panel::wit_data!();

/// The id of the open design (SolidCraft's design token), which the kept record names.
fn document() -> Result<Option<String>, PluginError> {
    let token: Value = serde_json::from_str(&design_state::get_token()?).unwrap_or(Value::Null);
    Ok(token
        .get("document_id")
        .and_then(Value::as_str)
        .map(String::from))
}

/// The design's replies: `document.inspect`, the detail calls and `parameters.list`.
fn read_design() -> Result<(Value, Vec<Value>, Value), PluginError> {
    let doc = run("document.inspect", &json!({"timeline": "summary"}))?;
    let features = scan::features(&doc);
    if features.len() > crate::MAX_FEATURES {
        let max = crate::MAX_FEATURES.to_string();
        return Err(PluginError::Unsupported(tf(
            "error.too_many",
            &[("max", &max)],
        )));
    }
    let details = crate::detail_calls(&features)
        .iter()
        .map(|(command, args)| run(command, args))
        .collect::<Result<Vec<_>, _>>()?;
    let list = run("parameters.list", &json!({}))?;
    Ok((doc, details, list))
}

/// The groups of the design's replies. Refused before any write when the design is too large to
/// list or to keep (CamCraftLabs#798).
fn checked(doc: &Value, details: &[Value], list: &Value) -> Result<Vec<Group>, PluginError> {
    crate::scan_checked(doc, details, list, document()?.as_deref())
        .map_err(PluginError::Unsupported)
}

/// The design read now: its groups and every parameter name it has.
fn scan_design() -> Result<Scanned, PluginError> {
    let (doc, details, list) = read_design()?;
    let groups = checked(&doc, &details, &list)?;
    Ok((groups, scan::taken_names(&list)))
}

/// What the panel keeps for the open design, if it kept anything (CamCraftLabs#799: a record of
/// another design is none).
fn kept() -> Result<Option<Vec<state::Kept>>, PluginError> {
    let document = document()?;
    Ok(user_storage::get(state::KEY)?
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
        .and_then(|v| state::load_in(&v, document.as_deref())))
}

fn keep(groups: &[Group]) -> Result<(), PluginError> {
    let record = state::save_in(groups, document()?.as_deref());
    user_storage::set(state::KEY, &record.to_string())
}

/// The groups of the design and every parameter name it has.
type Scanned = (Vec<Group>, Vec<String>);

/// The groups the panel shows, with its ticks and names, read again from the design; a
/// refusal when nothing was scanned or the design changed since.
fn shown() -> Result<Result<Scanned, Refusal>, PluginError> {
    let Some(kept) = kept()? else {
        return Ok(Err(Refusal::NotScanned));
    };
    let (fresh, taken) = scan_design()?;
    Ok(state::merge(fresh, &kept)
        .map(|g| (g, taken))
        .ok_or(Refusal::Stale))
}

/// Clears the panel and draws `groups` with `status`.
fn draw(groups: &[Group], status: &str) -> Result<(), PluginError> {
    ui::clear_data(PANEL)?;
    ui::set_data(PANEL, &to_wit(panel::cells(groups, status)))?;
    ui::show_panel(PANEL, true)
}

/// Writes `status` over the status line and leaves the rows as they are.
fn say(status: &str) -> Result<Value, PluginError> {
    ui::set_data(PANEL, &to_wit(panel::status_cells(status)))?;
    Ok(json!({"done": false, "status": status}))
}

fn scan_entry() -> Result<Value, PluginError> {
    let (doc, details, list) = read_design()?;
    let groups = checked(&doc, &details, &list)?;
    let skipped = crate::skipped_replies(&doc, &details, &list);
    keep(&groups)?;
    let reply = crate::scan_reply(&groups, &skipped);
    draw(&groups, &panel::scanned(&groups))?;
    Ok(reply)
}

/// A click on a group's row: ticks or unticks it.
fn tick(params: &Value) -> Result<Value, PluginError> {
    let Some(row) = panel::event_row(params) else {
        return say(&t("status.no_row"));
    };
    let mut groups = match shown()? {
        Ok((g, _)) => g,
        Err(r) => return say(&r.text()),
    };
    let Some(g) = groups.iter_mut().find(|g| g.id == row) else {
        return say(&Refusal::NoGroup(row).text());
    };
    g.ticked = !g.ticked;
    let key = if g.ticked {
        "status.ticked"
    } else {
        "status.unticked"
    };
    let (status, reply) = (
        tf(key, &[("name", &g.name)]),
        json!({"group": g.id, "ticked": g.ticked}),
    );
    keep(&groups)?;
    draw(&groups, &status)?;
    Ok(reply)
}

/// Rename: from the panel it opens a small form for the clicked group; a direct call (the form,
/// an agent) gives the group its new name.
fn rename(params: &Value) -> Result<Value, PluginError> {
    if panel::is_panel_event(params) {
        let Some(row) = panel::event_row(params) else {
            return say(&t("status.no_row"));
        };
        let groups = match shown()? {
            Ok((g, _)) => g,
            Err(r) => return say(&r.text()),
        };
        let Some(g) = groups.iter().find(|g| g.id == row) else {
            return say(&Refusal::NoGroup(row).text());
        };
        forms::open(
            "rename",
            &json!({"group": g.id, "name": g.name}).to_string(),
        )?;
        return Ok(json!({"opened": "rename", "group": g.id}));
    }
    let text = |k: &str| params.get(k).and_then(Value::as_str).map(str::trim);
    let (Some(id), Some(name)) = (text("group"), text("name")) else {
        return Err(invalid("name", t("status.no_row")));
    };
    let (mut groups, taken) = shown()?.map_err(|r| invalid("group", r.text()))?;
    plan::check_name(name, id, &groups, &taken).map_err(|r| invalid("name", r.text()))?;
    let g = groups
        .iter_mut()
        .find(|g| g.id == id)
        .ok_or_else(|| invalid("group", Refusal::NoGroup(id.into()).text()))?;
    let status = tf("status.renamed", &[("old", &g.name), ("name", name)]);
    g.name = name.to_string();
    keep(&groups)?;
    draw(&groups, &status)?;
    Ok(json!({"group": id, "name": name}))
}

/// Apply: makes the chosen groups parameters and sets their inputs to them, then shows the
/// scan of the design as it is now.
fn apply(params: &Value) -> Result<Value, PluginError> {
    let from_panel = panel::is_panel_event(params);
    let (groups, taken) = if from_panel {
        match shown()? {
            Ok(x) => x,
            Err(r) => return say(&r.text()),
        }
    } else {
        // A direct call keeps the panel's names while the panel's scan is current, and is
        // refused when it is not (CamCraftLabs#799); with nothing kept it takes a fresh scan.
        let (fresh, taken) = scan_design()?;
        let groups = state::for_direct(fresh, kept()?.as_deref())
            .map_err(|r| invalid("groups", r.text()))?;
        (groups, taken)
    };
    let refuse = |r: Refusal| -> Result<Value, PluginError> {
        if from_panel {
            say(&r.text())
        } else {
            Err(invalid("groups", r.text()))
        }
    };
    let chosen = if from_panel {
        Ok(groups
            .iter()
            .filter(|g| g.ticked)
            .map(|g| (g.id.clone(), g.name.clone()))
            .collect())
    } else {
        plan::chosen(params, &groups)
    };
    let p = match chosen.and_then(|c| plan::plan(&c, &groups, &taken)) {
        Ok(p) => p,
        Err(r) => return refuse(r),
    };
    for add in &p.adds {
        run("parameters.add", add)?;
    }
    run("parameters.change", &p.change)?;
    let (after, _) = scan_design()?;
    keep(&after)?;
    let (n, inputs) = (p.made.len().to_string(), p.inputs().to_string());
    let status = tf("status.applied", &[("params", &n), ("inputs", &inputs)]);
    draw(&after, &status)?;
    Ok(json!({
        "applied": true,
        "parameters": p.made.iter().map(|(name, n)| json!({"name": name, "inputs": n}))
            .collect::<Vec<_>>(),
        "inputs": p.inputs(),
        "status": status,
        "left": after.len(),
    }))
}

impl exports::craft::plugin::entry::Guest for Plugin {
    fn execute(entry: String, params: String) -> Result<String, PluginError> {
        let p: Value = serde_json::from_str(&params).map_err(|e| invalid("params", e))?;
        let reply = match entry.as_str() {
            "scan" => scan_entry(),
            "apply" => apply(&p),
            "tick" => tick(&p),
            "rename" => rename(&p),
            _ => return Err(invalid("entry", entry)),
        }?;
        Ok(reply.to_string())
    }
}

mod describe;

export!(Plugin);
