//! The entries of Tidy history (CamCraftLabs#989): `tidy` reads the design, keeps the plan and
//! shows it in the panel without changing anything; `tidy_apply` applies the kept plan when the
//! timeline is still the one it was made for, then checks that every body is as it was. A run is
//! one undo step, and a run that fails is taken back whole. Everything it calls is tested
//! natively in tidy.rs and tidy_check.rs.
//! Provenance: our own code against SolidCraft's WIT and command schemas (Apache-2.0),
//! v0.67.0 to v0.68.0.

use super::craft::plugin::types::PluginError;
use super::craft::plugin::{ui, user_storage};
use super::{run, to_wit};
use crate::panel::{self, PANEL};
use crate::text::{t, tf};
use crate::tidy::{self, MAX_TIDY};
use crate::tidy_check::{self, KEY};
use serde_json::{Value, json};

/// The design's timeline and bodies; `measure` measures each body.
fn inspect(measure: bool) -> Result<Value, PluginError> {
    run(
        "document.inspect",
        &json!({"timeline": "summary", "bodies": true, "measure": measure}),
    )
}

/// Clears the panel and shows the Tidy history table with `status`.
fn draw(rows: &[(String, String)], status: &str) -> Result<(), PluginError> {
    ui::clear_data(PANEL)?;
    ui::set_data(PANEL, &to_wit(panel::tidy_cells(rows, status)))?;
    ui::show_panel(PANEL, true)
}

fn refused(status: String) -> Result<Value, PluginError> {
    draw(&[], &status)?;
    Ok(json!({"done": false, "status": status}))
}

/// The preview: reads the design, keeps the plan for `tidy_apply` and shows it.
pub fn preview(document: Option<&str>) -> Result<Value, PluginError> {
    let doc = inspect(false)?;
    let steps = tidy::steps(&doc);
    let calls = match tidy::inspect_calls(&steps) {
        Ok(c) => c,
        Err(n) => {
            let (n, max) = (n.to_string(), MAX_TIDY.to_string());
            return refused(tf("tidy.error.too_many", &[("n", &n), ("max", &max)]));
        }
    };
    // A step SolidCraft cannot describe keeps its name and joins no folder by its own body.
    let details: Vec<Value> = calls
        .iter()
        .filter_map(|c| run("timeline.inspect", c).ok())
        .collect();
    let plan = tidy::plan(&doc, &details);
    let sig = tidy_check::signature(&doc);
    let Some(record) = tidy_check::record(&plan, &sig, document) else {
        let (n, max) = (
            (plan.renames.len() + plan.folders.len()).to_string(),
            MAX_TIDY.to_string(),
        );
        return refused(tf("tidy.error.too_many", &[("n", &n), ("max", &max)]));
    };
    user_storage::set(KEY, &record.to_string())?;
    let status = tidy_check::preview_status(&plan);
    draw(&tidy_check::rows(&plan), &status)?;
    let mut reply = tidy_check::plan_json(&plan);
    reply["status"] = json!(status);
    reply["applied"] = json!(false);
    Ok(reply)
}

/// Apply: the kept plan, on the timeline it was made for; refused, with the reason, when there
/// is none or the timeline changed. Fails (and SolidCraft takes the run back) when a body
/// changed shape.
pub fn apply(document: Option<&str>) -> Result<Value, PluginError> {
    let Some(kept) = user_storage::get(KEY)?.and_then(|t| serde_json::from_str::<Value>(&t).ok())
    else {
        return refused(t("tidy.error.not_previewed"));
    };
    let before = inspect(true)?;
    let Some(plan) = tidy_check::load(&kept, &tidy_check::signature(&before), document) else {
        return refused(t("tidy.error.changed"));
    };
    for (command, args) in tidy_check::calls(&plan) {
        run(command, &args)?;
    }
    let after = inspect(true)?;
    if let Err(why) = tidy_check::same_bodies(&before, &after) {
        return Err(PluginError::Unsupported(tf(
            "tidy.error.shape",
            &[("why", &why)],
        )));
    }
    user_storage::remove(KEY)?;
    let status = tidy_check::applied_status(&plan);
    draw(&[], &status)?;
    Ok(json!({
        "applied": true,
        "renamed": plan.renames.len(),
        "folders": plan.folders.len(),
        "status": status,
    }))
}
