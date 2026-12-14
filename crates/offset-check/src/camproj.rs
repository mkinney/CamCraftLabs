//! Reads one operation of a CamCraft `.camproj` (JSON): its tool, its stock to
//! leave, its parameters, and the outermost closed loop of its feed moves at
//! each Z level, arcs sampled on the true arc. The field names are those of
//! CamCraft's own project format (read-only, from its example catalog). The
//! move cache is read plain or packed (the `camproj-cache` crate).

use serde_json::Value;

use crate::geom::{Loop, P2, arc_points, area};

pub struct Op {
    pub tool_diameter: f64,
    pub stock_to_leave: f64,
    /// The parameter object of the operation kind (`slot`, `pocket`, ...).
    pub params: Value,
    /// One outermost closed loop for each Z level that has one.
    pub levels: Vec<(f64, Loop)>,
    /// Every chain of consecutive feed moves at one Z, open or closed.
    pub chains: Vec<Chain>,
}

/// A chain of feed moves at one Z. Each move is its own polyline (its start
/// point first, its end point last, arcs sampled on the true arc), so that a
/// lead-in or lead-out can be told from the cut.
pub struct Chain {
    pub z: f64,
    pub moves: Vec<Vec<P2>>,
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
    let cache = camproj_cache::cache(o)?;
    for (i, m) in cache["moves"]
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
        // A helix or a ramp changes Z along the move: it is an entry, not a
        // cut at one level, and breaks the chain like a plunge.
        if m["from"][2].as_f64().is_none_or(|z0| (z0 - z).abs() > 1e-9) {
            moves.push(None);
            continue;
        }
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
    let mut chains: Vec<Chain> = Vec::new();
    let mut chain: Vec<&Mv> = Vec::new();
    for m in moves.iter().chain(std::iter::once(&None)) {
        match m {
            Some(m) if chain.last().is_none_or(|l| l.z == m.z && l.to == m.from) => chain.push(m),
            other => {
                if let Some(l) = outermost_closed(&chain, sag)? {
                    levels.push((chain[0].z, l));
                }
                if !chain.is_empty() {
                    chains.push(Chain {
                        z: chain[0].z,
                        moves: chain
                            .iter()
                            .map(|m| move_points(m, sag))
                            .collect::<Result<_, _>>()?,
                    });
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
        chains,
    })
}

/// The closed chains of lines of a sketch entity, each as a loop. Lines join
/// where their end points are within the sketch's own `join_tolerance`.
/// Only lines are read: another primitive is an error, not a guess.
pub fn sketch_loops(json: &str, name: &str) -> Result<Vec<Loop>, String> {
    let doc: Value = serde_json::from_str(json).map_err(|e| format!("camproj: {e}"))?;
    let ent = doc["entities"]
        .as_array()
        .and_then(|v| {
            v.iter()
                .find(|e| e["kind"] == "sketch" && e["name"] == name)
        })
        .ok_or_else(|| format!("camproj: no sketch {name:?}"))?;
    let sk = &ent["sketch"];
    let tol = sk["join_tolerance"]
        .as_f64()
        .filter(|t| t.is_finite() && *t > 0.0)
        .unwrap_or(1e-3);
    let prims = sk["primitives"]
        .as_array()
        .ok_or("camproj: sketch without primitives")?;
    let mut segs: Vec<(P2, P2)> = Vec::new();
    for p in prims {
        let Some(l) = p.get("line") else {
            let kind = p
                .as_object()
                .and_then(|m| m.keys().next())
                .map_or("?", String::as_str);
            return Err(format!(
                "camproj: sketch {name}: only lines are read, found {kind}"
            ));
        };
        segs.push((pt(&l["a"], "sketch line")?, pt(&l["b"], "sketch line")?));
    }
    let close = |p: P2, q: P2| (p[0] - q[0]).hypot(p[1] - q[1]) <= tol;
    let mut used = vec![false; segs.len()];
    let mut loops = Vec::new();
    for i in 0..segs.len() {
        if used[i] {
            continue;
        }
        used[i] = true;
        let (start, mut cur) = segs[i];
        let mut l = vec![start];
        while !close(cur, start) {
            l.push(cur);
            let next = (0..segs.len())
                .find(|&j| !used[j] && (close(segs[j].0, cur) || close(segs[j].1, cur)));
            let j = next.ok_or_else(|| format!("camproj: sketch {name}: a chain is not closed"))?;
            used[j] = true;
            cur = if close(segs[j].0, cur) {
                segs[j].1
            } else {
                segs[j].0
            };
        }
        if l.len() < 3 {
            return Err(format!(
                "camproj: sketch {name}: a chain has under three corners"
            ));
        }
        loops.push(l);
    }
    if loops.is_empty() {
        return Err(format!("camproj: sketch {name}: no lines"));
    }
    Ok(loops)
}

/// One move as a polyline, its end point included.
fn move_points(m: &Mv, sag: f64) -> Result<Vec<P2>, String> {
    let mut v = match m.arc {
        Some((c, ccw)) => arc_points(m.from, m.to, c, ccw, sag)?,
        None => vec![m.from],
    };
    v.push(m.to);
    Ok(v)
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

    fn sketch(prims: &str) -> String {
        format!(
            r#"{{"entities":[{{"kind":"sketch","name":"s","sketch":{{"join_tolerance":0.01,"primitives":[{prims}]}}}}]}}"#
        )
    }

    fn line(a: [f64; 2], b: [f64; 2]) -> String {
        format!(
            r#"{{"line":{{"layer":0,"a":[{},{}],"b":[{},{}]}}}}"#,
            a[0], a[1], b[0], b[1]
        )
    }

    #[test]
    fn a_sketch_gives_one_loop_for_each_closed_chain_whatever_the_order() {
        // Two squares; the lines of the first are mixed with the second and
        // one of them runs the other way round.
        let prims = [
            line([0.0, 0.0], [4.0, 0.0]),
            line([10.0, 0.0], [14.0, 0.0]),
            line([4.0, 4.0], [4.0, 0.0]),
            line([14.0, 0.0], [14.0, 4.0]),
            line([4.0, 4.0], [0.0, 4.0]),
            line([14.0, 4.0], [10.0, 4.0]),
            line([0.0, 4.0], [0.0, 0.0]),
            line([10.0, 4.0], [10.0, 0.0]),
        ]
        .join(",");
        let loops = sketch_loops(&sketch(&prims), "s").unwrap();
        assert_eq!(loops.len(), 2);
        assert!(loops.iter().all(|l| l.len() == 4));
        assert!(loops.iter().all(|l| (area(l).abs() - 16.0).abs() < 1e-9));
    }

    #[test]
    fn a_sketch_that_cannot_be_read_is_an_error() {
        let open = [line([0.0, 0.0], [4.0, 0.0]), line([4.0, 0.0], [4.0, 4.0])].join(",");
        assert!(
            sketch_loops(&sketch(&open), "s")
                .unwrap_err()
                .contains("not closed")
        );
        let arc = r#"{"arc":{"layer":0,"center":[0,0],"radius":1}}"#;
        assert!(
            sketch_loops(&sketch(arc), "s")
                .unwrap_err()
                .contains("found arc")
        );
        assert!(sketch_loops(&sketch(""), "s").is_err());
        assert!(sketch_loops(&sketch(&open), "other").is_err());
        assert!(sketch_loops("{", "s").is_err());
    }

    #[test]
    fn unknown_operation_is_an_error() {
        assert!(read(DOC, "nope", 0.002).is_err());
    }
}
