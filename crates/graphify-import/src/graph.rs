//! The graph model and its reader: node-link JSON (`nodes`, `links` or `edges`) of graphify.

use std::collections::HashSet;
use std::path::Path;

use serde_json::{Map, Value};

use crate::Error;

/// The one graph schema version we read: the `graph.schema_version` marker
/// written by graphify v0.9.129.
pub const SUPPORTED_FORMAT: i64 = 1;

#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    pub id: String,
    pub label: String,
    pub file_type: Option<String>,
    pub source_file: Option<String>,
    pub line: Option<u32>,
    pub community: Option<i64>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Edge {
    pub source: String,
    pub target: String,
    pub relation: String,
    pub confidence: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Graph {
    pub nodes: Vec<Node>,
    pub edges: Vec<Edge>,
}

fn bad(msg: impl Into<String>) -> Error {
    Error(msg.into())
}

fn opt_string(o: &Map<String, Value>, key: &str) -> Option<String> {
    o.get(key).and_then(Value::as_str).map(str::to_owned)
}

/// `L42`, `42` and `l42` give 42; anything else gives no line.
fn parse_line(v: &Value) -> Option<u32> {
    match v {
        Value::Number(n) => n.as_u64().and_then(|n| u32::try_from(n).ok()),
        Value::String(s) => s
            .trim()
            .trim_start_matches(['L', 'l'])
            .split(['-', ':'])
            .next()
            .and_then(|d| d.parse().ok()),
        _ => None,
    }
}

fn id_of(v: &Value) -> Option<String> {
    match v {
        Value::String(s) if !s.is_empty() => Some(s.clone()),
        Value::Number(n) => Some(n.to_string()),
        _ => None,
    }
}

fn check_marker(root: &Map<String, Value>) -> Result<(), Error> {
    let graph = root
        .get("graph")
        .and_then(Value::as_object)
        .ok_or_else(|| {
            bad("graph has no `graph` object with the graphify `schema_version` marker")
        })?;
    match graph.get("schema_version") {
        Some(v) if v.as_i64() == Some(SUPPORTED_FORMAT) => Ok(()),
        Some(v) => Err(bad(format!(
            "unknown graph schema_version {v}; this reader reads version {SUPPORTED_FORMAT}"
        ))),
        None => Err(bad(
            "graph has no `graph.schema_version` marker; this reader reads version 1",
        )),
    }
}

/// Parses the text of a `graph.json` and checks its shape: a JSON object with a `nodes` array
/// and a `links` (or `edges`) array, unique node ids, edges only between known nodes.
pub fn parse(text: &str) -> Result<Graph, Error> {
    let root: Value =
        serde_json::from_str(text).map_err(|e| bad(format!("graph is not valid JSON: {e}")))?;
    let Value::Object(root) = root else {
        return Err(bad("graph is not a JSON object"));
    };
    let nodes_v = root
        .get("nodes")
        .and_then(Value::as_array)
        .ok_or_else(|| bad("graph has no `nodes` array (not a node-link graph)"))?;
    let edges_v = root
        .get("links")
        .or_else(|| root.get("edges"))
        .and_then(Value::as_array)
        .ok_or_else(|| bad("graph has no `links` or `edges` array (not a node-link graph)"))?;

    let mut seen = HashSet::new();
    let mut nodes = Vec::with_capacity(nodes_v.len());
    for (i, n) in nodes_v.iter().enumerate() {
        let o = n
            .as_object()
            .ok_or_else(|| bad(format!("node {i} is not an object")))?;
        let id = o
            .get("id")
            .and_then(id_of)
            .ok_or_else(|| bad(format!("node {i} has no `id`")))?;
        if !seen.insert(id.clone()) {
            return Err(bad(format!("duplicate node id `{id}`")));
        }
        nodes.push(Node {
            label: opt_string(o, "label").unwrap_or_else(|| id.clone()),
            file_type: opt_string(o, "file_type"),
            source_file: opt_string(o, "source_file"),
            line: o.get("source_location").and_then(parse_line),
            community: o.get("community").and_then(Value::as_i64),
            id,
        });
    }
    let mut edges = Vec::with_capacity(edges_v.len());
    for (i, e) in edges_v.iter().enumerate() {
        let o = e
            .as_object()
            .ok_or_else(|| bad(format!("edge {i} is not an object")))?;
        let end = |key: &str| {
            o.get(key)
                .and_then(id_of)
                .ok_or_else(|| bad(format!("edge {i} has no `{key}`")))
        };
        let (source, target) = (end("source")?, end("target")?);
        for id in [&source, &target] {
            if !seen.contains(id) {
                return Err(bad(format!("edge {i} names unknown node `{id}`")));
            }
        }
        edges.push(Edge {
            source,
            target,
            relation: opt_string(o, "relation").unwrap_or_default(),
            confidence: opt_string(o, "confidence"),
        });
    }
    check_marker(&root)?;
    Ok(Graph { nodes, edges })
}

/// Reads `<dir>/graph.json`, the graph file of a local `graphify-out/` folder.
pub fn load_dir(dir: &Path) -> Result<Graph, Error> {
    let path = dir.join("graph.json");
    let text = std::fs::read_to_string(&path)
        .map_err(|e| bad(format!("cannot read {}: {e}", path.display())))?;
    parse(&text).map_err(|e| bad(format!("{}: {e}", path.display())))
}
