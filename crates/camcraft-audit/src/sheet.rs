//! The setup sheet against the project (CamCraftLabs#93): a sheet that no
//! longer says what the project says (PRJ-DOC-04), and its run-time estimate
//! (PRJ-DOC-05). Provenance: our own checks. The text layout is the one
//! CamCraft's setup-sheet export writes (`crates/app/src/setup_sheet/`, main
//! `f35e20fa`), and the time is its own published law (`tool_list.rs`
//! there): distance over feed, rapids at 100 mm/s, cycle dwells, and 20 s for
//! each tool load. The sheet always prints millimeters.

use std::collections::BTreeMap;

use findings::{Finding, Severity};
use serde_json::Value;

use crate::audit_project::{self, Spec, build, number};
use crate::cached::path;

/// The rapid rate of the sheet's estimate, mm/s.
const RAPID_MM_S: f64 = 100.0;

/// The sheet's allowance for one tool load, seconds.
const TOOL_LOAD_S: f64 = 20.0;

/// The most differences that one finding lists.
const SHOWN: usize = 5;

/// `audit_project::audit` plus the checks of the setup sheet, given as its
/// text and the file name to show.
pub fn audit(
    text: &str,
    label: &str,
    nc: Option<(&str, &str)>,
    sheet: Option<(&str, &str)>,
) -> Result<Vec<Finding>, String> {
    let mut out = audit_project::audit(text, label, nc)?;
    let Some((sheet, sheet_label)) = sheet else {
        return Ok(out);
    };
    let pages = pages(sheet).ok_or_else(|| {
        format!("{sheet_label}: not a CamCraft setup sheet (no `SETUP SHEET - ` title)")
    })?;
    let doc: Value = serde_json::from_str(text).map_err(|e| format!("{label}: {e}"))?;
    let entities = doc["entities"].as_array().map_or(&[][..], Vec::as_slice);
    let named = |mut f: Finding| {
        f.why.source.document = Some(format!(
            "{sheet_label} (the setup sheet) and {label} (the project's own data)"
        ));
        f
    };
    out.extend(stale(label, entities, &pages).map(named));
    out.extend(run_time(label, entities, &pages).map(named));
    out.sort_by_key(|f| (f.severity, f.rule_id.clone()));
    Ok(out)
}

/// The lines of a sheet, by section, over all its pages (one per setup).
struct Pages<'a> {
    stock: Vec<&'a str>,
    /// Each line with the title of its page (the setup's name).
    wcs: Vec<(&'a str, &'a str)>,
    operations: Vec<&'a str>,
    tools: Vec<&'a str>,
}

fn pages(sheet: &str) -> Option<Pages<'_>> {
    let mut p = Pages {
        stock: Vec::new(),
        wcs: Vec::new(),
        operations: Vec::new(),
        tools: Vec::new(),
    };
    let mut title = None;
    let mut section = "";
    for line in sheet.lines() {
        // A form feed parts two pages.
        let line = line.trim_start_matches('\u{0c}').trim_end();
        if !line.is_empty() && !line.starts_with(' ') {
            title = line.strip_prefix("SETUP SHEET - ").or(title);
            section = line;
            continue;
        }
        match section {
            "STOCK" => p.stock.push(line),
            "WCS" => p.wcs.push((title.unwrap_or(""), line)),
            "OPERATIONS (program order)" => p.operations.push(line),
            "TOOL LIST" => p.tools.push(line),
            _ => {}
        }
    }
    title.map(|_| p)
}

/// The text after the number of an operation row (`   1  Face1 ...`); a note
/// or a hole line under a row is not one.
fn op_row(line: &str) -> Option<&str> {
    // The number is right-aligned in two columns after two spaces; the lines
    // under a row are indented by six.
    let rest = line.strip_prefix("  ")?;
    let (num, text) = rest.trim_start().split_once("  ")?;
    let indent = rest.len() - rest.trim_start().len();
    (indent < 2 && !num.is_empty() && num.bytes().all(|b| b.is_ascii_digit())).then_some(text)
}

fn of_kind<'a>(entities: &'a [Value], kind: &'a str) -> impl Iterator<Item = &'a Value> {
    entities
        .iter()
        .filter(move |e| e["kind"].as_str() == Some(kind))
}

/// The differences between the sheet and the project (PRJ-DOC-04), as one
/// finding: a sheet is printed again as a whole.
fn stale(label: &str, entities: &[Value], p: &Pages) -> Option<Finding> {
    let mut diffs: Vec<String> = Vec::new();
    let rows: Vec<&str> = p.operations.iter().filter_map(|l| op_row(l)).collect();
    let ops: Vec<&Value> = of_kind(entities, "operation").collect();
    if rows.len() != ops.len() {
        diffs.push(format!(
            "the sheet lists {} operation(s), the project has {}",
            rows.len(),
            ops.len()
        ));
    }
    let mut used: Vec<&str> = Vec::new();
    for e in &ops {
        let name = e["operation"]["label"]
            .as_str()
            .or(e["name"].as_str())
            .unwrap_or("");
        // The name cell, then the type cell, then the tool cell.
        let cell = format!("{name:<12} ");
        let Some(row) = rows.iter().find_map(|r| r.strip_prefix(cell.as_str())) else {
            diffs.push(format!("operation `{name}` is not on the sheet"));
            continue;
        };
        let tool = e["operation"]["tool"].as_str().unwrap_or("");
        if !tool.is_empty() {
            if !row.contains(&format!(" {tool:<14} ")) {
                diffs.push(format!(
                    "operation `{name}` uses `{tool}` in the project, another tool on the sheet"
                ));
            }
            if !used.contains(&tool) {
                used.push(tool);
            }
        }
    }
    for name in used {
        let Some(tool) = of_kind(entities, "tool")
            .find(|e| e["name"].as_str() == Some(name))
            .map(|e| &e["tool"])
        else {
            continue;
        };
        let cell = format!("  {name:<14} ");
        let Some(at) = p.tools.iter().position(|l| l.starts_with(&cell)) else {
            diffs.push(format!("tool `{name}` is not in the sheet's tool list"));
            continue;
        };
        // The line under a tool's row: `      D 6.000  flat end mill  FLUTE 15.000`.
        let line = p.tools.get(at + 1).copied().unwrap_or("");
        for (word, key) in [("D", "diameter"), ("FLUTE", "flute_len")] {
            if let (Some(have), Some(want)) = (after(line, word), number(tool, key))
                && differ(have, want)
            {
                diffs.push(format!(
                    "tool `{name}`: {key} {want:.3} in the project, {have:.3} on the sheet"
                ));
            }
        }
    }
    for e in of_kind(entities, "stock") {
        let b = &e["stock"]["box"];
        let (Some(dx), Some(dy), Some(dz)) = (number(b, "dx"), number(b, "dy"), number(b, "dz"))
        else {
            continue;
        };
        let want = format!("  box      X {dx:.3}  Y {dy:.3}  Z {dz:.3}");
        // A stock that no setup uses is on no sheet: only a project with one
        // stock can say which box the sheet must show.
        if of_kind(entities, "stock").count() == 1 && !p.stock.iter().any(|l| *l == want) {
            diffs.push(format!(
                "the stock box {dx:.3} x {dy:.3} x {dz:.3} is not the one on the sheet"
            ));
        }
    }
    zeros(entities, p, &mut diffs);
    let first = diffs.first()?.clone();
    let more = diffs.len().saturating_sub(SHOWN);
    diffs.truncate(SHOWN);
    let mut list = diffs.join("; ");
    if more > 0 {
        list.push_str(&format!("; and {more} more"));
    }
    Some(build(label, Spec {
        rule: "PRJ-DOC-04",
        severity: Severity::Costly,
        what: format!("the setup sheet does not match the project: {first}"),
        detail: "setup sheet".into(),
        why: "The operator clamps the stock, loads the tools and sets the zero from the setup sheet. A sheet from an older state of the project gives another stock, tool or zero than the program was made for.".into(),
        values: Some((list, "the sheet says what the project says".into())),
        fixes: vec![("Export the setup sheet again from this project, and replace the printed one.", "None for the result; a note written on the old sheet must be copied.")],
    }))
}

/// The work zeros: each one on the sheet is one of the project's, at its
/// place, and each setup's own zero is on that setup's page.
fn zeros(entities: &[Value], p: &Pages, diffs: &mut Vec<String>) {
    let offsets: Vec<(&str, &Value)> = of_kind(entities, "wcs")
        .map(|e| (e["name"].as_str().unwrap_or(""), &e["translation"]))
        .collect();
    let is_row = |line: &str, name: &str| line.ends_with(&format!("(entity {name})"));
    for (_, line) in p.wcs.iter().filter(|(_, l)| l.contains("(entity ")) {
        let Some((name, place)) = offsets.iter().find(|(name, _)| is_row(line, name)) else {
            diffs.push(format!(
                "the sheet's work offset `{}` is not in the project",
                line.trim()
            ));
            continue;
        };
        for (i, axis) in ["X", "Y", "Z"].iter().enumerate() {
            if let (Some(have), Some(want)) = (after(line, axis), place[i].as_f64())
                && differ(have, want)
            {
                diffs.push(format!(
                    "work offset `{name}`: {axis} {want:.3} in the project, {have:.3} on the sheet"
                ));
            }
        }
    }
    // The zero of a setup is the offset it names, or `<setup>/WCS`; a project
    // with no setup uses `G54` (CamCraft's `setup::wcs_entity_name`).
    let setups: Vec<&Value> = of_kind(entities, "setup").collect();
    let mut used: Vec<(&str, String)> = setups
        .iter()
        .map(|s| {
            let page = s["name"].as_str().unwrap_or("");
            let own = s["setup"]["wcs"].as_str().filter(|w| !w.is_empty());
            (page, own.map_or(format!("{page}/WCS"), str::to_string))
        })
        .collect();
    if used.is_empty() {
        used.push(("", "G54".into()));
    }
    for (page, name) in used {
        // A zero that is not placed is not in the project, and an offset that
        // no setup uses is on no sheet.
        let placed = offsets.iter().any(|(n, _)| *n == name);
        let shown = p
            .wcs
            .iter()
            .any(|(title, l)| (setups.len() < 2 || *title == page) && is_row(l, &name));
        if placed && !shown {
            let place = if setups.len() < 2 {
                "the sheet".to_string()
            } else {
                format!("the sheet's page of setup `{page}`")
            };
            diffs.push(format!("work offset `{name}` is not on {place}"));
        }
    }
}

/// The number after the word `word` on a line of the sheet.
fn after(line: &str, word: &str) -> Option<f64> {
    let mut words = line.split_whitespace();
    words.find(|w| *w == word)?;
    words.next()?.parse().ok()
}

/// Two numbers that three decimals tell apart.
fn differ(a: f64, b: f64) -> bool {
    (a - b).abs() > 6e-4
}

/// The sheet's run time against the time of the project's own cached paths
/// (PRJ-DOC-05). Off when a path, a feed's operation or a setup is not known.
fn run_time(label: &str, entities: &[Value], p: &Pages) -> Option<Finding> {
    let totals: Vec<f64> = p
        .tools
        .iter()
        .filter(|l| l.starts_with("  TOTAL: "))
        .map(|l| l.rsplit(", ").next()?.parse().ok())
        .collect::<Option<_>>()?;
    let sheet: f64 = totals.iter().sum();
    let several = of_kind(entities, "setup").count() > 1;
    // `setup -> (order, name, tool)`: each setup loads its first tool anew.
    let mut setups: BTreeMap<&str, Vec<(u64, &str, &str)>> = BTreeMap::new();
    let mut seconds = 0.0;
    for e in of_kind(entities, "operation") {
        let o = &e["operation"];
        let setup = match o["setup"].as_str() {
            Some(s) if several => s,
            None if several => return None,
            _ => "",
        };
        let tool = o["tool"].as_str().filter(|t| !t.is_empty())?;
        let path = path(e)?;
        seconds += path.dwell;
        for m in &path.moves {
            let l = m.length();
            seconds += match m.feed.filter(|f| *f > 0.0) {
                Some(f) if !m.rapid => 60.0 * l / f,
                _ => l / RAPID_MM_S,
            };
        }
        setups.entry(setup).or_default().push((
            o["order"].as_u64().unwrap_or(u64::MAX),
            e["name"].as_str().unwrap_or(""),
            tool,
        ));
    }
    if setups.is_empty() || totals.is_empty() {
        return None;
    }
    for ops in setups.values_mut() {
        ops.sort_unstable();
        let mut loads: Vec<&str> = ops.iter().map(|o| o.2).collect();
        loads.dedup();
        seconds += loads.len() as f64 * TOOL_LOAD_S;
    }
    let project = seconds / 60.0;
    // Each page rounds its total to 0.01 minute.
    if (sheet - project).abs() <= 0.005 * totals.len() as f64 + 0.005 {
        return None;
    }
    Some(build(label, Spec {
        rule: "PRJ-DOC-05",
        severity: Severity::Costly,
        what: format!("the setup sheet states {sheet:.2} minutes, but the project's toolpaths take {project:.2}"),
        detail: "setup sheet, run time".into(),
        why: "The run time of the sheet plans the machine's day. It is the sum of the toolpaths' lengths over their feeds and the tool loads; a sheet with another sum was made from other toolpaths.".into(),
        values: Some((format!("{sheet:.2} min on the sheet"), format!("{project:.2} min from the project"))),
        fixes: vec![("Export the setup sheet again after the last change of the toolpaths.", "None for the result. The estimate leaves out the part change and the operator's stops.")],
    }))
}
