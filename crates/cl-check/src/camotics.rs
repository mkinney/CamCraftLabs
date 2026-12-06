//! Input for the CAMotics simulator (run as an external program): the NC
//! program with two block rewrites that keep every line number, and the
//! project file (tools, workpiece box, resolution) in the JSON layout that
//! CAMotics 1.2 reads, as shown in its user documentation.

use serde_json::{Value, json};

use crate::case::{Case, Shape};

/// Tool number of a 0.01 mm needle, used for the first move only.
pub const NEEDLE: u32 = 99;

/// Rewrites the program for the simulator, one output line per input line:
///
/// - The first line (`%` on Fanuc-style posts) becomes a needle tool change
///   and a rapid to Z100. CAMotics starts the tool at the work origin, so the
///   first rapid of the program would otherwise sweep the first tool up
///   through the part from Z0.
/// - `G28`/`G30` blocks (return to machine home; on the controls that the
///   posts target, `G91 G28 Z0` lifts Z to machine home) become comments.
///   CAMotics takes home as the work origin and would plunge the tool there.
///
/// Returns the new text and the list of rewritten line numbers. A program
/// whose first line is not `%` is refused (the rewrite would lose a block).
pub fn sanitize(nc: &str) -> Result<(String, Vec<usize>), String> {
    let mut out = String::with_capacity(nc.len() + 64);
    let mut changed = Vec::new();
    for (i, line) in nc.lines().enumerate() {
        let code: String = line.split('(').next().unwrap_or("").to_ascii_uppercase();
        let compact: String = code.chars().filter(|c| !c.is_whitespace()).collect();
        if i == 0 {
            if line.trim() != "%" {
                return Err("first line is not %: no free line for the start move".into());
            }
            out.push_str(&format!(
                "T{NEEDLE} M6 G00 Z100. (cl-check: start above the stock)"
            ));
            changed.push(1);
        } else if is_home(&compact) {
            out.push_str(&format!(
                "(cl-check: machine home skipped: {})",
                line.replace(['(', ')'], " ")
            ));
            changed.push(i + 1);
        } else {
            out.push_str(line);
        }
        out.push('\n');
    }
    Ok((out, changed))
}

/// True for a block with G28 or G30 (not G28.1 / G30.1 and so on).
fn is_home(compact: &str) -> bool {
    let b = compact.as_bytes();
    let mut k = 0;
    while k < b.len() {
        if b[k] == b'G' {
            let digits: String = compact[k + 1..]
                .chars()
                .take_while(|c| c.is_ascii_digit() || *c == '.')
                .collect();
            if let Ok(v) = digits.parse::<f64>()
                && (v == 28.0 || v == 30.0)
            {
                return true;
            }
        }
        k += 1;
    }
    false
}

/// The CAMotics project: one tool per NC tool number, the stock box and the
/// resolution. `nc_file` is the program's file name next to the project.
pub fn project(case: &Case, resolution: f64, nc_file: &str) -> Result<Value, String> {
    let mut tools = serde_json::Map::new();
    tools.insert(NEEDLE.to_string(), tool("cylindrical", 0.01));
    for o in &case.op {
        let shape = match o.shape {
            Shape::Flat => "cylindrical",
            Shape::Ball => "ballnose",
            Shape::Bull => {
                return Err(format!(
                    "case {}: op {}: CAMotics 1.2 has no bull-nose tool shape",
                    case.name, o.name
                ));
            }
        };
        let t = tool(shape, o.diameter);
        if let Some(prev) = tools.get(&o.tool_number.to_string())
            && *prev != t
        {
            return Err(format!(
                "case {}: tool number {} has two shapes",
                case.name, o.tool_number
            ));
        }
        tools.insert(o.tool_number.to_string(), t);
    }
    Ok(json!({
        "units": "metric",
        "resolution-mode": "manual",
        "resolution": resolution,
        "tools": tools,
        "workpiece": {
            "automatic": false,
            "margin": 0,
            "bounds": { "min": case.stock_min, "max": case.stock_max }
        },
        "files": [nc_file]
    }))
}

fn tool(shape: &str, diameter: f64) -> Value {
    json!({ "units": "metric", "shape": shape, "length": 100, "diameter": diameter })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_line_numbers_and_removes_home_moves() {
        let nc = "%\nO0001 (X)\nG91 G28 Z0\nG28.1 X0\nG00 Z5. (G28 in a comment)\nG30 Z0\n";
        assert!(sanitize("G00 X0\n").is_err());
        let (out, changed) = sanitize(nc).expect("sanitizes");
        assert_eq!(out.lines().count(), nc.lines().count());
        assert_eq!(changed, vec![1, 3, 6]);
        let l: Vec<&str> = out.lines().collect();
        assert!(l[0].starts_with("T99 M6 G00 Z100."));
        assert!(l[2].starts_with('(') && l[2].ends_with(')'));
        assert_eq!(l[3], "G28.1 X0");
        assert_eq!(l[4], "G00 Z5. (G28 in a comment)");
    }
}
