//! `audit_project` rules for the setup (stock, setups) and for the order of
//! operations. Provenance: our own checks on the project's own data; the file
//! layout is read from CamCraft's catalog projects (stock `box` with its
//! translation at the centre of x and y and the bottom in z; `setup.stock`;
//! `operation.order`, `operation.src.entity`).

use findings::{Finding, Severity};
use serde_json::Value;

use crate::audit_project::{Spec, build, number};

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

fn identity(e: &Value) -> bool {
    let t = e["translation"].as_array();
    let r = e["rotation"].as_array();
    let f = |a: Option<&Vec<Value>>, want: [f64; 4]| {
        a.is_some_and(|a| {
            a.iter().enumerate().all(|(i, v)| {
                v.as_f64()
                    .is_some_and(|x| (x - want.get(i).copied().unwrap_or(0.0)).abs() < 1e-9)
            })
        })
    };
    f(t, [0.0; 4]) && f(r, [0.0, 0.0, 0.0, 1.0])
}

/// Bounds of a mesh entity: `[min, max]` for x, y, z.
fn mesh_bounds(e: &Value) -> Option<([f64; 3], [f64; 3])> {
    let mut lo = [f64::INFINITY; 3];
    let mut hi = [f64::NEG_INFINITY; 3];
    for tri in e["facets"].as_array()? {
        for p in tri.as_array()? {
            for (i, c) in p.as_array()?.iter().enumerate().take(3) {
                let v = c.as_f64()?;
                lo[i] = lo[i].min(v);
                hi[i] = hi[i].max(v);
            }
        }
    }
    lo.iter().all(|x| x.is_finite()).then_some((lo, hi))
}

/// The findings of the setup and operation-order rules.
pub fn check(label: &str, entities: &[Value]) -> Vec<Finding> {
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
    for e in entities.iter().filter(|e| kind_of(e) == "setup") {
        if let Some(name) = e["setup"]["stock"].as_str()
            && !name.is_empty()
            && !entities.iter().any(|x| x["name"].as_str() == Some(name))
        {
            out.push(build(
                label,
                setup_stock(e["name"].as_str().unwrap_or("(unnamed setup)"), name),
            ));
        }
    }
    // The operation does not record its setup, so `order` is only comparable
    // when the project has at most one setup.
    let setups = entities.iter().filter(|e| kind_of(e) == "setup").count();
    if setups <= 1 {
        out.extend(order(label, &ops));
    }
    out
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

/// Bounds `[lo, hi]` of a box stock with no rotation (the shape that the
/// catalog writes). Any other stock gives `None`.
fn stock_bounds(st: &Value) -> Option<([f64; 3], [f64; 3])> {
    let b = &st["stock"]["box"];
    let (dx, dy, dz) = (number(b, "dx")?, number(b, "dy")?, number(b, "dz")?);
    let t = st["translation"].as_array().filter(|t| t.len() == 3)?;
    let r = st["rotation"].as_array().filter(|r| r.len() == 4)?;
    for (v, w) in r.iter().zip([0.0, 0.0, 0.0, 1.0]) {
        if (v.as_f64()? - w).abs() >= 1e-9 {
            return None;
        }
    }
    let c: Vec<f64> = t.iter().filter_map(Value::as_f64).collect();
    if c.len() != 3 {
        return None;
    }
    Some((
        [c[0] - dx / 2.0, c[1] - dy / 2.0, c[2]],
        [c[0] + dx / 2.0, c[1] + dy / 2.0, c[2] + dz],
    ))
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
        let Some(src) = op["operation"]["src"]["entity"]["name"].as_str() else {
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
fn order(label: &str, ops: &[&Value]) -> Vec<Finding> {
    fn info(o: &Value) -> Option<(i64, &str, &str, &str)> {
        Some((
            o["operation"]["order"].as_i64()?,
            param_kind(o)?,
            o["operation"]["src"]["entity"]["name"]
                .as_str()
                .unwrap_or(""),
            o["name"].as_str().unwrap_or("(unnamed operation)"),
        ))
    }
    let all: Vec<_> = ops.iter().filter_map(|o| info(o)).collect();
    let mut out = Vec::new();
    for (rough_kind, finish_kind) in ROUGH_THEN_FINISH {
        for (fo, fk, fsrc, fname) in &all {
            if *fk != finish_kind {
                continue;
            }
            for (ro, rk, rsrc, rname) in &all {
                if *rk == rough_kind && rsrc == fsrc && ro > fo {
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
