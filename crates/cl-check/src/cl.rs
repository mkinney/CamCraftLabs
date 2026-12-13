//! Reads CamCraft's CL moves (the toolpath before the post) from the
//! operation caches of a `.camproj` project file (JSON). The field names are
//! those of CamCraft's own project format: entities with `kind`
//! "operation", `operation.order`, and `operation.cache.moves` entries with
//! `kind`, `from`, `to` and an optional `arc` (`center`, `ccw`). A large
//! cache is packed in `operation.cache_gz` (the `camproj-cache` crate).

use std::borrow::Cow;

use serde_json::Value;

use crate::{Arc, Move, MoveKind};

/// Reads the CL moves of the operations named in `ops`, in operation order.
/// `Move::line` is the index of the move inside its operation's cache.
pub fn read(json: &str, ops: &[String]) -> Result<Vec<Move>, String> {
    let doc: Value = serde_json::from_str(json).map_err(|e| format!("camproj: {e}"))?;
    let ents = doc["entities"]
        .as_array()
        .ok_or("camproj: no entities array")?;
    let mut found: Vec<(i64, usize, Cow<Value>)> = Vec::new();
    for e in ents {
        if e["kind"] != "operation" {
            continue;
        }
        let name = e["name"]
            .as_str()
            .ok_or("camproj: operation without a name")?;
        let Some(idx) = ops.iter().position(|o| o == name) else {
            return Err(format!("camproj: operation {name:?} is not in the case"));
        };
        let order = e["operation"]["order"]
            .as_i64()
            .ok_or("camproj: operation without order")?;
        found.push((order, idx, camproj_cache::cache(&e["operation"])?));
    }
    if found.len() != ops.len() {
        return Err(format!(
            "camproj: {} operations, the case has {}",
            found.len(),
            ops.len()
        ));
    }
    found.sort_by_key(|f| f.0);
    let mut out = Vec::new();
    for (_, op, cache) in found {
        let moves = cache["moves"]
            .as_array()
            .ok_or("camproj: operation without cached moves")?;
        let mut last_axis: Option<[f64; 3]> = None;
        for (line, m) in moves.iter().enumerate() {
            let mut mv = one(m, op, line)?;
            // A feed whose axis differs from the move before it turns the
            // tool axis while it cuts (simultaneous 4/5-axis work).
            if mv.kind == MoveKind::Feed
                && last_axis.is_some_and(|a| crate::index::key(a) != crate::index::key(mv.axis))
            {
                mv.kind = MoveKind::Simultaneous;
            }
            last_axis = Some(mv.axis);
            out.push(mv);
        }
    }
    Ok(out)
}

fn one(m: &Value, op: usize, line: usize) -> Result<Move, String> {
    let kind = match m["kind"].as_str() {
        Some("rapid") => MoveKind::Rapid,
        Some("feed") | Some("plunge") => MoveKind::Feed,
        other => return Err(format!("camproj: move {line}: unknown kind {other:?}")),
    };
    let arc = match &m["arc"] {
        Value::Null => None,
        a => Some(Arc {
            center: [num(&a["center"][0], line)?, num(&a["center"][1], line)?],
            ccw: a["ccw"]
                .as_bool()
                .ok_or_else(|| format!("camproj: move {line}: arc without ccw"))?,
        }),
    };
    let raw = axis_of(m, line)?;
    let axis = crate::index::unit(raw)
        .ok_or_else(|| format!("camproj: move {line}: axis {raw:?} has no direction"))?;
    if arc.is_some() && crate::index::key(axis) != crate::index::key(crate::index::Z) {
        return Err(format!(
            "camproj: move {line}: an arc with a tilted tool axis is not supported"
        ));
    }
    Ok(Move {
        line,
        kind,
        from: point(&m["from"], line)?,
        to: point(&m["to"], line)?,
        arc,
        op,
        axis,
    })
}

/// The move's tool axis; a move without one is a 3-axis move (axis Z).
fn axis_of(m: &Value, line: usize) -> Result<[f64; 3], String> {
    match &m["axis"] {
        Value::Null => Ok([0.0, 0.0, 1.0]),
        a => point(a, line),
    }
}

fn point(v: &Value, line: usize) -> Result<[f64; 3], String> {
    Ok([num(&v[0], line)?, num(&v[1], line)?, num(&v[2], line)?])
}

fn num(v: &Value, line: usize) -> Result<f64, String> {
    v.as_f64()
        .ok_or_else(|| format!("camproj: move {line}: missing coordinate"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_moves_in_operation_order() {
        let j = r#"{"entities":[
          {"name":"B","kind":"operation","operation":{"order":1,"cache":{"moves":[
            {"kind":"plunge","from":[0,0,5],"to":[0,0,1]}]}}},
          {"name":"S","kind":"stock"},
          {"name":"A","kind":"operation","operation":{"order":0,"cache":{"moves":[
            {"kind":"rapid","from":[0,0,9],"to":[1,0,9]},
            {"kind":"feed","from":[1,0,1],"to":[0,1,1],"arc":{"center":[0,0],"ccw":true}}]}}}]}"#;
        let ops = vec!["A".to_string(), "B".to_string()];
        let m = read(j, &ops).expect("reads");
        assert_eq!(m.len(), 3);
        assert_eq!((m[0].op, m[0].kind), (0, MoveKind::Rapid));
        assert_eq!(
            m[1].arc,
            Some(Arc {
                center: [0.0, 0.0],
                ccw: true
            })
        );
        assert_eq!((m[2].op, m[2].kind, m[2].line), (1, MoveKind::Feed, 0));
        assert!(read(j, &ops[..1]).is_err());
    }

    #[test]
    fn reads_a_packed_cache() {
        let cache = serde_json::json!({ "moves": [
            { "kind": "feed", "from": [0, 0, 1], "to": [2, 0, 1] }] });
        let gz = camproj_cache::pack(&cache).expect("packs");
        let j = serde_json::json!({ "entities": [{ "name": "A", "kind": "operation",
            "operation": { "order": 0, "cache_gz": gz } }] });
        let m = read(&j.to_string(), &["A".to_string()]).expect("reads");
        assert_eq!((m.len(), m[0].to), (1, [2.0, 0.0, 1.0]));
    }

    #[test]
    fn a_feed_that_turns_the_axis_is_simultaneous() {
        let j = r#"{"entities":[
          {"name":"A","kind":"operation","operation":{"order":0,"cache":{"moves":[
            {"kind":"rapid","from":[0,0,9],"to":[0,0,5],"axis":[0,0,1]},
            {"kind":"plunge","from":[0,0,5],"to":[0,0,1],"axis":[0,0,1]},
            {"kind":"feed","from":[0,0,1],"to":[0,-1,0],"axis":[0,-1,0]},
            {"kind":"feed","from":[0,-1,0],"to":[1,-1,0],"axis":[0,-1,0]}]}}}]}"#;
        let m = read(j, &["A".to_string()]).expect("reads");
        let kinds: Vec<MoveKind> = m.iter().map(|m| m.kind).collect();
        assert_eq!(
            kinds,
            [
                MoveKind::Rapid,
                MoveKind::Feed,
                MoveKind::Simultaneous,
                MoveKind::Feed
            ]
        );
    }
}
