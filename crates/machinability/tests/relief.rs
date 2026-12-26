//! Corner relief (CamCraftLabs#1285) through the CLI and the MCP tool, with stand-ins for
//! SolidCraft and the STEP reader (fix_stub.sh, reader_map_stub.sh): SolidCraft "returns" the
//! stored changed part of data/machinability/relief/ (tools/solidcraft-parts/relief/relief.py
//! made it, and measures the real thing in CI). The names are the same in both, and in the
//! plugin (crates/machinability-plugin/tests/relieve_words.rs).

mod common;

use common::{data, sh};
use machinability::fix::SHARP_CORNER;
use machinability::mcp;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::process::Output;
use std::sync::Mutex;

/// The MCP test sets variables of this process.
static ENV: Mutex<()> = Mutex::new(());

fn tmp(tag: &str) -> PathBuf {
    std::env::temp_dir().join(format!("machinability-relief-{}-{tag}", std::process::id()))
}

/// The variables of the stand-ins: SolidCraft writes `fixed` for the part `turned`.
fn stubs(fixed: &str, script: &Path) -> Vec<(&'static str, String)> {
    let dir = env!("CARGO_MANIFEST_DIR");
    let step = |name: &str| data(&format!("relief/{name}.step"));
    let brep = |name: &str| data(&format!("relief/{name}.brep.json"));
    let map: Vec<String> = ["turned", "turned-diagonal"]
        .iter()
        .map(|n| format!("{}={}", step(n), brep(n)))
        .collect();
    vec![
        (
            "MACHINABILITY_SOLIDCRAFT",
            format!("{} \"{dir}/tests/fix_stub.sh\" \"{}\"", sh(), step(fixed)),
        ),
        (
            "MACHINABILITY_READER",
            format!("{} \"{dir}/tests/reader_map_stub.sh\"", sh()),
        ),
        ("READER_MAP", map.join("\n")),
        ("STUB_SCRIPT", script.to_string_lossy().into_owned()),
    ]
}

fn cli(tag: &str, fixed: &str, args: &[&str]) -> (Output, PathBuf, Option<Value>) {
    let (script, out) = (tmp(&format!("{tag}.json")), tmp(&format!("{tag}.step")));
    let run = std::process::Command::new(env!("CARGO_BIN_EXE_machinability"))
        .args(["fix", &data("relief/turned.step"), "--rule", SHARP_CORNER])
        .arg("--out")
        .arg(&out)
        .args(args)
        .envs(stubs(fixed, &script))
        .output()
        .expect("run the CLI");
    let sent = std::fs::read(&script)
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok());
    std::fs::remove_file(script.with_extension("json.out")).ok();
    std::fs::remove_file(&script).ok();
    (run, out, sent)
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

#[test]
fn the_cli_relieves_the_corners_with_one_cylinder_cut_each() {
    let (run, out, sent) = cli("cli", "turned-diagonal", &["--shape", "diagonal"]);
    let said = text(&run.stdout);
    assert!(run.status.success(), "{said}\n{}", text(&run.stderr));
    assert!(said.contains("4 corner(s) relieved with R3.90"), "{said}");
    assert!(said.contains("gone (4):"), "{said}");
    let sent = sent.expect("the script");
    let commands = sent["commands"].as_array().expect("commands");
    assert_eq!(commands.len(), 4);
    for c in commands {
        assert_eq!(c["command"], "solid.cylinder");
        assert_eq!(c["params"]["operation"], "cut");
        assert_eq!(c["params"]["radius"], "3.9000000000000004mm");
    }
    assert_eq!(
        std::fs::read(&out).ok(),
        std::fs::read(data("relief/turned-diagonal.step")).ok()
    );
    std::fs::remove_file(&out).ok();
}

#[test]
fn a_relief_that_did_not_take_is_refused_and_nothing_is_written() {
    // SolidCraft "returns" the part unchanged; then a relief of another radius.
    for (tag, fixed, more, want) in [
        ("same", "turned", vec![], "still finds sharp corners"),
        (
            "other",
            "turned-diagonal",
            vec!["--radius", "3"],
            "of the reliefs",
        ),
    ] {
        let mut args = vec!["--shape", "diagonal"];
        args.extend(more);
        let (run, out, _) = cli(tag, fixed, &args);
        let said = text(&run.stderr);
        assert!(!run.status.success());
        assert!(said.contains(want), "{said}");
        assert!(!out.exists(), "nothing is written");
    }
}

#[test]
fn bad_words_and_corners_without_room_are_refused_before_solidcraft_runs() {
    for (args, want) in [
        (
            vec!["--shape", "square"],
            "the shape is round, diagonal or side",
        ),
        (
            vec!["--shape", "diagonal", "--wall", "long"],
            "goes with the shape side only",
        ),
        (
            vec!["--shape", "side", "--wall", "999"],
            "is not a wall of this corner",
        ),
        (
            vec!["--shape", "diagonal", "--seal-face", "999"],
            "the part has no face 999",
        ),
        (
            vec!["--shape", "side", "--radius", "9.9"],
            "no corner can be relieved",
        ),
    ] {
        let (run, out, sent) = cli("bad", "turned", &args);
        let said = text(&run.stderr);
        assert!(!run.status.success(), "{args:?}");
        assert!(said.contains(want), "{args:?}: {said}");
        assert!(sent.is_none() && !out.exists(), "{args:?}");
    }
}

#[test]
fn the_mcp_tool_takes_the_same_words() {
    let _guard = ENV.lock().unwrap_or_else(|e| e.into_inner());
    let (script, out) = (tmp("mcp.json"), tmp("mcp.step"));
    let vars = stubs("turned-diagonal", &script);
    for (k, v) in &vars {
        unsafe { std::env::set_var(k, v) };
    }
    let call = |more: Value| {
        let mut args =
            json!({"path": data("relief/turned.step"), "rule": SHARP_CORNER, "out": out});
        if let (Some(a), Some(m)) = (args.as_object_mut(), more.as_object()) {
            a.extend(m.clone());
        }
        let ask = json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call",
                         "params": {"name": "apply_fix", "arguments": args}});
        let reply = mcp::handle(&ask.to_string()).expect("reply");
        serde_json::from_str::<Value>(&reply).expect("json")
    };
    let good = call(json!({"shape": "diagonal", "square_fit": true}));
    let bad = call(json!({"shape": "square"}));
    // Every face seals: no corner is left to relieve.
    let sealed = call(json!({"shape": "side", "wall": "long",
                             "seal_faces": (0..11).collect::<Vec<usize>>()}));
    let no_face = call(json!({"shape": "diagonal", "seal_faces": [999]}));
    for (k, _) in &vars {
        unsafe { std::env::remove_var(k) };
    }
    assert_eq!(good["result"]["isError"], false, "{good}");
    let said = good["result"]["content"][0]["text"].as_str().expect("text");
    let v: Value = serde_json::from_str(said).expect("result json");
    assert_eq!(v["outcome"]["corners"], 4);
    assert_eq!(v["outcome"]["new"], json!([]));
    // The chosen corners without room; every one of these had it.
    assert_eq!(v["left"], json!([]));
    for (reply, want) in [
        (&bad, "the shape is round"),
        (&sealed, "seals"),
        (&no_face, "the part has no face 999"),
    ] {
        assert!(reply.to_string().contains(want), "{reply}");
        assert!(
            reply["result"]["isError"] == true || reply.get("error").is_some(),
            "{reply}"
        );
    }
    let list = mcp::handle(r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#).expect("list");
    for word in ["\"shape\"", "\"wall\"", "\"square_fit\"", "\"seal_faces\""] {
        assert!(list.contains(word), "{word}");
    }
    for f in [script.with_extension("json.out"), script, out] {
        std::fs::remove_file(f).ok();
    }
}
