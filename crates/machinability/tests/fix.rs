//! "Apply fix" for MACH-SHARP-CORNER (CamCraftLabs#264).
//! - Every CI: the stored fixed parts (data/machinability/fixed/, made by
//!   tools/solidcraft-parts/make_fixed.sh) have no sharp corner left and grew by the fillets;
//!   the CLI and the MCP tool run the whole fix with stand-ins for SolidCraft and the reader
//!   (fix_stub.sh, reader_map_stub.sh), and refuse a change that did not take.
//! - Gated lane (MACHINABILITY_SOLIDCRAFT_TESTS=1, needs SolidCraft and the reader): the fix runs
//!   on the designs and on a STEP file, and gives the stored parts again.

mod common;

use common::{data, sh};
use machinability::fix::{self, Pick, SHARP_CORNER};
use machinability::{Settings, analyze, apply, mcp, reader};
use serde_json::{Value, json};
use std::sync::Mutex;

/// The tests below set MACHINABILITY_SOLIDCRAFT and MACHINABILITY_READER; keep them apart.
static ENV: Mutex<()> = Mutex::new(());

fn enabled() -> bool {
    std::env::var("MACHINABILITY_SOLIDCRAFT_TESTS").is_ok_and(|v| v == "1")
}

fn tmp(tag: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!("machinability-fix-{}-{tag}", std::process::id()))
}

/// The settings the stored fixed parts were made with (tools/solidcraft-parts/make_fixed.sh,
/// before CamCraftLabs#261 changed the defaults): a 1 mm tool, so R1.3 fillets, and the six
/// sides, where slot_plate's thin wall is found.
fn made_with() -> Settings {
    Settings {
        tool_min_radius: 1.0,
        ..common::six_sides()
    }
}

/// The same settings as CLI flags and MCP arguments.
const MADE_WITH_FLAGS: [&str; 4] = ["--tool-min-radius", "1", "--directions", "6"];

/// The analysis of a stored part and its sharp-corner targets with the radius it was made with.
fn before(
    name: &str,
) -> (
    machinability::brep::Brep,
    machinability::Analysis,
    Vec<fix::Target>,
) {
    let b = reader::load(&data(&format!("solidcraft/{name}.brep.json"))).expect("before");
    let a = analyze(name, &b, &made_with()).expect("analyze");
    let t = fix::targets(&b, &a, SHARP_CORNER, &Pick::All).expect("targets");
    (b, a, t)
}

#[test]
fn the_stored_fixed_parts_have_no_sharp_corner_and_grew_by_the_fillets() {
    let r = fix::default_radius(&made_with());
    for (name, corners, left) in [
        ("sharp_corner", 4, vec![]),
        ("slot_plate", 72, vec!["MACH-THIN-WALL"]),
    ] {
        let (b, a, t) = before(name);
        assert_eq!(t.len(), corners, "{name}");
        let fixed = reader::load(&data(&format!("fixed/{name}.brep.json"))).expect("fixed");
        let after = analyze(name, &fixed, &made_with()).expect("analyze");
        let rules: Vec<&str> = after
            .report
            .findings
            .iter()
            .map(|f| f.rule_id.as_str())
            .collect();
        assert_eq!(rules, left, "{name}: findings after the fix");
        assert_eq!(
            fixed.faces.len(),
            b.faces.len() + corners,
            "{name}: one round face per corner"
        );
        let rounds = fixed
            .faces
            .iter()
            .filter(|f| f.kind == "cylinder" && f.radius.is_some_and(|x| (x - r).abs() < 1e-6))
            .count();
        assert_eq!(rounds, corners, "{name}: R{r} faces");
        let o = fix::compare(&a, &after, &t, r);
        assert_eq!(o.gone.len(), corners, "{name}");
        // The reader gives the exact B-rep volume: the growth is the fillets' to 1e-6.
        let grown = fixed.volume - b.volume;
        assert!(
            (grown - o.volume_expected).abs() < 1e-6 * b.volume,
            "{name}: {grown} vs {}",
            o.volume_expected
        );
        fix::accept(&o, &t, 1e-3).expect("accept");
        assert!(o.score_after > o.score_before, "{name}");
    }
}

/// Points SolidCraft and the reader at the stand-ins: SolidCraft writes `fixed`, and the reader
/// knows the base STEP and `fixed`.
fn use_stubs(base: &str, fixed: &str, name: &str, script_copy: &std::path::Path) {
    let dir = env!("CARGO_MANIFEST_DIR");
    let map = format!(
        "{base}={}\n{fixed}={}",
        data(&format!("solidcraft/{name}.brep.json")),
        data(&format!("fixed/{name}.brep.json"))
    );
    unsafe {
        std::env::set_var(
            "MACHINABILITY_SOLIDCRAFT",
            format!("{} \"{dir}/tests/fix_stub.sh\" \"{fixed}\"", sh()),
        );
        std::env::set_var(
            "MACHINABILITY_READER",
            format!("{} \"{dir}/tests/reader_map_stub.sh\"", sh()),
        );
        std::env::set_var("READER_MAP", map);
        std::env::set_var("STUB_SCRIPT", script_copy);
    }
}

fn drop_stubs() {
    unsafe {
        for v in [
            "MACHINABILITY_SOLIDCRAFT",
            "MACHINABILITY_READER",
            "READER_MAP",
            "STUB_SCRIPT",
        ] {
            std::env::remove_var(v);
        }
    }
}

#[test]
fn the_cli_fixes_a_step_file_and_prints_what_is_gone() {
    let _guard = ENV.lock().unwrap_or_else(|e| e.into_inner());
    let base = data("solidcraft/sharp_corner.step");
    let fixed = data("fixed/sharp_corner.step");
    let (script, out) = (tmp("cli-script.json"), tmp("cli-out.step"));
    use_stubs(&base, &fixed, "sharp_corner", &script);
    let run = std::process::Command::new(env!("CARGO_BIN_EXE_machinability"))
        .args(["fix", &base, "--rule", SHARP_CORNER, "--out"])
        .arg(&out)
        .args(MADE_WITH_FLAGS)
        .output()
        .expect("run the CLI");
    drop_stubs();
    let stdout = String::from_utf8_lossy(&run.stdout);
    assert!(
        run.status.success(),
        "{stdout}\n{}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert!(stdout.contains("4 corner(s) rounded with R1.3"), "{stdout}");
    assert!(stdout.contains("gone (4):"), "{stdout}");
    assert_eq!(
        std::fs::read(&out).ok(),
        std::fs::read(&fixed).ok(),
        "the changed STEP is written"
    );
    let sent: Value =
        serde_json::from_slice(&std::fs::read(&script).expect("script")).expect("json");
    assert_eq!(sent["commands"][0]["command"], "solid.fillet");
    assert_eq!(sent["commands"][0]["params"]["radius"], 1.3);
    assert_eq!(
        sent["commands"][0]["params"]["edges"]
            .as_array()
            .map(Vec::len),
        Some(4)
    );
    // SolidCraft writes the part under its own name (the STEP names the part after the file),
    // in a temp folder that is gone afterwards.
    let used = script.with_extension("json.out");
    let sc_out = std::fs::read_to_string(&used).expect("the stub saw --out");
    let sc_out = std::path::Path::new(sc_out.trim());
    assert_eq!(
        sc_out.file_name().and_then(|n| n.to_str()),
        Some("sharp_corner.step")
    );
    assert!(sc_out.parent().is_some_and(|d| !d.exists()), "{sc_out:?}");
    for f in [&script, &out, &used] {
        std::fs::remove_file(f).ok();
    }
}

#[test]
fn a_change_that_leaves_the_corners_is_refused_and_nothing_is_written() {
    let _guard = ENV.lock().unwrap_or_else(|e| e.into_inner());
    let base = data("solidcraft/sharp_corner.step");
    let (script, out) = (tmp("same-script.json"), tmp("same-out.step"));
    // SolidCraft "returns" the part unchanged.
    use_stubs(&base, &base, "sharp_corner", &script);
    let run = std::process::Command::new(env!("CARGO_BIN_EXE_machinability"))
        .args(["fix", &base, "--rule", SHARP_CORNER, "--out"])
        .arg(&out)
        .output()
        .expect("run the CLI");
    drop_stubs();
    let stderr = String::from_utf8_lossy(&run.stderr);
    assert!(!run.status.success());
    assert!(stderr.contains("still finds sharp corners"), "{stderr}");
    assert!(!out.exists(), "nothing is written");
    std::fs::remove_file(script.with_extension("json.out")).ok();
    std::fs::remove_file(&script).ok();
}

#[test]
fn the_mcp_tool_fixes_one_group_and_writes_the_design_too() {
    let _guard = ENV.lock().unwrap_or_else(|e| e.into_inner());
    let base = data("solidcraft/slot_plate.step");
    let fixed = data("fixed/slot_plate.step");
    let (script, out, design) = (
        tmp("mcp-script.json"),
        tmp("mcp-out.step"),
        tmp("mcp-out.sc"),
    );
    use_stubs(&base, &fixed, "slot_plate", &script);
    let list = mcp::handle(r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#).expect("reply");
    let first_sharp = {
        let b = reader::load(&data("solidcraft/slot_plate.brep.json")).expect("load");
        let a = analyze("p", &b, &made_with()).expect("analyze");
        a.report
            .findings
            .iter()
            .position(|f| f.rule_id == SHARP_CORNER)
            .expect("sharp")
            + 1
    };
    let call = json!({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"apply_fix","arguments":{
        "path": base, "rule": SHARP_CORNER, "like": first_sharp, "out": out, "save": design,
        "tool_min_radius": 1.0, "directions": "6"
    }}});
    let reply: Value =
        serde_json::from_str(&mcp::handle(&call.to_string()).expect("reply")).expect("json");
    drop_stubs();
    let listed: Value = serde_json::from_str(&list).expect("json");
    assert!(
        listed["result"]["tools"]
            .as_array()
            .expect("tools")
            .iter()
            .any(|t| t["name"] == "apply_fix"),
        "{list}"
    );
    assert_eq!(reply["result"]["isError"], false, "{reply}");
    let text = reply["result"]["content"][0]["text"]
        .as_str()
        .expect("text");
    let v: Value = serde_json::from_str(text).expect("result json");
    assert_eq!(v["outcome"]["corners"], 72);
    assert_eq!(v["outcome"]["gone"].as_array().map(Vec::len), Some(72));
    assert_eq!(v["outcome"]["kept"].as_array().map(Vec::len), Some(1));
    assert!(out.exists());
    assert_eq!(
        std::fs::read_to_string(&design).ok().as_deref(),
        Some("stand-in design\n")
    );
    for f in [script.with_extension("json.out"), script, out, design] {
        std::fs::remove_file(f).ok();
    }
}

#[test]
fn bad_fix_arguments_are_refused_with_a_message() {
    let run = |args: &[&str]| {
        let o = std::process::Command::new(env!("CARGO_BIN_EXE_machinability"))
            .args(args)
            .output()
            .expect("run");
        (
            o.status.success(),
            String::from_utf8_lossy(&o.stderr).to_string(),
        )
    };
    let part = data("solidcraft/sharp_corner.step");
    let json = data("solidcraft/sharp_corner.brep.json");
    for (args, want) in [
        (
            vec!["fix", part.as_str(), "--out", "x.step"],
            "--rule is needed",
        ),
        (
            vec!["fix", part.as_str(), "--rule", SHARP_CORNER],
            "--out is needed",
        ),
        (
            vec![
                "fix",
                json.as_str(),
                "--rule",
                SHARP_CORNER,
                "--out",
                "x.step",
            ],
            "changes a STEP file or a SolidCraft design",
        ),
        (
            vec![
                "fix",
                part.as_str(),
                "--rule",
                SHARP_CORNER,
                "--out",
                "x.step",
                "--finding",
                "1",
                "--like",
                "1",
            ],
            "do not go together",
        ),
        (
            vec![
                "fix",
                part.as_str(),
                "--rule",
                SHARP_CORNER,
                "--out",
                "x.step",
                "--radius",
                "-1",
            ],
            "radius must be above 0",
        ),
        (
            vec![
                "fix",
                part.as_str(),
                "--rule",
                SHARP_CORNER,
                "--out",
                "x.step",
                "--format",
                "xml",
            ],
            "unknown format",
        ),
    ] {
        let (ok, err) = run(&args);
        assert!(!ok && err.contains(want), "{args:?}: {err}");
    }
    let e = mcp::handle(r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"apply_fix","arguments":{"path":"a.step","rule":"MACH-SHARP-CORNER","out":"b.step","findings":[1],"like":1}}}"#)
        .expect("reply");
    assert!(
        e.contains("not both") && e.contains("\"isError\":true"),
        "{e}"
    );
}

#[test]
fn solidcraft_fixes_the_designs_and_a_step_file() {
    if !enabled() {
        eprintln!("skipped: MACHINABILITY_SOLIDCRAFT_TESTS is not 1");
        return;
    }
    let _guard = ENV.lock().unwrap_or_else(|e| e.into_inner());
    let designs = format!(
        "{}/../../tools/solidcraft-parts/designs",
        env!("CARGO_MANIFEST_DIR")
    );
    let s = made_with();
    for name in ["sharp_corner", "slot_plate"] {
        for path in [
            format!("{designs}/{name}.sc"),
            data(&format!("solidcraft/{name}.step")),
        ] {
            let is_design = apply::is_design(&path);
            let done = apply::apply_file(&path, &s, SHARP_CORNER, &Pick::All, None, is_design)
                .unwrap_or_else(|e| panic!("{path}: {e}"));
            let stored = reader::load(&data(&format!("fixed/{name}.brep.json"))).expect("stored");
            let fresh = reader::read_step(&done.step).expect("the changed STEP reads back");
            assert_eq!(fresh.faces.len(), stored.faces.len(), "{path}");
            assert!(
                (fresh.volume - stored.volume).abs() < 1e-3,
                "{path}: {} vs {}",
                fresh.volume,
                stored.volume
            );
            assert!(
                done.outcome.kept.iter().all(|k| k.rule_id != SHARP_CORNER),
                "{path}"
            );
            if is_design {
                // The changed design opens and has no sharp corner either.
                let sc = tmp(&format!("{name}-fixed.sc"));
                std::fs::write(&sc, done.design.as_ref().expect("design")).expect("write");
                let b = reader::load(sc.to_str().expect("utf8")).expect("the changed design opens");
                let a = analyze(name, &b, &s).expect("analyze");
                assert!(
                    a.report.findings.iter().all(|f| f.rule_id != SHARP_CORNER),
                    "{name}.sc"
                );
                std::fs::remove_file(&sc).ok();
            }
        }
    }
}
