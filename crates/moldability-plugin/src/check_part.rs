//! The `check-part` entry, for other plugins: the mold check of chosen bodies with the caller's
//! own numbers. It writes no file, keeps no settings and shows no panel, so it runs under the empty
//! file scope that SolidCraft gives a nested `plugin.run`, and leaves the user's own check alone.
//! What Moldability itself refuses comes back as a normal reply (`checked: false`), because a
//! failed call ends the caller's run before SolidCraft 0.71.
//! Provenance: our own contract (docs/tools/moldability-reply.md).

use crate::direct::{self, Listed};
use crate::text::{t, tf};
use crate::{Checked, options};
use machinability_plugin::Memory;
use serde_json::{Value, json};

/// What a call asks for.
pub struct Wanted {
    pub settings: mold::Settings,
    /// The bodies to check; empty: all of the design.
    pub bodies: Vec<String>,
}

/// Reads the parameters: `process`, `material`, `pull` and `side_actions` as `check` takes them,
/// `parting` as the exact coordinate of the plane along the pull (below zero too; left out: the
/// default plane), `bodies`, a list of names, and for the process `resin-silicone` the fields of
/// a silicone mold (silicone.rs).
pub fn wanted(params: &Value) -> Result<Wanted, String> {
    let mut asked = json!({});
    for key in ["process", "material", "pull", "side_actions"] {
        match params.get(key) {
            None | Some(Value::Null) => {}
            Some(v) if v.is_string() => asked[key] = v.clone(),
            Some(_) => return Err(tf("error.check_part.text", &[("field", &key)])),
        }
    }
    // The fields of a silicone mold (CamCraftLabs#961), as the dialog has them.
    for key in crate::silicone::FIELDS {
        if let Some(v) = params.get(key).filter(|v| !v.is_null()) {
            asked[key] = v.clone();
        }
    }
    let mut settings = options::settings(&asked)?;
    settings.parting = match params.get("parting") {
        None | Some(Value::Null) => None,
        Some(v) => Some(
            v.as_f64()
                .filter(|h| h.is_finite())
                .ok_or_else(|| tf("error.number", &[("field", &"parting")]))?,
        ),
    };
    let bodies = match params.get("bodies") {
        None | Some(Value::Null) => Vec::new(),
        Some(v) => v
            .as_array()
            .and_then(|a| a.iter().map(|b| b.as_str().map(String::from)).collect())
            .ok_or(t("error.check_part.bodies"))?,
    };
    Ok(Wanted { settings, bodies })
}

/// The bodies of `design` that are asked for, or the first one that it does not have.
pub fn chosen(asked: &[String], design: Vec<String>) -> Result<Vec<String>, String> {
    if design.is_empty() {
        return Err(t("error.no_body").into());
    }
    if let Some(b) = asked.iter().find(|b| !design.contains(b)) {
        return Err(tf("error.check_part.no_such_body", &[("body", b)]));
    }
    Ok(if asked.is_empty() {
        design
    } else {
        asked.to_vec()
    })
}

/// Refuses `count` bodies to check when they are too many, the copies left out before: three host
/// calls each and one for the components, and more would pass SolidCraft's 256 calls of one run.
pub fn at_most(count: usize) -> Result<(), String> {
    let most = crate::MAX_NAMED_BODIES;
    if count > most {
        let named: [(&str, &dyn std::fmt::Display); 2] = [("count", &count), ("most", &most)];
        return Err(tf("error.check_part.many", &named));
    }
    Ok(())
}

/// The draft that the check asked for with `s`, in degrees: the limits of the rules, raised to the
/// material's own least draft. Null for a process other than injection molding, whose rules
/// have their own draft.
pub fn draft_used(s: &mold::Settings) -> Result<Value, String> {
    if s.process != "injection" {
        return Ok(Value::Null);
    }
    let (_, material) = mold::material::lookup(&s.material)?;
    let needs = mold::draft::Needs::of(&mold::rules::rules()?, s, &material)?;
    Ok(json!({"outside_deg": needs.outside, "inside_deg": needs.inside}))
}

/// The most findings of a reply, the most face names of a finding, and the most bytes of all
/// findings: SolidCraft ends a run whose reply is over 1 MiB, the caller's too.
const MOST_FINDINGS: usize = 100;
const MOST_NAMES: usize = 50;
const MOST_BYTES: usize = 512 * 1024;

/// Keeps the worst findings of `reply` (they come worst first) within the limits, and says how many
/// are left out. Without a panel a finding has no row to click, and no hints are asked for.
pub fn shorten(reply: &mut Value) {
    reply["hints"] = json!([]);
    let Some(all) = reply["findings"].as_array_mut() else {
        return;
    };
    let (found, mut bytes, mut kept) = (all.len(), 0, 0);
    for f in all.iter_mut().take(MOST_FINDINGS) {
        f["row"] = Value::Null;
        if let Some(names) = f["faces"].as_array_mut() {
            names.truncate(MOST_NAMES);
        }
        bytes += f.to_string().len();
        if bytes > MOST_BYTES {
            break;
        }
        kept += 1;
    }
    all.truncate(kept);
    reply["finding_count"] = json!(kept);
    reply["findings_left_out"] = json!(found - kept);
}

/// The check of the bodies as SolidCraft lists them, each with the chord of its mesh.
pub fn check(
    s: &mold::Settings,
    bodies: &[String],
    listed: &[(Listed, f64)],
    memory: Option<Memory>,
) -> Result<Checked, String> {
    // Only the check for a silicone mold can do without the faces (whole.rs).
    let (brep, whole) = match mold::silicone_check::is_silicone_check(&s.process) {
        true => crate::whole::or_whole(listed)?,
        false => (direct::brep(listed)?, false),
    };
    let faces: Vec<Value> = listed.iter().map(|(l, _)| l.faces.clone()).collect();
    let mut checked = crate::check_brep(&brep, s, &[], bodies, &faces, memory)?;
    // Without a panel the reply alone says which parts of the check could not run.
    checked.panel.steps.open = crate::steps::open::open(&checked.check, s)?;
    if whole {
        crate::whole::tell(&mut checked);
    }
    checked.reply["open"] = json!(checked.panel.steps.open);
    shorten(&mut checked.reply);
    checked.reply["checked"] = json!(true);
    checked.reply["draft_used"] = draft_used(s)?;
    Ok(checked)
}
