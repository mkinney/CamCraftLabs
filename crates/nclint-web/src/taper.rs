//! The wire EDM taper check of nc-lint for the page (CamCraftLabs#1086): the list of machines,
//! and the results for one program. Original design; the limits and their pages come from
//! `machines/wire-edm/` through `nc_lint::wire_limits`.

use nc_lint::wire_limits::{builtin_all, is_wire_control};
use nc_lint::wire_taper::{Inputs, Item, check, setups};
use serde_json::{Value, json};

/// The wire EDM machines: `[{"id", "model", "control", "units", "setups"}]`, sorted by model.
/// `control` is null when no rule set is named for the machine; `setups` starts with `standard`.
pub fn machines_json() -> String {
    let mut all = match builtin_all() {
        Ok(all) => all,
        Err(_) => return "[]".into(),
    };
    all.sort_by_cached_key(|(id, m)| (m.model.to_lowercase(), id.to_string()));
    let list: Vec<Value> = all
        .iter()
        .map(|(id, m)| {
            let mut names = vec!["standard".to_string()];
            names.extend(setups(m));
            json!({
                "id": id, "model": m.model, "control": m.control, "units": m.units, "setups": names,
            })
        })
        .collect();
    Value::Array(list).to_string()
}

/// Checks the taper of `program`. `request` is `{"control", "machine", "thickness", "setup"}`; an
/// empty or missing text is an input that is not given. Always valid JSON: `{"ok": true,
/// "wire", "items", "summary"}`, or `{"ok": false, "error"}` when an input is wrong. `wire` is
/// false, with no items, when the control is no wire EDM control.
pub fn taper_json(request: &str, program: &str) -> String {
    answer(request, program)
        .unwrap_or_else(|e| json!({ "ok": false, "error": e }))
        .to_string()
}

fn answer(request: &str, program: &str) -> Result<Value, String> {
    let r: Value = serde_json::from_str(request).map_err(|e| format!("bad request: {e}"))?;
    let text = |key: &str| r[key].as_str().map(str::trim).filter(|s| !s.is_empty());
    let control = text("control").ok_or("no control")?;
    if !is_wire_control(control) {
        return Ok(json!({ "ok": true, "wire": false, "items": [], "summary": null }));
    }
    let machine = text("machine");
    // A thickness typed before the machine is picked is not an error on a form.
    let after = |key: &str| machine.and(text(key));
    let inputs = Inputs::read(Some(control), machine, after("thickness"), after("setup"))?;
    let report = check(program, &inputs);
    let items: Vec<Value> = report.items.iter().map(item_json).collect();
    Ok(json!({ "ok": true, "wire": true, "items": items, "summary": report.summary }))
}

fn item_json(i: &Item) -> Value {
    let f = i.to_shared("");
    let suggest: Vec<Value> = f
        .suggestions
        .iter()
        .map(|s| json!({ "fix": s.fix, "trade_off": s.trade_off }))
        .collect();
    json!({
        "line": i.line,
        "block": i.block,
        "rule": f.rule_id,
        "severity": i.level.label(),
        "message": i.message,
        "source": i.source,
        "why": f.why.text,
        "suggest": suggest,
        "no_safe_suggestion": f.no_safe_suggestion,
    })
}
