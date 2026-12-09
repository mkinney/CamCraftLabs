//! The `audit_toolpath` tool over a real session: the tool offers no `host`
//! (its caller is a model, and a `host` from the call could be an ssh option
//! that runs a command), and every case path stays inside the checkout it
//! names. The session shape is the one `session.rs` drives: `initialize`
//! with protocol 2025-06-18, then `tools/list` and `tools/call`.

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
        Session::start_with_path(extra, None)
    }

    /// `path`, when given, is the server's `PATH` (a stub `docker` first).
    fn start_with_path(extra: &[&str], path: Option<&std::ffi::OsStr>) -> Session {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_camcraft-audit"));
        if let Some(p) = path {
            cmd.env("PATH", p);
        }
        let mut child = cmd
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
fn audit_toolpath_offers_no_host_and_refuses_one() {
    let dir = std::env::temp_dir().join(format!("camcraft-audit-h-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let pwned = dir.join("PWNED");
    let mut s = Session::start(&["--root", dir.to_str().unwrap()]);
    s.handshake();
    // The tool does not offer a `host`, and it is not read-only or closed:
    // it starts `docker exec` on this machine.
    let list = s.request("tools/list", json!({}));
    let tool = list["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["name"] == "audit_toolpath")
        .unwrap();
    assert!(tool["inputSchema"]["properties"].get("host").is_none());
    assert_eq!(tool["annotations"]["readOnlyHint"], false);
    assert_eq!(tool["annotations"]["openWorldHint"], true);
    // An ssh option in `host` is a bad call, before anything runs: the old
    // hole passed it to ssh, where `-oProxyCommand=...` ran `touch`. No
    // process may start, so the marker file must not appear.
    let r = s.call(
        "audit_toolpath",
        json!({
            "cases": dir.join("c.toml").to_str().unwrap(),
            "camcraft": dir.to_str().unwrap(),
            "host": format!("-oProxyCommand=touch {}", pwned.display()),
        }),
    );
    assert_eq!(r["error"]["code"], -32602);
    assert!(
        r["error"]["message"]
            .as_str()
            .unwrap()
            .contains("`host` is not accepted"),
        "{r:?}"
    );
    assert!(!pwned.exists());
    let _ = std::fs::remove_dir_all(&dir);
}

/// A case file in cl-check's format, with `cam` as its `cam_container`:
/// the harness the server runs with by default is the pilot's
/// (`pilot/clcheck/containers.sh`), and any other container is a refusal.
fn case_file(cam: &str) -> String {
    case_file_for(cam, "../escape.nc")
}

/// The same case file, with `nc` as its program.
fn case_file_for(cam: &str, nc: &str) -> String {
    format!(
        r#"[tolerance]
gouge = 0.01
stock_to_leave = 0.1
stock_to_leave_levels = 3
sample_step = 0.5
sim_gouge = 0.01
leftover = 0.1
sim_resolution = 0.5
envelope_grid = 2.0
envelope_dilate = 0.5
cluster = 1.0
axis_degrees = 0.01

[harness]
ocl_container = "labs-clcheck-ocl"
cam_container = "{cam}"
camcraft_dir = "/w/cc"
work_dir = "/w/out"
py_dir = "/w/py"

[[case]]
name = "esc"
nc = "{nc}"
mesh = "m.stl"
stock_min = [0.0, 0.0, 0.0]
stock_max = [10.0, 10.0, 10.0]
stock_to_leave = 0.0

[[case.op]]
name = "op"
tool = "EM6"
tool_number = 1
shape = "flat"
diameter = 6.0
floor_z = 0.0
"#
    )
}

#[test]
fn audit_toolpath_refuses_case_paths_that_leave_the_checkout() {
    let dir = std::env::temp_dir().join(format!("camcraft-audit-esc-{}", std::process::id()));
    let checkout = dir.join("camcraft");
    std::fs::create_dir_all(&checkout).unwrap();
    // The escape target exists, so the run judges the path, not a missing
    // file: `..` in the case file must not leave the checkout it names.
    std::fs::write(
        dir.join("escape.nc"),
        "(OPERATION: E - E)\nG00 X0. Y0. Z5.\n",
    )
    .unwrap();
    std::fs::write(checkout.join("m.stl"), "solid").unwrap();
    // The harness is the operator's (the pilot's default); only the `nc`
    // path leaves the checkout, so the run must refuse that path.
    std::fs::write(dir.join("c.toml"), case_file("labs-clcheck-cam")).unwrap();
    let mut s = Session::start(&["--root", dir.to_str().unwrap()]);
    s.handshake();
    let r = s.call(
        "audit_toolpath",
        json!({
            "cases": dir.join("c.toml").to_str().unwrap(),
            "camcraft": checkout.to_str().unwrap(),
        }),
    );
    let res = &r["result"];
    assert_eq!(res["isError"], true);
    assert!(
        res["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("leaves the CamCraft checkout"),
        "{res:?}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn audit_toolpath_refuses_a_case_file_that_names_another_container() {
    let dir = std::env::temp_dir().join(format!("camcraft-audit-cont-{}", std::process::id()));
    let checkout = dir.join("camcraft");
    std::fs::create_dir_all(&checkout).unwrap();
    std::fs::write(checkout.join("m.stl"), "solid").unwrap();
    std::fs::write(
        checkout.join("escape.nc"),
        "(OPERATION: E - E)\nG00 X0. Y0. Z5.\n",
    )
    .unwrap();
    std::fs::write(dir.join("c.toml"), case_file("someone-elses-container")).unwrap();
    let mut s = Session::start(&["--root", dir.to_str().unwrap()]);
    s.handshake();
    // The case file is data a model may have written: its containers and
    // the paths inside them must not select what runs on the docker host.
    let r = s.call(
        "audit_toolpath",
        json!({
            "cases": dir.join("c.toml").to_str().unwrap(),
            "camcraft": checkout.to_str().unwrap(),
        }),
    );
    let res = &r["result"];
    assert_eq!(res["isError"], true);
    assert!(
        res["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("not the operator's harness"),
        "{res:?}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// Runs `audit_toolpath` over one case whose program is `nc`, with a stub
/// `docker` first on the server's `PATH`: it stands in for the OpenCAMLib
/// container and answers every drop-cutter query with Z 0 (a flat part top
/// at Z 0). Returns the rule ids of the findings.
#[cfg(unix)]
fn run_with_stub_oracle(tag: &str, nc: &str) -> Vec<String> {
    use std::os::unix::fs::PermissionsExt;
    let dir = std::env::temp_dir().join(format!("camcraft-audit-{tag}-{}", std::process::id()));
    let checkout = dir.join("camcraft");
    let bin = dir.join("bin");
    std::fs::create_dir_all(&checkout).unwrap();
    std::fs::create_dir_all(&bin).unwrap();
    let docker = bin.join("docker");
    // `docker exec -i <container> python3 ocl_drop.py ...` reads one query
    // per line and writes one Z per line.
    std::fs::write(&docker, "#!/bin/sh\nwhile read -r _; do echo 0.0; done\n").unwrap();
    std::fs::set_permissions(&docker, std::fs::Permissions::from_mode(0o755)).unwrap();
    std::fs::write(checkout.join("m.stl"), "solid").unwrap();
    std::fs::write(checkout.join("cut.nc"), nc).unwrap();
    std::fs::write(
        dir.join("c.toml"),
        case_file_for("labs-clcheck-cam", "cut.nc"),
    )
    .unwrap();
    let mut path = std::ffi::OsString::from(bin.as_os_str());
    if let Some(old) = std::env::var_os("PATH") {
        path.push(":");
        path.push(old);
    }
    let mut s = Session::start_with_path(&["--root", dir.to_str().unwrap()], Some(&path));
    s.handshake();
    let r = s.call(
        "audit_toolpath",
        json!({
            "cases": dir.join("c.toml").to_str().unwrap(),
            "camcraft": checkout.to_str().unwrap(),
        }),
    );
    let res = &r["result"];
    assert_eq!(res["isError"], false, "{r:?}");
    let report: findings::Report =
        serde_json::from_value(res["structuredContent"].clone()).unwrap();
    // Every finding carries every field of the shared form (CamCraftLabs#34).
    for f in &report.findings {
        f.validate().unwrap_or_else(|e| panic!("form: {e}"));
    }
    let ids = report.findings.into_iter().map(|f| f.rule_id).collect();
    let _ = std::fs::remove_dir_all(&dir);
    ids
}

#[cfg(unix)]
#[test]
fn audit_toolpath_reports_a_seeded_gouge_and_passes_the_clean_program() {
    // The clean program cuts 0.5 mm above the part top; the seeded fault
    // is the same cut 1 mm into it (line 3), past the 0.01 mm tolerance.
    let clean = "(OPERATION: op - X)\nG00 X1. Y1. Z5.\nG01 Z0.5 F300.\nG01 X8.\nG00 Z5.\n";
    let seeded = clean.replace("Z0.5", "Z-1.");
    assert_eq!(run_with_stub_oracle("clean", clean), Vec::<String>::new());
    let ids = run_with_stub_oracle("seeded", &seeded);
    assert!(ids.iter().any(|i| i == "CLCHECK-GOUGE"), "{ids:?}");
}
