//! The machine list (CamCraftLabs#276): every entry is whole and sourced, the travel matches what
//! the maker publishes, the CamCraft file check is right, and the CLI and MCP take a machine.

mod common;

use common::data;
use machinability::machines::{self, MM_PER_INCH, Machine, lookup, search, short};
use machinability::mcp::handle;
use serde_json::{Value, json};
use std::process::Command;

fn all() -> Vec<Machine> {
    machines::all().expect("machines.json")
}

#[test]
fn every_machine_has_three_positive_strokes_and_a_source() {
    let list = all();
    assert!(list.len() >= 40, "{} machines", list.len());
    let mut ids = std::collections::BTreeSet::new();
    for m in &list {
        let at = &m.id;
        assert!(ids.insert(m.id.clone()), "{at}: id twice");
        assert!(
            m.travel_mm.iter().all(|x| x.is_finite() && *x > 0.0),
            "{at}: {:?}",
            m.travel_mm
        );
        for (what, v) in [
            ("maker", &m.maker),
            ("model", &m.model),
            ("source", &m.source),
            ("published", &m.published),
        ] {
            assert!(!v.trim().is_empty(), "{at}: no {what}");
        }
        assert!(
            m.read.len() == 10 && m.read.starts_with("20"),
            "{at}: date read {}",
            m.read
        );
        assert!(["mill", "router"].contains(&m.kind.as_str()), "{at}: kind");
        assert!(["in", "mm"].contains(&m.units.as_str()), "{at}: units");
    }
}

#[test]
fn the_travel_is_what_the_maker_publishes() {
    for m in all() {
        let per = if m.units == "in" { MM_PER_INCH } else { 1.0 };
        for x in m.travel_mm {
            let shown = short(x / per);
            assert!(
                m.published.contains(&shown),
                "{}: {shown} {} is not in '{}'",
                m.id,
                m.units,
                m.published
            );
        }
    }
}

#[test]
fn the_770mx_is_14_by_7_5_by_13_25_inches() {
    let m = lookup("tormach-770mx").expect("770MX");
    let inch: Vec<f64> = m.travel_mm.iter().map(|x| x / MM_PER_INCH).collect();
    for (got, want) in inch.iter().zip([14.0, 7.5, 13.25]) {
        assert!((got - want).abs() < 1e-9, "{inch:?}");
    }
    assert_eq!(
        machines::travel_text(&m),
        "355.6 x 190.5 x 336.55 mm (14 x 7.5 x 13.25 in)"
    );
}

#[test]
fn the_camcraft_check_follows_from_the_file_span() {
    let t = machines::table().expect("table");
    assert!(t.research.starts_with("https://github.com/"));
    assert_eq!(t.camcraft_commit.len(), 40);
    let close = |a: f64, b: f64| (a - b).abs() <= 0.01 * b;
    for m in &t.machines {
        let (Some(span), Some(check)) = (m.camcraft_span_mm, &m.camcraft_check) else {
            assert!(m.camcraft_file.is_none() || m.camcraft_check.is_none());
            continue;
        };
        let s = m.travel_mm;
        let want = if (0..3).all(|k| close(span[k], s[k])) {
            "same"
        } else if (0..3).all(|k| close(span[k] / 2.0, s[k])) {
            "half"
        } else {
            "differs"
        };
        assert_eq!(check, want, "{}: span {span:?}, stroke {s:?}", m.id);
        assert_eq!(
            m.camcraft_file.as_deref(),
            Some(format!("{}.mch", m.id).as_str())
        );
    }
    for l in &t.left_out {
        assert!(!l.why.is_empty(), "{}", l.camcraft_file);
        let id = l.camcraft_file.trim_end_matches(".mch");
        assert!(
            lookup(id).map(|m| m.id != id).unwrap_or(true),
            "{id} is left out and listed"
        );
    }
    // The plasma table and the lathes are not mills.
    for f in ["tormach-1300pl.mch", "tormach-8l.mch", "lathe.mch"] {
        assert!(t.left_out.iter().any(|l| l.camcraft_file == f), "{f}");
    }
}

#[test]
fn search_and_lookup() {
    let found = search("770").expect("search");
    assert_eq!(found.len(), 7, "{found:?}");
    assert!(
        found
            .iter()
            .all(|m| m.maker == "Tormach" && m.model.contains("770"))
    );
    assert_eq!(search("").expect("all").len(), all().len());
    assert_eq!(lookup("TORMACH-770MX.mch").expect("id").id, "tormach-770mx");
    assert_eq!(lookup("pcnc 440").expect("one match").id, "tormach-pcnc440");
    let many = lookup("770mx").expect_err("three match");
    assert!(many.contains("tormach-770mx-ml"), "{many}");
    assert!(
        lookup("no such mill")
            .expect_err("none")
            .contains("machinability machines")
    );
}

fn cli(args: &[&str]) -> (bool, String, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_machinability"))
        .args(args)
        .output()
        .expect("run machinability");
    (
        o.status.success(),
        String::from_utf8_lossy(&o.stdout).into(),
        String::from_utf8_lossy(&o.stderr).into(),
    )
}

#[test]
fn cli_lists_machines_and_takes_one() {
    let (ok, out, _) = cli(&["machines", "770mx"]);
    assert!(ok);
    assert_eq!(out.lines().count(), 3, "{out}");
    assert!(out.contains("14 x 7.5 x 13.25 in"), "{out}");
    let (ok, out, _) = cli(&["machines", "--format", "json"]);
    assert!(ok);
    let v: Value = serde_json::from_str(&out).expect("json");
    assert_eq!(v.as_array().map(Vec::len), Some(all().len()));

    // --machine gives the same analysis as --travel with the machine's travel.
    let part = data("parts/sharp_corner.brep.json");
    let t = lookup("tormach-xstech").expect("xsTECH").travel_mm;
    let travel = format!("{},{},{}", t[0], t[1], t[2]);
    let by_machine = cli(&[
        "analyze",
        &part,
        "--machine",
        "tormach-xstech",
        "--format",
        "json",
    ]);
    let by_travel = cli(&["analyze", &part, "--travel", &travel, "--format", "json"]);
    assert!(by_machine.0, "{}", by_machine.2);
    assert_eq!(by_machine.1, by_travel.1);

    let (ok, _, err) = cli(&[
        "analyze",
        &part,
        "--machine",
        "tormach-xstech",
        "--travel",
        "1,2,3",
    ]);
    assert!(!ok && err.contains("not both"), "{err}");
    let (ok, _, err) = cli(&["analyze", &part, "--machine", "no such mill"]);
    assert!(!ok && err.contains("not known"), "{err}");
}

fn call(args: Value) -> Value {
    let req = json!({"jsonrpc":"2.0","id":1,"method":"tools/call","params": args});
    serde_json::from_str(&handle(&req.to_string()).expect("reply")).expect("json")
}

#[test]
fn mcp_takes_a_machine_and_lists_them() {
    let r: Value = serde_json::from_str(
        &handle(&json!({"jsonrpc":"2.0","id":1,"method":"tools/list"}).to_string()).expect("list"),
    )
    .expect("json");
    let tools = r["result"]["tools"].as_array().expect("tools");
    assert!(tools.iter().any(|t| t["name"] == "list_machines"));
    assert!(tools[0]["inputSchema"]["properties"]["machine"].is_object());

    let r = call(json!({"name":"list_machines","arguments":{"query":"770"}}));
    let text = r["result"]["content"][0]["text"].as_str().expect("text");
    let list: Vec<Machine> = serde_json::from_str(text).expect("machines");
    assert_eq!(list.len(), 7);

    let s =
        machinability::mcp::settings_from(&json!({"machine": "tormach-770mx"})).expect("settings");
    assert_eq!(
        s.travel,
        Some(lookup("tormach-770mx").expect("770MX").travel_mm)
    );
    let e = machinability::mcp::settings_from(
        &json!({"machine": "tormach-770mx", "travel": [1, 2, 3]}),
    );
    assert!(e.expect_err("both").contains("not both"));

    // analyze_part takes the machine.
    let path = data("parts/sharp_corner.brep.json");
    let r = call(json!({"name":"analyze_part","arguments":{"path": path, "machine": "makera-z1"}}));
    assert_eq!(r["result"]["isError"], false, "{r}");
}
