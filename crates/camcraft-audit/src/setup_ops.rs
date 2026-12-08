//! `audit_project` rules for the setup (stock, work offset, setups) and for
//! the order of operations. Provenance: our own checks on the project's own
//! data; the file layout is read from CamCraft's catalog projects (stock
//! `box` with its translation at the centre of x and y and the bottom in z;
//! `setup.stock`, `setup.wcs`, `setup.work_offset`; `operation.order`,
//! `operation.src`, `operation.setup`; the post options `per_op_files` and
//! `post_options.between_setups`).

use std::collections::BTreeMap;

use findings::{Finding, Severity};
use serde_json::Value;

use crate::audit_project::{Spec, build, src_name};
use crate::heights::{mesh_bounds, stock_bounds, unrotated};

/// Roughing kind and the finishing kind that must come after it, on one source.
const ROUGH_THEN_FINISH: [(&str, &str); 3] = [
    ("profile_rough", "profile_finish"),
    ("groove_rough", "groove_finish"),
    ("pocket3d", "finish3d"),
];

const EPS: f64 = 1e-6;

fn kind_of(e: &Value) -> &str {
    e["kind"].as_str().unwrap_or("")
}

fn param_kind(e: &Value) -> Option<&str> {
    e["operation"]["params"]
        .as_object()?
        .keys()
        .next()
        .map(String::as_str)
}

/// True when the entity sits at the origin with no rotation.
fn identity(e: &Value) -> bool {
    let t = e["translation"].as_array();
    let at_origin = t.is_some_and(|t| {
        t.len() == 3 && t.iter().all(|v| v.as_f64().is_some_and(|x| x.abs() < 1e-9))
    });
    at_origin && unrotated(e)
}

/// The findings of the setup and operation-order rules. `doc` is the whole
/// project file: the work-offset rule reads its post options, since one file
/// per setup or per operation puts the setups in separate programs.
pub fn check(label: &str, entities: &[Value], doc: &Value) -> Vec<Finding> {
    let ops: Vec<&Value> = entities
        .iter()
        .filter(|e| kind_of(e) == "operation")
        .collect();
    let stocks: Vec<&Value> = entities.iter().filter(|e| kind_of(e) == "stock").collect();
    let mut out = Vec::new();
    if !ops.is_empty() && stocks.is_empty() {
        out.push(build(label, no_stock()));
    }
    out.extend(part_outside(label, entities, &ops, &stocks));
    let has_wcs = entities.iter().any(|e| kind_of(e) == "wcs");
    for e in entities.iter().filter(|e| kind_of(e) == "setup") {
        let setup = e["name"].as_str().unwrap_or("(unnamed setup)");
        if let Some(name) = e["setup"]["stock"].as_str()
            && !name.is_empty()
            && !entities.iter().any(|x| x["name"].as_str() == Some(name))
        {
            out.push(build(label, setup_stock(setup, name)));
        }
        // A setup names its work offset only when the project carries work
        // offsets at all: turning and EDM projects name `G54` with none
        // defined, and the control's own offset then applies (the catalog
        // run confirms it).
        if has_wcs
            && let Some(name) = e["setup"]["wcs"].as_str()
            && !name.is_empty()
            && !entities
                .iter()
                .any(|x| kind_of(x) == "wcs" && x["name"].as_str() == Some(name))
        {
            out.push(build(label, setup_wcs(setup, name)));
        }
    }
    out.extend(work_offset_conflict(label, entities, doc));
    // With one setup or none, every operation runs in it and `order` is
    // comparable across the project; with several, an operation's own
    // `setup` says which one it runs in, and only operations of the same
    // setup are compared (one with no setup is left out, never guessed).
    let setups: Vec<&Value> = entities.iter().filter(|e| kind_of(e) == "setup").collect();
    out.extend(order(label, &ops, setups.len() > 1));
    out
}

/// Two setups of one combined program posting at the same work offset while
/// the part sits differently in them (PRJ-SET-05): the second setup's
/// coordinates then run against an origin that is not its own. The effective
/// word is the setup's picked `work_offset`, or its `wcs` name when that name
/// is the G word itself (what the catalog writes); a setup that picked none
/// and names no G word is left out. Setups posted as their own files
/// (`per_op_files`, or `between_setups` = `"file-per-setup"`) never share a
/// program, and the rule stays off for them.
fn work_offset_conflict(label: &str, entities: &[Value], doc: &Value) -> Vec<Finding> {
    // The severity reads the stop the post writes between setups:
    // `"continue"` runs the whole program into the next setup with no stop
    // (a refusal); CamCraft's default `"pause"` (M0) and `"optional-stop"`
    // (M1) stop the program there, where the operator re-clamps and can set
    // the work offset again (a note).
    let between = doc["post_options"]["between_setups"].as_str();
    if doc["per_op_files"].as_bool() == Some(true) || between == Some("file-per-setup") {
        return Vec::new();
    }
    let (severity, why) = if between == Some("continue") {
        (
            Severity::WillFail,
            "One combined program runs every setup against one work offset with no stop between them; when the part sits differently in two setups at the same offset, the second setup's coordinates cut against an origin that is not its own.".to_string(),
        )
    } else {
        (
            Severity::Note,
            "The program stops between setups (CamCraft's default `pause`, M0, or `optional-stop`, M1), so the operator re-clamps and can set the work offset again at the stop; if the offset is not set again there, the second setup's coordinates cut against an origin that is not its own.".to_string(),
        )
    };
    let setups: Vec<&Value> = entities.iter().filter(|e| kind_of(e) == "setup").collect();
    if setups.len() < 2 {
        return Vec::new();
    }
    let mut by_word: BTreeMap<&str, Vec<&&Value>> = BTreeMap::new();
    for setup in &setups {
        if let Some(word) = work_offset_word(setup) {
            by_word.entry(word).or_default().push(setup);
        }
    }
    let mut out = Vec::new();
    for (word, group) in &by_word {
        if group.len() < 2 {
            continue;
        }
        for (i, a) in group.iter().enumerate() {
            for b in &group[i + 1..] {
                if placements_differ(a, b, entities) {
                    let an = a["name"].as_str().unwrap_or("(unnamed setup)");
                    let bn = b["name"].as_str().unwrap_or("(unnamed setup)");
                    out.push(build(label, Spec {
                        rule: "PRJ-SET-05",
                        severity,
                        what: format!("setups `{an}` and `{bn}` post at {word} but the part sits differently in them"),
                        detail: format!("setups {an}, {bn}"),
                        why: why.clone(),
                        values: Some((format!("both at {word}"), "one setup per posted offset word".into())),
                        fixes: vec![
                            ("Give one of the setups its own work offset.", "The control's offset table carries one more entry."),
                            ("Post the setups as their own files.", "One program per setup to load and to run."),
                        ],
                    }));
                }
            }
        }
    }
    out
}

/// The offset word a setup posts at: its picked `work_offset`, or its `wcs`
/// name when the name is a G word (the catalog names its work offsets that
/// way). None when the setup states no word of its own.
fn work_offset_word(setup: &Value) -> Option<&str> {
    setup["setup"]["work_offset"]
        .as_str()
        .filter(|w| is_g_word(w))
        .or_else(|| {
            let wcs = setup["setup"]["wcs"].as_str()?;
            is_g_word(wcs).then_some(wcs)
        })
}

fn is_g_word(word: &str) -> bool {
    let mut chars = word.chars();
    matches!(chars.next(), Some(c) if c == 'G' || c == 'g') && chars.all(|c| c.is_ascii_digit())
}

/// True when the two setups place the part differently, as far as the file
/// says: their own translation or rotation, a `part_alignment` one states and
/// the other does not (or states a different one), or the translation of the
/// work-offset entity they each name. Setups the file places identically -
/// or that state nothing that differs - are the same placement.
fn placements_differ(a: &&Value, b: &&Value, entities: &[Value]) -> bool {
    if !same_placement(&a["translation"], &b["translation"])
        || !same_placement(&a["rotation"], &b["rotation"])
    {
        return true;
    }
    let (aa, bb) = (
        a["setup"]["part_alignment"].as_object(),
        b["setup"]["part_alignment"].as_object(),
    );
    if aa != bb {
        return true;
    }
    let wcs_a = a["setup"]["wcs"].as_str();
    let wcs_b = b["setup"]["wcs"].as_str();
    if wcs_a != wcs_b {
        let ta = wcs_a.and_then(|n| entity_translation(entities, n));
        let tb = wcs_b.and_then(|n| entity_translation(entities, n));
        if let (Some(x), Some(y)) = (ta, tb)
            && !same_placement(x, y)
        {
            return true;
        }
    }
    false
}

fn same_placement(a: &Value, b: &Value) -> bool {
    match (a.as_array(), b.as_array()) {
        (Some(x), Some(y)) => x == y,
        _ => a == b,
    }
}

fn entity_translation<'a>(entities: &'a [Value], name: &str) -> Option<&'a Value> {
    entities
        .iter()
        .find(|e| e["name"].as_str() == Some(name))?
        .get("translation")
}

fn no_stock() -> Spec<'static> {
    Spec {
        rule: "PRJ-SET-01",
        severity: Severity::WillFail,
        what: "the project has operations and no stock".into(),
        detail: "project".into(),
        why: "Toolpaths start from the stock; without it the cutting depth, the air cutting and the material removed cannot be known.".into(),
        values: Some(("0 stock entities".into(), "1 stock entity".into())),
        fixes: vec![("Add the stock (a box, a cylinder or a model).", "The size of the stock decides the cutting time and the waste.")],
    }
}

fn setup_stock(setup: &str, stock: &str) -> Spec<'static> {
    Spec {
        rule: "PRJ-SET-03",
        severity: Severity::WillFail,
        what: format!("setup `{setup}` names the stock `{stock}`, which the project does not have"),
        detail: format!("setup {setup}"),
        why: "A setup runs on its stock; with no such entity the operations of the setup have nothing to cut.".into(),
        values: None,
        fixes: vec![("Choose a stock that exists, or add the missing one.", "A new stock can change the stock of other setups.")],
    }
}

/// A setup names a work offset the project does not define (PRJ-SET-04).
fn setup_wcs(setup: &str, wcs: &str) -> Spec<'static> {
    Spec {
        rule: "PRJ-SET-04",
        severity: Severity::WillFail,
        what: format!("setup `{setup}` names the work offset `{wcs}`, which the project does not have"),
        detail: format!("setup {setup}"),
        why: "The work offset places the whole program on the machine; with no such entity the posted coordinates have no origin to run from.".into(),
        values: None,
        fixes: vec![("Choose a work offset that exists, or add the missing one.", "The offset changes where the program runs on the machine.")],
    }
}

/// Axes on which the part lies outside the stock bounds.
fn axes_outside(lo: [f64; 3], hi: [f64; 3], slo: [f64; 3], shi: [f64; 3]) -> Vec<String> {
    let mut axes = Vec::new();
    for (i, ax) in ["x", "y", "z"].iter().enumerate() {
        if lo[i] < slo[i] - EPS || hi[i] > shi[i] + EPS {
            axes.push(format!(
                "{ax}: part {:.3} to {:.3}, stock {:.3} to {:.3}",
                lo[i], hi[i], slo[i], shi[i]
            ));
        }
    }
    axes
}

/// A part is reported only when it fits inside no stock. Only box stocks with
/// no transform are compared; if the project has any other stock the rule
/// stays silent, since the part may belong to that one (never guessed).
fn part_outside(
    label: &str,
    entities: &[Value],
    ops: &[&Value],
    stocks: &[&Value],
) -> Vec<Finding> {
    let bounds: Vec<_> = stocks.iter().map(|s| stock_bounds(s)).collect();
    if bounds.is_empty() || bounds.iter().any(Option::is_none) {
        return Vec::new();
    }
    let bounds: Vec<([f64; 3], [f64; 3])> = bounds.into_iter().flatten().collect();
    let mut seen: Vec<&str> = Vec::new();
    let mut out = Vec::new();
    for op in ops {
        let Some(src) = src_name(op) else {
            continue;
        };
        if seen.contains(&src) {
            continue;
        }
        seen.push(src);
        let Some(mesh) = entities
            .iter()
            .find(|e| e["name"].as_str() == Some(src) && e["facets"].is_array())
        else {
            continue;
        };
        let Some((lo, hi)) = (identity(mesh)).then(|| mesh_bounds(mesh)).flatten() else {
            continue;
        };
        let misses: Vec<Vec<String>> = bounds
            .iter()
            .map(|(slo, shi)| axes_outside(lo, hi, *slo, *shi))
            .collect();
        if misses.iter().any(Vec::is_empty) {
            continue;
        }
        // Show the stock that misses on the fewest axes (the likely intended one).
        let Some((k, axes)) = misses.iter().enumerate().min_by_key(|(_, m)| m.len()) else {
            continue;
        };
        let name = stocks[k]["name"].as_str().unwrap_or("Stock");
        out.push(build(label, Spec {
            rule: "PRJ-SET-02",
            severity: Severity::WillFail,
            what: format!("part `{src}` does not fit inside the stock"),
            detail: format!("stock {name}, part {src}"),
            why: "Where the part is outside the stock there is no material, so the finished part cannot be cut from this stock.".into(),
            values: Some((axes.join("; "), "part inside the stock on x, y and z".into())),
            fixes: vec![
                ("Make the stock larger on the axes shown.", "More material to cut and to buy."),
                ("Move the part or the stock so that they overlap as intended.", "The work offset changes with the part position."),
            ],
        }));
    }
    out
}

/// A finishing operation that runs before the roughing operation of its pair on
/// the same source: the roughing pass then cuts into the finished surface.
fn order(label: &str, ops: &[&Value], per_setup: bool) -> Vec<Finding> {
    fn info(o: &Value) -> Option<(i64, &str, &str, &str, Option<&str>)> {
        Some((
            o["operation"]["order"].as_i64()?,
            param_kind(o)?,
            src_name(o).unwrap_or(""),
            o["name"].as_str().unwrap_or("(unnamed operation)"),
            o["operation"]["setup"].as_str(),
        ))
    }
    let all: Vec<_> = ops.iter().filter_map(|o| info(o)).collect();
    let mut out = Vec::new();
    for (rough_kind, finish_kind) in ROUGH_THEN_FINISH {
        for (fo, fk, fsrc, fname, fsetup) in &all {
            if *fk != finish_kind {
                continue;
            }
            for (ro, rk, rsrc, rname, rsetup) in &all {
                if *rk == rough_kind
                    && rsrc == fsrc
                    && ro > fo
                    && (!per_setup || (fsetup.is_some() && fsetup == rsetup))
                {
                    out.push(build(label, Spec {
                        rule: "PRJ-OPS-02",
                        severity: Severity::Costly,
                        what: format!("finishing operation `{fname}` runs before roughing operation `{rname}`"),
                        detail: format!("operations {fname} (order {fo}), {rname} (order {ro})"),
                        why: "Roughing after finishing cuts into the finished surface, so the finish pass is lost or the part is spoiled.".into(),
                        values: Some((format!("finishing at order {fo}"), format!("after roughing at order {ro}"))),
                        fixes: vec![("Move the roughing operation before the finishing operation.", "None for the result; the tool changes may change.")],
                    }));
                }
            }
        }
    }
    out
}
