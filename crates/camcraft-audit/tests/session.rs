//! A fake CamCraft session: the built binary, driven over stdio the way
//! CamCraft's external MCP client drives a server (#3812): `initialize`
//! with protocol 2025-06-18 and empty capabilities, `notifications/initialized`,
//! `tools/list`, `tools/call` with an arguments object and nothing else.
//! The tool names and schemas are checked by the same rules as CamCraft's.

use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};

use serde_json::{Value, json};

struct Session {
    child: std::process::Child,
    out: BufReader<std::process::ChildStdout>,
    next: u64,
}

impl Session {
    fn start(extra: &[&str]) -> Session {
        let mut child = Command::new(env!("CARGO_BIN_EXE_camcraft-audit"))
            .arg("mcp")
            .args(extra)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let out = BufReader::new(child.stdout.take().unwrap());
        Session {
            child,
            out,
            next: 0,
        }
    }

    fn send(&mut self, v: Value) {
        let stdin = self.child.stdin.as_mut().unwrap();
        writeln!(stdin, "{v}").unwrap();
        stdin.flush().unwrap();
    }

    fn request(&mut self, method: &str, params: Value) -> Value {
        self.next += 1;
        let id = self.next;
        self.send(json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params }));
        let mut line = String::new();
        self.out.read_line(&mut line).unwrap();
        let v: Value = serde_json::from_str(&line).unwrap();
        assert_eq!(v["id"], json!(id));
        v
    }

    fn handshake(&mut self) -> Value {
        let hello = self.request(
            "initialize",
            json!({ "protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": { "name": "camcraft", "version": "0" } }),
        );
        self.send(json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }));
        hello
    }

    fn call(&mut self, name: &str, args: Value) -> Value {
        self.request("tools/call", json!({ "name": name, "arguments": args }))
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        drop(self.child.stdin.take());
        let _ = self.child.wait();
    }
}

#[test]
fn handshake_matches_what_camcraft_requires() {
    let mut s = Session::start(&[]);
    let hello = s.handshake();
    assert_eq!(hello["result"]["protocolVersion"], "2025-06-18");
    assert!(hello["result"]["capabilities"]["tools"].is_object());
}

#[test]
fn listed_tools_pass_camcrafts_name_and_schema_checks() {
    let mut s = Session::start(&[]);
    s.handshake();
    let list = s.request("tools/list", json!({}));
    let tools = list["result"]["tools"].as_array().unwrap();
    let names: Vec<&str> = tools.iter().map(|t| t["name"].as_str().unwrap()).collect();
    assert_eq!(names, ["audit_nc", "audit_project", "audit_toolpath"]);
    for t in tools {
        let name = t["name"].as_str().unwrap();
        // CamCraft: letters, digits, '_' or '-'; `<id>__<name>` at most 64; the id is at most 32.
        assert!(
            name.bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
        );
        assert!(format!("{}__{name}", "x".repeat(32)).len() <= 64);
        let schema = &t["inputSchema"];
        assert_eq!(schema["type"], "object");
        for key in ["anyOf", "oneOf", "allOf", "not", "enum"] {
            assert!(schema.get(key).is_none(), "{name}: top-level {key}");
        }
        assert!(schema["properties"].is_object());
    }
}

#[test]
fn audit_nc_finds_a_seeded_fault_with_a_page() {
    let mut s = Session::start(&[]);
    s.handshake();
    let r = s.call(
        "audit_nc",
        json!({ "control": "fanuc-0if-mc", "program": "O0001\nG01 X5\nM30\n" }),
    );
    let res = &r["result"];
    assert_eq!(res["isError"], false);
    let text = res["content"][0]["text"].as_str().unwrap();
    assert!(text.contains("FANUC-0IF-MC-03"), "{text}");
    let first = &res["structuredContent"]["findings"][0];
    assert_eq!(first["location"]["line"], 2);
    assert!(first["why"]["source"]["page"].is_number());
}

#[test]
fn audit_nc_clean_program_has_no_findings() {
    let mut s = Session::start(&[]);
    s.handshake();
    let r = s.call(
        "audit_nc",
        json!({ "control": "grbl", "program": "G21\nG0 X0 Y0\nM2\n" }),
    );
    assert_eq!(r["result"]["structuredContent"]["findings"], json!([]));
}

#[test]
fn bad_calls_are_json_rpc_errors_and_failed_audits_are_tool_errors() {
    let mut s = Session::start(&[]);
    s.handshake();
    assert_eq!(s.call("nope", json!({}))["error"]["code"], -32602);
    assert_eq!(
        s.call("audit_nc", json!({ "control": "grbl" }))["error"]["code"],
        -32602
    );
    let both = s.call(
        "audit_nc",
        json!({ "control": "grbl", "program": "G0", "path": "a.nc" }),
    );
    assert_eq!(both["error"]["code"], -32602);
    let r = s.call("audit_nc", json!({ "control": "nope", "program": "G0" }));
    assert_eq!(r["result"]["isError"], true);
    assert_eq!(
        s.request("resources/list", json!({}))["error"]["code"],
        -32601
    );
}

#[test]
fn files_are_limited_by_extension_and_root() {
    let dir = std::env::temp_dir().join(format!("camcraft-audit-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let nc = dir.join("a.nc");
    std::fs::write(&nc, "O0001\nG01 X5\nM30\n").unwrap();
    std::fs::write(dir.join("secret.pem"), "x").unwrap();
    let other = std::env::temp_dir().join(format!("camcraft-audit-out-{}.nc", std::process::id()));
    std::fs::write(&other, "G0\n").unwrap();

    let mut s = Session::start(&["--root", dir.to_str().unwrap()]);
    s.handshake();
    let ok = s.call(
        "audit_nc",
        json!({ "control": "fanuc-0if-mc", "path": nc.to_str().unwrap() }),
    );
    assert_eq!(ok["result"]["isError"], false);
    let ext = s.call(
        "audit_nc",
        json!({ "control": "grbl", "path": dir.join("secret.pem").to_str().unwrap() }),
    );
    assert_eq!(ext["result"]["isError"], true);
    let out = s.call(
        "audit_nc",
        json!({ "control": "grbl", "path": other.to_str().unwrap() }),
    );
    assert!(
        out["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("outside")
    );
    let _ = std::fs::remove_dir_all(&dir);
    let _ = std::fs::remove_file(&other);
}

#[test]
fn audit_project_reads_a_camproj_by_path() {
    let dir = std::env::temp_dir().join(format!("camcraft-audit-p-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let p = dir.join("a.camproj");
    let ent = json!([
        { "name": "Op", "kind": "operation", "operation": { "tool": "GONE", "params": {} } },
        { "name": "Stock", "kind": "stock", "stock": { "cylinder": { "diameter": 1.0, "height": 1.0 } } }
    ]);
    std::fs::write(&p, json!({ "version": 85, "entities": ent }).to_string()).unwrap();
    let mut s = Session::start(&[]);
    s.handshake();
    let r = s.call("audit_project", json!({ "path": p.to_str().unwrap() }));
    assert_eq!(
        r["result"]["structuredContent"]["findings"][0]["rule_id"],
        "PRJ-TOOL-01"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn findings_are_capped_with_a_note() {
    let dir = std::env::temp_dir().join(format!("camcraft-audit-cap-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let p = dir.join("many.camproj");
    let ent: Vec<Value> = (0..250)
        .map(|i| {
            json!({ "name": format!("T{i}"), "kind": "tool", "tool": {
            "kind": "end_mill", "diameter": 6.0, "flute_len": 15.0, "feed": 1800.0,
            "rpm": 9500.0, "flutes": 4, "number": i + 1 } })
        })
        .collect();
    std::fs::write(&p, json!({ "version": 85, "entities": ent }).to_string()).unwrap();
    let mut s = Session::start(&[]);
    s.handshake();
    let r = s.call("audit_project", json!({ "path": p.to_str().unwrap() }));
    let res = &r["result"];
    assert_eq!(
        res["structuredContent"]["findings"]
            .as_array()
            .map(Vec::len),
        Some(200)
    );
    assert!(
        res["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("50 more finding(s)")
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn audit_project_reads_the_posted_program_when_it_is_given() {
    let dir = std::env::temp_dir().join(format!("camcraft-audit-n-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    // A pocket project whose posted program has no section for the operation.
    let p = dir.join("a.camproj");
    let ent = json!([
        { "name": "Pocket1", "kind": "operation", "operation": {
            "tool": "EM6",
            "params": { "pocket": { "stepdown": 2.0, "feed": 1200.0,
                "clearance_z": { "reference": "fixed", "offset": 25.0 } } } } },
        { "name": "EM6", "kind": "tool", "tool": {
            "kind": "end_mill", "diameter": 6.0, "flute_len": 15.0, "feed": 1800.0,
            "rpm": 9500.0, "flutes": 4, "number": 1 } },
        { "name": "Stock", "kind": "stock", "translation": [0.0, 0.0, 0.0],
            "rotation": [0.0, 0.0, 0.0, 1.0],
            "stock": { "box": { "dx": 10.0, "dy": 10.0, "dz": 10.0 } } }
    ]);
    std::fs::write(&p, json!({ "version": 85, "entities": ent }).to_string()).unwrap();
    let nc = dir.join("a.nc");
    std::fs::write(&nc, "(OPERATION: Other - X)\nG00 X1. Y1. Z25.\nM30\n").unwrap();
    let mut s = Session::start(&[]);
    s.handshake();
    let r = s.call(
        "audit_project",
        json!({ "path": p.to_str().unwrap(), "nc": nc.to_str().unwrap() }),
    );
    let res = &r["result"];
    assert_eq!(res["isError"], false);
    let ids: Vec<&str> = res["structuredContent"]["findings"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f["rule_id"].as_str().unwrap())
        .collect();
    assert!(ids.contains(&"PRJ-NC-01"), "{ids:?}");
    // Without the program the posted-output checks do not run.
    let r = s.call("audit_project", json!({ "path": p.to_str().unwrap() }));
    let ids: Vec<&str> = r["result"]["structuredContent"]["findings"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f["rule_id"].as_str().unwrap())
        .collect();
    assert!(!ids.contains(&"PRJ-NC-01"), "{ids:?}");
    // The setup sheet: compared when it is one, an error when it is not.
    let sheet = dir.join("a.txt");
    std::fs::write(
        &sheet,
        "SETUP SHEET - Implicit\n\nOPERATIONS (program order)\n",
    )
    .unwrap();
    let args = json!({ "path": p.to_str().unwrap(), "sheet": sheet.to_str().unwrap() });
    let r = s.call("audit_project", args.clone());
    let text = r["result"]["content"][0]["text"].as_str().unwrap();
    assert!(text.contains("PRJ-DOC-04"), "{text}");
    std::fs::write(&sheet, "no sheet\n").unwrap();
    let r = s.call("audit_project", args);
    assert_eq!(r["result"]["isError"], true);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn audit_toolpath_limits_its_arguments_and_paths() {
    let dir = std::env::temp_dir().join(format!("camcraft-audit-t-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut s = Session::start(&["--root", dir.to_str().unwrap()]);
    s.handshake();
    // Bad argument shapes are JSON-RPC errors.
    assert_eq!(
        s.call(
            "audit_toolpath",
            json!({ "camcraft": dir.to_str().unwrap() })
        )["error"]["code"],
        -32602
    );
    assert_eq!(
        s.call(
            "audit_toolpath",
            json!({ "cases": 5, "camcraft": dir.to_str().unwrap() })
        )["error"]["code"],
        -32602
    );
    assert_eq!(
        s.call(
            "audit_toolpath",
            json!({ "cases": "c.toml", "camcraft": dir.to_str().unwrap(), "sim": "yes" })
        )["error"]["code"],
        -32602
    );
    // A missing case file is a tool error, not a protocol error.
    let missing = s.call(
        "audit_toolpath",
        json!({ "cases": dir.join("none.toml").to_str().unwrap(), "camcraft": dir.to_str().unwrap() }),
    );
    assert_eq!(missing["result"]["isError"], true);
    // A checkout outside the root is refused.
    let outside = s.call(
        "audit_toolpath",
        json!({ "cases": dir.join("c.toml").to_str().unwrap(), "camcraft": "/" }),
    );
    assert_eq!(outside["result"]["isError"], true);
    assert!(
        outside["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("outside")
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn garbage_line_gets_a_parse_error_and_the_session_goes_on() {
    let mut s = Session::start(&[]);
    let stdin = s.child.stdin.as_mut().unwrap();
    writeln!(stdin, "not json").unwrap();
    stdin.flush().unwrap();
    let mut line = String::new();
    s.out.read_line(&mut line).unwrap();
    assert_eq!(
        serde_json::from_str::<Value>(&line).unwrap()["error"]["code"],
        -32700
    );
    s.handshake();
}
