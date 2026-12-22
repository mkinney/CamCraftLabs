//! The glue to SolidCraft's plugin contract: the entries `scan`, `apply`, `tick` and `rename`,
//! Tidy history's `tidy` and `tidy-apply` (component/tidy.rs), and the panel's declarations
//! (component/describe.rs). Only the WebAssembly build has it;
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

/// The id of the open design (SolidCraft's design token), which the kept record names. It is read
/// once per run (one host call) and handed to what needs it, so that an Apply stays within its
/// [`crate::manifest::HOST_CALLS`].
fn document() -> Result<Option<String>, PluginError> {
    let token: Value = serde_json::from_str(&design_state::get_token()?).unwrap_or(Value::Null);
    Ok(token
        .get("document_id")
        .and_then(Value::as_str)
        .map(String::from))
}

/// What does not change when an Apply sets inputs: `document.inspect` and the detail calls.
type Read = (Value, Vec<Value>);

/// Every parameter of the design, as one `parameters.list` reply. It is asked for by source:
/// SolidCraft gives a plugin no reply over 1 MiB, and the whole list of a large design is.
fn read_parameters() -> Result<Value, PluginError> {
    let replies = scan::SOURCES
        .iter()
        .map(|s| run("parameters.list", &json!({"filter": s})))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(scan::joined(&replies))
}

/// Reads the design: [`Read`] and the parameters.
fn read_design() -> Result<(Read, Value), PluginError> {
    let doc = run(
        "document.inspect",
        &json!({"timeline": "summary", "bodies": false, "sketch_counts": true}),
    )?;
    if scan::features(&doc).len() > crate::MAX_FEATURES {
        let max = crate::MAX_FEATURES.to_string();
        return Err(PluginError::Unsupported(tf(
            "error.too_many",
            &[("max", &max)],
        )));
    }
    // A sketch or feature that SolidCraft does not evaluate has no details: the scan goes on, and
    // lists its numbers as not read.
    let details = crate::detail_calls(&doc)
        .iter()
        .filter_map(|(command, args)| run(command, args).ok())
        .collect();
    Ok(((doc, details), read_parameters()?))
}

/// The groups of the design's replies for the design `document`. Refused before any write when
/// the design is too large to list or to keep (CamCraftLabs#798).
fn checked(
    doc: &Value,
    details: &[Value],
    list: &Value,
    document: Option<&str>,
) -> Result<Vec<Group>, PluginError> {
    crate::scan_checked(doc, details, list, document).map_err(PluginError::Unsupported)
}

/// The design read now: its groups and every parameter name it has, and what was read.
fn scan_design(document: Option<&str>) -> Result<(Scanned, Read), PluginError> {
    let (read, list) = read_design()?;
    let groups = checked(&read.0, &read.1, &list, document)?;
    Ok(((groups, scan::taken_names(&list)), read))
}

/// What the panel keeps for the open design `document`, if it kept anything (CamCraftLabs#799: a
/// record of another design is none).
fn kept(document: Option<&str>) -> Result<Option<state::Kept>, PluginError> {
    Ok(user_storage::get(state::KEY)?
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
        .and_then(|v| state::load_in(&v, document)))
}

/// Keeps the panel's record of `groups` for the design `document`. Ticks and names that the user
/// changed make the record grow (CamCraftLabs#742); one over SolidCraft's user storage is refused
/// with the plugin's reason (CamCraftLabs#798), and an Apply that ends here is rolled back whole.
fn keep(groups: &[Group], document: Option<&str>) -> Result<(), PluginError> {
    if !state::fits(groups, document) {
        let max = crate::MAX_INPUTS.to_string();
        return Err(PluginError::Unsupported(tf(
            "error.too_large",
            &[("max", &max)],
        )));
    }
    let record = state::save_in(groups, document);
    user_storage::set(state::KEY, &record.to_string())
}

/// The groups of the design and every parameter name it has.
type Scanned = (Vec<Group>, Vec<String>);

/// The groups the panel shows, with its ticks and names, read again from the design; a
/// refusal when nothing was scanned or the design changed since.
fn shown(document: Option<&str>) -> Result<Result<(Scanned, Read), Refusal>, PluginError> {
    let Some(kept) = kept(document)? else {
        return Ok(Err(Refusal::NotScanned));
    };
    let ((fresh, taken), read) = scan_design(document)?;
    Ok(state::merge(fresh, &kept)
        .map(|g| ((g, taken), read))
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

fn scan_entry(document: Option<&str>) -> Result<Value, PluginError> {
    let ((doc, details), list) = read_design()?;
    let groups = checked(&doc, &details, &list, document)?;
    let skipped = crate::skipped_replies(&doc, &details, &list);
    keep(&groups, document)?;
    let reply = crate::scan_reply(&groups, &skipped);
    draw(&groups, &panel::scanned(&groups))?;
    Ok(reply)
}

/// A click on a group's row: ticks or unticks it.
fn tick(params: &Value, document: Option<&str>) -> Result<Value, PluginError> {
    let Some(row) = panel::event_row(params) else {
        return say(&t("status.no_row"));
    };
    let mut groups = match shown(document)? {
        Ok(((g, _), _)) => g,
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
    keep(&groups, document)?;
    draw(&groups, &status)?;
    Ok(reply)
}

/// Rename: from the panel it opens a small form for the clicked group; a direct call (the form,
/// an agent) gives the group its new name.
fn rename(params: &Value, document: Option<&str>) -> Result<Value, PluginError> {
    if panel::is_panel_event(params) {
        let Some(row) = panel::event_row(params) else {
            return say(&t("status.no_row"));
        };
        let groups = match shown(document)? {
            Ok(((g, _), _)) => g,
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
    let ((mut groups, taken), _) = shown(document)?.map_err(|r| invalid("group", r.text()))?;
    plan::check_name(name, id, &groups, &taken).map_err(|r| invalid("name", r.text()))?;
    let g = groups
        .iter_mut()
        .find(|g| g.id == id)
        .ok_or_else(|| invalid("group", Refusal::NoGroup(id.into()).text()))?;
    let status = tf("status.renamed", &[("old", &g.name), ("name", name)]);
    g.name = name.to_string();
    keep(&groups, document)?;
    draw(&groups, &status)?;
    Ok(json!({"group": id, "name": name}))
}

/// Apply: makes the chosen groups parameters (as many as [`plan::first`] takes) and sets
/// their inputs to them, then shows the scan of the design as it is now.
fn apply(params: &Value, document: Option<&str>) -> Result<Value, PluginError> {
    let from_panel = panel::is_panel_event(params);
    let ((groups, taken), read) = if from_panel {
        match shown(document)? {
            Ok(x) => x,
            Err(r) => return say(&r.text()),
        }
    } else {
        // A direct call keeps the panel's names while the panel's scan is current, and is
        // refused when it is not (CamCraftLabs#799); with nothing kept it takes a fresh scan.
        let ((fresh, taken), read) = scan_design(document)?;
        let groups = state::for_direct(fresh, kept(document)?.as_ref())
            .map_err(|r| invalid("groups", r.text()))?;
        ((groups, taken), read)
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
    let (p, left) = match chosen.and_then(|c| {
        let (now, left) = plan::first(&c, &groups);
        plan::plan(now, &groups, &taken).map(|p| (p, left))
    }) {
        Ok(x) => x,
        Err(r) => return refuse(r),
    };
    for add in &p.adds {
        run("parameters.add", add)?;
    }
    for change in &p.changes {
        run("parameters.change", change)?;
    }
    let list = read_parameters()?;
    let mut after = crate::scan_replies(&read.0, &read.1, &list);
    state::carry(&mut after, &groups, &scan::taken_names(&list));
    keep(&after, document)?;
    let status = plan::applied_text(&p, left);
    draw(&after, &status)?;
    Ok(json!({
        "applied": true,
        "parameters": p.made.iter().map(|(name, n)| json!({"name": name, "inputs": n}))
            .collect::<Vec<_>>(),
        "inputs": p.inputs(),
        "status": status,
        "left": after.len(),
        "not_applied": left,
    }))
}

impl exports::craft::plugin::entry::Guest for Plugin {
    fn execute(entry: String, params: String) -> Result<String, PluginError> {
        let p: Value = serde_json::from_str(&params).map_err(|e| invalid("params", e))?;
        // The design token, once per run (CamCraftLabs#799).
        let document = document()?;
        let document = document.as_deref();
        let reply = match entry.as_str() {
            "scan" => scan_entry(document),
            "apply" => apply(&p, document),
            "tick" => tick(&p, document),
            "rename" => rename(&p, document),
            "tidy" => tidy::preview(document),
            "tidy-apply" => tidy::apply(document),
            _ => return Err(invalid("entry", entry)),
        }?;
        Ok(reply.to_string())
    }
}

mod describe;
mod tidy;

export!(Plugin);
