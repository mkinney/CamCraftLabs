//! What a `set-intent` call asks for (CamCraftLabs#395): the fields to set and to remove, each
//! checked before anything is stored, and the design document to write when the intent changes.
//! Provenance: our own code.

use super::{
    FIELDS, Intent, KEY, REMOVE_ALL, finish, machine, material, number, stock, stored, tool, yes_no,
};
use crate::text::{field_error, t, tf};
use serde_json::{Map, Value};

/// What a `set-intent` call asks for: the fields to remove, then the fields to set.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Change {
    pub remove: Vec<&'static str>,
    pub set: Intent,
}

/// A text field of a call: `None` when left out or empty (keep).
fn given_text(params: &Value, key: &str) -> Result<Option<String>, String> {
    match params.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(s)) if s.trim().is_empty() => Ok(None),
        Some(Value::String(s)) => Ok(Some(s.trim().to_string())),
        Some(_) => Err(field_error(key, t("error.text"))),
    }
}

/// A number field of a call: `None` when left out or 0 (keep).
fn given_number(params: &Value, key: &str) -> Result<Option<f64>, String> {
    match params.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(v) => number(v, key).map(|x| (x != 0.0).then_some(x)),
    }
}

/// The fields the call's `remove` names (`all`: every one), separated by spaces or commas.
fn removed(params: &Value) -> Result<Vec<&'static str>, String> {
    let Some(words) = given_text(params, "remove")? else {
        return Ok(Vec::new());
    };
    let mut out: Vec<&'static str> = Vec::new();
    for w in words.split([',', ' ']).filter(|w| !w.is_empty()) {
        let names: Vec<&'static str> = if w.eq_ignore_ascii_case(REMOVE_ALL) {
            FIELDS.to_vec()
        } else {
            let f = FIELDS
                .iter()
                .find(|f| f.eq_ignore_ascii_case(w))
                .ok_or_else(|| {
                    let fields = FIELDS.join(", ");
                    let args: [(&str, &dyn std::fmt::Display); 3] =
                        [("field", &w), ("fields", &fields), ("all", &REMOVE_ALL)];
                    field_error("remove", &tf("error.intent.remove", &args))
                })?;
            vec![*f]
        };
        for n in names {
            if !out.contains(&n) {
                out.push(n);
            }
        }
    }
    Ok(out)
}

/// The change a `set-intent` call asks for, every value checked before anything is stored. A
/// field left out, an empty text or a 0 keeps the design's value; `remove` names the fields to
/// take out. `stock_x`, `stock_y` and `stock_z` come together.
pub fn change(params: &Value) -> Result<Change, String> {
    let mut set = Intent {
        material: given_text(params, "material")?
            .map(|m| material(&m))
            .transpose()?,
        machine: given_text(params, "machine")?
            .map(|m| machine(&m))
            .transpose()?,
        finish_ra: given_number(params, "finish_ra")?.map(finish).transpose()?,
        tool_min_diameter: given_number(params, "tool_min_diameter")?
            .map(tool)
            .transpose()?,
        stock: None,
        hardened: given_text(params, "hardened")?
            .map(|t| yes_no("hardened", &t))
            .transpose()?,
        square_fit: given_text(params, "square_fit")?
            .map(|t| yes_no("square_fit", &t))
            .transpose()?,
    };
    let xyz = [
        given_number(params, "stock_x")?,
        given_number(params, "stock_y")?,
        given_number(params, "stock_z")?,
    ];
    set.stock = match xyz {
        [None, None, None] => None,
        [Some(x), Some(y), Some(z)] => Some(stock([x, y, z])?),
        _ => {
            return Err(field_error("stock", t("error.intent.stock")));
        }
    };
    let remove = removed(params)?;
    if let Some(f) = remove.iter().find(|f| set.has(f)) {
        return Err(field_error(f, t("error.intent.both")));
    }
    Ok(Change { remove, set })
}

/// The design's intent after `change`, and the document to store when it differs from
/// `document` (`None`: nothing to write, so no undo step). A stored intent that does not read is
/// an error unless the change removes every field.
pub fn apply_change(
    document: &Value,
    change: &Change,
) -> Result<(Option<Intent>, Option<Value>), String> {
    let all = change.remove.len() == FIELDS.len();
    let before = if all { None } else { stored(document)? };
    let mut after = before.unwrap_or_default();
    for f in &change.remove {
        after.clear(f);
    }
    after.merge(&change.set);
    let after = (!after.is_empty()).then_some(after);
    let kept = document.get(KEY).filter(|v| !v.is_null());
    let same = match kept {
        None => after.is_none(),
        // Removing every field writes even a stored intent that does not read.
        Some(v) => !all && Intent::from_json(v).ok().filter(|i| !i.is_empty()) == after,
    };
    if same {
        return Ok((after, None));
    }
    let mut doc = match document {
        Value::Object(m) => m.clone(),
        _ => Map::new(),
    };
    match &after {
        Some(i) => doc.insert(KEY.into(), i.to_json()),
        None => doc.remove(KEY),
    };
    Ok((after, Some(Value::Object(doc))))
}
