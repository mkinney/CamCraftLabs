//! Reads CamCraft's CL moves (the toolpath before the post) from the
//! operation caches of a `.camproj` project file (JSON). The field names are
//! those of CamCraft's own project format: entities with `kind`
//! "operation", `operation.order`, and `operation.cache.moves` entries with
//! `kind`, `from`, `to` and an optional `arc` (`center`, `ccw`).
//! A cache above 5000 moves is packed by CamCraft into `operation.cache_gz`
//! (the cache JSON, gzip per RFC 1952, base64 per RFC 4648; CamCraft #5574);
//! this reader unpacks that form too and refuses a packed cache it cannot
//! read, so a toolpath that cannot be read is an error, never a silent skip.
//! Provenance: the project layout is CamCraft's own; the packed form follows
//! RFC 1952 (gzip) and RFC 4648 (base64).

use std::io::Read;

use base64::Engine as _;
use flate2::read::GzDecoder;
use serde_json::Value;

use crate::{Arc, Move, MoveKind};

/// A single `cache_gz` payload must not unpack past this many bytes, so a
/// corrupt or crafted file cannot exhaust memory; CamCraft reads with the
/// same cap (`crates/app/src/project/cache_codec.rs`, CamCraft #5574).
const MAX_UNPACKED_BYTES: usize = 64 * 1024 * 1024;

/// Reads the CL moves of the operations named in `ops`, in operation order.
/// `Move::line` is the index of the move inside its operation's cache.
pub fn read(json: &str, ops: &[String]) -> Result<Vec<Move>, String> {
    let doc: Value = serde_json::from_str(json).map_err(|e| format!("camproj: {e}"))?;
    let ents = doc["entities"]
        .as_array()
        .ok_or("camproj: no entities array")?;
    let mut found: Vec<(i64, usize, Value)> = Vec::new();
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
        found.push((order, idx, cache_of(&e["operation"], name)?));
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

/// The cache of an operation: the inline `cache` object, or the JSON that
/// the packed `cache_gz` unpacks to (CamCraft stores a cache above 5000
/// moves packed; CamCraft #5574). A packed cache that cannot be unpacked is
/// an error, never a skip.
fn cache_of(op: &Value, name: &str) -> Result<Value, String> {
    let inline = &op["cache"];
    let packed = &op["cache_gz"];
    if !inline.is_null() && !packed.is_null() {
        return Err(format!(
            "camproj: operation {name:?} has both cache and cache_gz"
        ));
    }
    if !inline.is_null() {
        return Ok(inline.clone());
    }
    if packed.is_null() {
        return Err(format!("camproj: operation {name:?} without cached moves"));
    }
    let b64 = packed
        .as_str()
        .ok_or_else(|| format!("camproj: operation {name:?} cache_gz is not a string"))?;
    unpack(b64).map_err(|e| format!("camproj: operation {name:?}: {e}"))
}

/// Unpacks one `cache_gz` payload: base64 (RFC 4648), then gzip (RFC 1952),
/// then the cache JSON itself.
fn unpack(b64: &str) -> Result<Value, String> {
    let gz = base64::engine::general_purpose::STANDARD
        .decode(b64)
        .map_err(|e| format!("cache_gz is not base64: {e}"))?;
    let mut raw = Vec::new();
    GzDecoder::new(gz.as_slice())
        .by_ref()
        .take((MAX_UNPACKED_BYTES + 1) as u64)
        .read_to_end(&mut raw)
        .map_err(|e| format!("cache_gz is not gzip: {e}"))?;
    if raw.len() > MAX_UNPACKED_BYTES {
        return Err("cache_gz unpacks past the 64 MiB limit".to_string());
    }
    serde_json::from_slice(&raw).map_err(|e| format!("cache_gz is not cache JSON: {e}"))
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

    /// Packs `json` the way CamCraft packs a large cache: gzip, then base64
    /// (`crates/app/src/project/cache_codec.rs`, CamCraft #5574).
    fn pack(json: &str) -> String {
        use flate2::Compression;
        use flate2::write::GzEncoder;
        use std::io::Write;
        let mut enc = GzEncoder::new(Vec::new(), Compression::default());
        enc.write_all(json.as_bytes()).expect("gzip");
        base64::engine::general_purpose::STANDARD.encode(enc.finish().expect("gzip finish"))
    }

    /// A project with one operation "A" whose `cache_gz` is `payload`.
    fn packed_doc(payload: Value) -> String {
        serde_json::json!({"entities":[
          {"name":"A","kind":"operation","operation":{"order":0,"cache_gz":payload}}]})
        .to_string()
    }

    #[test]
    fn reads_moves_in_operation_order() {
        let j = r#"{"entities":[
          {"name":"B","kind":"operation","operation":{"order":1,"cache":{"moves":[
            {"kind":"plunge","from":[0,0,5],"to":[0,0,1]}]}}},
          {"name":"S","kind":"stock"},
          {"name":"A","kind":"operation","operation":{"order":0,"cache":{"moves":[
            {"kind":"rapid","from":[0,0,9],"to":[1,0,9]},
            {"kind":"feed","from":[1,0,1],"to":[0,1,1],"arc":{"center":[0,0],"ccw":true}}]}}}]} "#;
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

    #[test]
    fn reads_a_packed_cache_like_an_inline_one() {
        let moves = serde_json::json!({"moves":[
          {"kind":"rapid","from":[0,0,9],"to":[1,0,9]},
          {"kind":"plunge","from":[1,0,9],"to":[1,0,1]},
          {"kind":"feed","from":[1,0,1],"to":[0,1,1]}]});
        let doc = serde_json::json!({"entities":[
          {"name":"S","kind":"stock"},
          {"name":"A","kind":"operation","operation":{"order":1,
            "cache_gz":pack(&moves.to_string())}},
          {"name":"B","kind":"operation","operation":{"order":0,"cache":{"moves":[
            {"kind":"rapid","from":[0,0,9],"to":[0,0,5]}]}}}]});
        let m = read(&doc.to_string(), &["A".to_string(), "B".to_string()]).expect("reads");
        // B first (order 0), then the three packed moves of A.
        assert_eq!(m.len(), 4);
        assert_eq!((m[0].op, m[0].kind, m[0].line), (1, MoveKind::Rapid, 0));
        assert_eq!((m[1].op, m[1].kind, m[1].line), (0, MoveKind::Rapid, 0));
        assert_eq!((m[2].op, m[2].kind, m[2].line), (0, MoveKind::Feed, 1));
        assert_eq!(
            (m[3].op, m[3].kind, m[3].line, m[3].to),
            (0, MoveKind::Feed, 2, [0.0, 1.0, 1.0])
        );
    }

    #[test]
    fn refuses_a_packed_cache_it_cannot_read() {
        let bad = [
            (serde_json::json!("*** not base64 ***"), "not base64"),
            (
                serde_json::json!(base64::engine::general_purpose::STANDARD.encode([1u8, 2, 3, 4])),
                "not gzip",
            ),
            (serde_json::json!(pack("not JSON")), "not cache JSON"),
            (serde_json::json!(5), "is not a string"),
        ];
        for (payload, want) in bad {
            let e = read(&packed_doc(payload), &["A".to_string()])
                .expect_err("a packed cache it cannot read is refused");
            assert!(
                e.contains("cache_gz") && e.contains(want),
                "{e} does not say {want:?}"
            );
        }
        // Both forms at once, and no cache at all, are refused too.
        let both = serde_json::json!({"entities":[
          {"name":"A","kind":"operation","operation":{"order":0,
            "cache":{"moves":[]},"cache_gz":pack("{}")}}]});
        let e = read(&both.to_string(), &["A".to_string()]).expect_err("both forms");
        assert!(e.contains("has both cache and cache_gz"), "{e}");
        let none = serde_json::json!({"entities":[
          {"name":"A","kind":"operation","operation":{"order":0}}]});
        let e = read(&none.to_string(), &["A".to_string()]).expect_err("no cache");
        assert!(e.contains("without cached moves"), "{e}");
    }
}
