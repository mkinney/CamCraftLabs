//! Reads one operation of a CamCraft `.camproj` (JSON): its tool, its stock to
//! leave, its parameters, and the outermost closed loop of its feed moves at
//! each Z level, arcs sampled on the true arc. The field names are those of
//! CamCraft's own project format (read-only, from its example catalog).

use serde_json::Value;

use crate::geom::{Loop, P2, arc_points, area};

pub struct Op {
    pub tool_diameter: f64,
    pub stock_to_leave: f64,
    /// The parameter object of the operation kind (`slot`, `pocket`, ...).
    pub params: Value,
    /// One outermost closed loop for each Z level that has one.
    pub levels: Vec<(f64, Loop)>,
}

struct Mv {
    from: P2,
    to: P2,
    z: f64,
    arc: Option<(P2, bool)>,
}

fn pt(v: &Value, what: &str) -> Result<P2, String> {
    let c = |i: usize| {
        v[i].as_f64()
            .ok_or_else(|| format!("camproj: {what}: missing coordinate"))
    };
    Ok([c(0)?, c(1)?])
}

pub fn read(json: &str, op_name: &str, sag: f64) -> Result<Op, String> {
    let doc: Value = serde_json::from_str(json).map_err(|e| format!("camproj: {e}"))?;
    let ents = doc["entities"].as_array().ok_or("camproj: no entities")?;
    let ent = ents
        .iter()
        .find(|e| e["kind"] == "operation" && e["name"] == op_name)
        .ok_or_else(|| format!("camproj: no operation {op_name:?}"))?;
    let o = &ent["operation"];
    let tool_name = o["tool"]
        .as_str()
        .ok_or("camproj: operation without tool")?;
    let tool = ents
        .iter()
        .find(|e| e["kind"] == "tool" && e["name"] == tool_name)
        .ok_or_else(|| format!("camproj: no tool {tool_name:?}"))?;
    let tool_diameter = tool["tool"]["diameter"]
        .as_f64()
        .ok_or("camproj: tool without diameter")?;
    let params = o["params"]
        .as_object()
        .and_then(|m| m.values().next())
        .cloned()
        .ok_or("camproj: operation without params")?;
    let stock_to_leave = params["stock_to_leave"].as_f64().unwrap_or(0.0);
    let mut moves = Vec::new();
    for (i, m) in o["cache"]["moves"]
        .as_array()
        .ok_or("camproj: operation without cached moves")?
        .iter()
        .enumerate()
    {
        if m["kind"] != "feed" {
            moves.push(None);
            continue;
        }
        let what = format!("move {i}");
        let (from, to) = (pt(&m["from"], &what)?, pt(&m["to"], &what)?);
        let z = m["to"][2].as_f64().ok_or("camproj: move without Z")?;
        let arc = match &m["arc"] {
            Value::Null => None,
            a => Some((
                pt(&a["center"], &what)?,
                a["ccw"].as_bool().ok_or("camproj: arc without ccw")?,
            )),
        };
        moves.push(Some(Mv { from, to, z, arc }));
    }
    // Chains of consecutive feed moves at one Z, split by rapids and plunges.
    let mut levels: Vec<(f64, Loop)> = Vec::new();
    let mut chain: Vec<&Mv> = Vec::new();
    for m in moves.iter().chain(std::iter::once(&None)) {
        match m {
            Some(m) if chain.last().is_none_or(|l| l.z == m.z && l.to == m.from) => chain.push(m),
            other => {
                if let Some(l) = outermost_closed(&chain, sag)? {
                    levels.push((chain[0].z, l));
                }
                chain.clear();
                chain.extend(other.iter());
            }
        }
    }
    Ok(Op {
        tool_diameter,
        stock_to_leave,
        params,
        levels,
    })
}

/// The closed run of the chain (it ends where it began) with the largest
/// area, as a polyline.
fn outermost_closed(chain: &[&Mv], sag: f64) -> Result<Option<Loop>, String> {
    let mut best: Option<(f64, Loop)> = None;
    for i in 0..chain.len() {
        for j in i..chain.len() {
            if chain[j].to != chain[i].from {
                continue;
            }
            let mut l = Loop::new();
            for m in &chain[i..=j] {
                match m.arc {
                    Some((c, ccw)) => l.extend(arc_points(m.from, m.to, c, ccw, sag)?),
                    None => l.push(m.from),
                }
            }
            let a = area(&l).abs();
            if l.len() >= 3 && best.as_ref().is_none_or(|b| a > b.0) {
                best = Some((a, l));
            }
        }
    }
    Ok(best.map(|b| b.1))
}

#[cfg(test)]
mod tests {
    use super::*;

    const DOC: &str = r#"{"entities":[
      {"kind":"tool","name":"T","tool":{"diameter":6.0}},
      {"kind":"operation","name":"S","operation":{"tool":"T","order":0,
       "params":{"slot":{"stock_to_leave":0.5}},
       "cache":{"moves":[
        {"kind":"rapid","from":[0,0,9],"to":[0,0,9]},
        {"kind":"feed","from":[0,0,5],"to":[10,0,5]},
        {"kind":"feed","from":[10,0,5],"to":[10,10,5]},
        {"kind":"feed","from":[10,10,5],"to":[0,10,5]},
        {"kind":"feed","from":[0,10,5],"to":[0,0,5]},
        {"kind":"rapid","from":[0,0,5],"to":[0,0,9]}]}}}]}"#;

    #[test]
    fn reads_tool_stock_and_the_closed_loop() {
        let op = read(DOC, "S", 0.002).unwrap();
        assert_eq!(op.tool_diameter, 6.0);
        assert_eq!(op.stock_to_leave, 0.5);
        assert_eq!(op.levels.len(), 1);
        assert!((area(&op.levels[0].1) - 100.0).abs() < 1e-9);
    }

    #[test]
    fn unknown_operation_is_an_error() {
        assert!(read(DOC, "nope", 0.002).is_err());
    }
}
