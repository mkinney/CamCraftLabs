//! What the plugin gives AI agents and scripts beyond the panel (CamCraftLabs#395): the reply
//! format number of `rate`, `set-intent` and `intent`, whose JSON Schemas are in
//! docs/schemas/, and the calls that fix each finding, so an agent can go from a rating to a fix
//! without reading the guide. SolidCraft lists every entry as the tool `machinability.<entry>`
//! (its `docs/plugins.md`, "Plugins as tools for agents").
//! Provenance: our own code; the idea of agent commands with JSON results is from
//! qsmits/go-no-go (Apache-2.0, ideas only, no code copied).

use machinability::holefix::Offer;
use serde_json::{Value, json};

/// The format of the replies (`reply_format`). A change that removes or renames a field, or
/// changes its type, raises it; a new field does not.
pub const REPLY_FORMAT: u32 = 1;
/// The rule whose findings the `fix` entry rounds.
pub const SHARP_CORNER: &str = "MACH-SHARP-CORNER";

/// The calls that fix finding `n` (from 1) of rule `rule`: `fix` for a sharp inside corner, and
/// `fix-finding` with each hole, radius, edge, slot or relief action that `offers` says can be done
/// on it, in the order of the advice: a relief that goes first is before the round
/// (CamCraftLabs#1285).
pub fn fix_calls(rule: &str, n: usize, offers: &[Offer]) -> Vec<Value> {
    let can = || offers.iter().filter(|o| o.finding == n && o.ok);
    let mut out: Vec<Value> = can()
        .map(|o| {
            json!({"entry": crate::fixmore::TOOL_ENTRY,
                   "params": {"action": o.action.id(), "finding": n}})
        })
        .collect();
    if rule == SHARP_CORNER {
        let round = json!({"entry": "fix", "params": {"finding": n}});
        let at = if can().any(|o| o.first) { out.len() } else { 0 };
        out.insert(at, round);
    }
    out
}

/// Puts the reply format in a `rate` reply, and each finding's fix calls in its `fix_calls`
/// (empty when no automatic fix applies: the guide and the panel give the suggested changes).
pub fn add(reply: &mut Value, offers: &[Offer]) {
    reply["reply_format"] = REPLY_FORMAT.into();
    if let Some(list) = reply.get_mut("findings").and_then(Value::as_array_mut) {
        for (i, f) in list.iter_mut().enumerate() {
            let rule = f["rule_id"].as_str().unwrap_or_default().to_string();
            f["fix_calls"] = Value::Array(fix_calls(&rule, i + 1, offers));
        }
    }
}
