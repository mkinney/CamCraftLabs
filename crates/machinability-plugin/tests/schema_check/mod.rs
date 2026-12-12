//! A small JSON Schema checker for the tests of the agent replies (CamCraftLabs#395): the
//! keywords docs/schemas/machinability-plugin/*.schema.json use (type, required, properties,
//! additionalProperties, items, enum, const, minimum, maximum, exclusiveMinimum, minItems,
//! maxItems, anyOf, and `$ref` to `#/$defs/<name>`). Not a general validator: a schema keyword
//! it does not know fails the check, so a schema cannot say more than the tests check.

use serde_json::Value;

const KNOWN: [&str; 19] = [
    "$schema",
    "$defs",
    "$ref",
    "title",
    "description",
    "type",
    "required",
    "properties",
    "additionalProperties",
    "items",
    "enum",
    "const",
    "minimum",
    "maximum",
    "exclusiveMinimum",
    "minItems",
    "maxItems",
    "anyOf",
    "default",
];

/// The schema file `name` of docs/schemas/machinability-plugin/.
pub fn schema(name: &str) -> Value {
    let path = format!(
        "{}/../../docs/schemas/machinability-plugin/{name}",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn type_ok(t: &str, v: &Value) -> bool {
    match t {
        "object" => v.is_object(),
        "array" => v.is_array(),
        "string" => v.is_string(),
        "number" => v.is_number(),
        "integer" => v.is_u64() || v.is_i64(),
        "boolean" => v.is_boolean(),
        "null" => v.is_null(),
        other => panic!("unknown type {other}"),
    }
}

/// The errors of `v` against `s` (`root` holds the `$defs`), each with its JSON path.
pub fn errors(root: &Value, s: &Value, v: &Value, at: &str) -> Vec<String> {
    let mut out = Vec::new();
    let Some(o) = s.as_object() else {
        return vec![format!("{at}: the schema is not an object")];
    };
    for k in o.keys() {
        assert!(KNOWN.contains(&k.as_str()), "{at}: schema keyword {k}");
    }
    if let Some(r) = o.get("$ref").and_then(Value::as_str) {
        let name = r.strip_prefix("#/$defs/").expect("a $defs reference");
        return errors(root, &root["$defs"][name], v, at);
    }
    if let Some(any) = o.get("anyOf").and_then(Value::as_array)
        && !any.iter().any(|s| errors(root, s, v, at).is_empty())
    {
        out.push(format!("{at}: matches no anyOf branch: {v}"));
    }
    let types: Vec<&str> = match o.get("type") {
        Some(Value::String(t)) => vec![t.as_str()],
        Some(Value::Array(a)) => a.iter().filter_map(Value::as_str).collect(),
        _ => Vec::new(),
    };
    if !types.is_empty() && !types.iter().any(|t| type_ok(t, v)) {
        out.push(format!("{at}: is not {types:?}: {v}"));
        return out;
    }
    if let Some(e) = o.get("enum").and_then(Value::as_array)
        && !e.contains(v)
    {
        out.push(format!("{at}: {v} is not one of {e:?}"));
    }
    if let Some(c) = o.get("const")
        && c != v
    {
        out.push(format!("{at}: {v} is not {c}"));
    }
    if let Some(x) = v.as_f64() {
        let bound = |k: &str| o.get(k).and_then(Value::as_f64);
        if bound("minimum").is_some_and(|m| x < m)
            || bound("maximum").is_some_and(|m| x > m)
            || bound("exclusiveMinimum").is_some_and(|m| x <= m)
        {
            out.push(format!("{at}: {x} is out of range"));
        }
    }
    if let Some(a) = v.as_array() {
        let n = |k: &str| o.get(k).and_then(Value::as_u64).map(|n| n as usize);
        if n("minItems").is_some_and(|m| a.len() < m) || n("maxItems").is_some_and(|m| a.len() > m)
        {
            out.push(format!("{at}: {} items", a.len()));
        }
        if let Some(items) = o.get("items") {
            for (i, x) in a.iter().enumerate() {
                out.extend(errors(root, items, x, &format!("{at}[{i}]")));
            }
        }
    }
    if let Some(m) = v.as_object() {
        for r in o
            .get("required")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            let r = r.as_str().expect("required name");
            if !m.contains_key(r) {
                out.push(format!("{at}: no `{r}`"));
            }
        }
        let props = o.get("properties").and_then(Value::as_object);
        for (k, x) in m {
            let here = format!("{at}.{k}");
            match (props.and_then(|p| p.get(k)), o.get("additionalProperties")) {
                (Some(p), _) => out.extend(errors(root, p, x, &here)),
                (None, Some(Value::Bool(false))) => out.push(format!("{here}: not allowed")),
                (None, Some(extra @ Value::Object(_))) => out.extend(errors(root, extra, x, &here)),
                _ => {}
            }
        }
    }
    out
}

/// Fails with every error of `v` against the schema file `name`.
pub fn check(name: &str, v: &Value) {
    let root = schema(name);
    let errs = errors(&root, &root, v, "$");
    assert!(errs.is_empty(), "{name}:\n{}", errs.join("\n"));
}
