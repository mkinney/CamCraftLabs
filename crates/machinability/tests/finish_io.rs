//! The required finish (CamCraftLabs#292) in the CLI (`--finish`, `finishes`, `--help`), the MCP
//! input `finish`, the docs and the finding text: each Ra choice says what it means, with its
//! microinch value, everywhere it is shown.

mod common;

use common::data;
use machinability::finish::grades;
use machinability::mcp::{handle, settings_from};
use machinability::{Settings, analyze_file};
use serde_json::{Value, json};

fn cli(args: &[&str]) -> (bool, String, String) {
    let o = std::process::Command::new(env!("CARGO_BIN_EXE_machinability"))
        .args(args)
        .output()
        .expect("run machinability");
    (
        o.status.success(),
        String::from_utf8_lossy(&o.stdout).into_owned(),
        String::from_utf8_lossy(&o.stderr).into_owned(),
    )
}

#[test]
fn the_cli_takes_the_finish_and_refuses_a_bad_one() {
    let part = data("parts/clean.brep.json");
    let (ok, out, err) = cli(&["analyze", &part, "--finish", "63uin"]);
    assert!(ok, "{err}");
    // The score table names the rule by its title and short id (CamCraftLabs#282 layout).
    let row = |out: &str| {
        out.lines()
            .any(|l| l.contains("Finer surface finish") && l.contains(" FINISH "))
    };
    assert!(row(&out) && out.contains("Ra 1.6 µm (63 µin)"), "{out}");
    let (ok, out, _) = cli(&["analyze", &part, "--finish", "standard"]);
    assert!(
        ok && !row(&out) && !out.contains("Finer surface finish"),
        "{out}"
    );
    let (ok, _, err) = cli(&["analyze", &part, "--finish", "bogus"]);
    assert!(!ok && err.contains("finish 'bogus'"), "{err}");
}

#[test]
fn finishes_and_help_say_what_each_ra_means() {
    let (ok, list, err) = cli(&["finishes"]);
    assert!(ok, "{err}");
    let (ok, help, err) = cli(&["--help"]);
    assert!(ok, "{err}");
    assert!(
        help.contains("--finish") && help.contains("machinability finishes"),
        "{help}"
    );
    for g in grades().expect("finish.json") {
        let line = format!("{} µm ({} µin)", g.ra_um, g.ra_uin);
        for text in [&list, &help] {
            let at = text
                .lines()
                .find(|l| l.contains(&line))
                .unwrap_or_else(|| panic!("no line for {line}: {text}"));
            assert!(at.contains(&g.like) && at.contains(&g.use_), "{at}");
        }
    }
    assert!(
        list.contains("smaller is smoother") && list.contains("Fitzpatrick"),
        "{list}"
    );
    assert!(
        list.contains("3.2 µm (125 µin), standard (the default)"),
        "{list}"
    );
    let (ok, json_text, err) = cli(&["finishes", "--format", "json"]);
    assert!(ok, "{err}");
    let v: Value = serde_json::from_str(&json_text).expect("json");
    assert_eq!(v.as_array().map(Vec::len), Some(6), "{v}");
    assert_eq!(v[2]["ra_uin"], 63.0);
    let (ok, _, err) = cli(&["finishes", "--format", "xml"]);
    assert!(!ok && err.contains("xml"), "{err}");
}

#[test]
fn the_mcp_input_finish_is_read_and_checked() {
    let near = |v: Value, want: f64| {
        let s = settings_from(&json!({ "finish": v })).unwrap_or_else(|e| panic!("{e}"));
        assert!(
            (s.finish_ra - want).abs() < 1e-6,
            "{} not {want}",
            s.finish_ra
        );
    };
    near(json!("standard"), 3.2);
    near(json!(0.8), 0.8);
    near(json!("0.4"), 0.4);
    near(json!("63uin"), 63.0 * 0.0254);
    near(Value::Null, 3.2);
    assert_eq!(settings_from(&json!({})).expect("no finish").finish_ra, 3.2);
    assert!(settings_from(&json!({ "finish": [1.6] })).is_err());
    assert!(settings_from(&json!({ "finish": "rough" })).is_err());
    assert!(settings_from(&json!({ "finish": 900 })).is_err());
}

#[test]
fn the_mcp_tools_describe_each_ra_choice() {
    let reply = handle(r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#).expect("a reply");
    let v: Value = serde_json::from_str(&reply).expect("json");
    let tools = v["result"]["tools"].as_array().expect("tools");
    for name in ["analyze_part", "render_findings", "apply_fix"] {
        let t = tools.iter().find(|t| t["name"] == name).expect(name);
        let d = t["inputSchema"]["properties"]["finish"]["description"]
            .as_str()
            .unwrap_or_else(|| panic!("{name} has no finish input"));
        assert!(
            d.contains("maximum") && d.contains("smaller is smoother"),
            "{d}"
        );
        for g in grades().expect("finish.json") {
            assert!(
                d.contains(&format!("{} µm ({} µin): {}", g.ra_um, g.ra_uin, g.like)),
                "{name}: {d}"
            );
        }
    }
    // the analysis of the MCP tool takes it
    let path = data("parts/clean.brep.json");
    let call = json!({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"analyze_part","arguments":{"path": path, "finish": 0.8}}});
    let reply = handle(&call.to_string()).expect("a reply");
    let v: Value = serde_json::from_str(&reply).expect("json");
    let text = v["result"]["content"][0]["text"].as_str().expect("text");
    assert!(
        text.contains("MACH-FINISH") && text.contains("Ra 0.8 µm (32 µin)"),
        "{text}"
    );
}

#[test]
fn the_docs_say_what_each_ra_means() {
    let docs = include_str!("../../../docs/machinability.md");
    let t = machinability::finish::table().expect("finish.json");
    assert!(docs.contains(&t.ra), "the Ra line");
    for g in &t.grades {
        let row = format!("| {} | {} | {} | {} |", g.ra_um, g.ra_uin, g.like, g.use_);
        assert!(
            docs.contains(&row),
            "docs/machinability.md has no row {row}"
        );
    }
}

/// The finding of each finer choice repeats what the choice means.
#[test]
fn the_finding_says_what_the_required_ra_means() {
    for g in grades()
        .expect("finish.json")
        .iter()
        .filter(|g| g.ra_um < 3.0)
    {
        let s = Settings {
            finish_ra: g.ra_um,
            material: "steel-1018".into(),
            ..Settings::default()
        };
        let a = analyze_file(&data("parts/clean.brep.json"), &s).expect("analyze");
        let f: Vec<_> = a
            .report
            .findings
            .iter()
            .filter(|f| f.rule_id == "MACH-FINISH")
            .collect();
        assert!(!f.is_empty(), "Ra {}", g.ra_um);
        for f in f {
            assert!(
                f.why.text.contains(&g.like),
                "Ra {}: {}",
                g.ra_um,
                f.why.text
            );
            assert!(f.validate().is_ok(), "{:?}", f.validate());
        }
    }
}
