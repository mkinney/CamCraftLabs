//! The mold example parts of CamCraftLabs#970: one part per kind of mold, each with its known
//! volume. The command scripts are tools/mold-examples/<name>.json; make.sh turns them into the
//! STEP, the design and the reader output in data/mold/examples/. This test checks the scripts are
//! well formed and, with SolidCraft headless, builds each one and checks its volume against the
//! known answer in data/mold/examples/expected.json. The build lane runs only when
//! MOLD_SOLIDCRAFT_TESTS=1 (SolidCraft is a desktop program CI does not have; see docs/mold.md).
//! Provenance: our own parts, volumes and scripts, from CamCraftLabs#970.

use std::process::Command;

/// The example part scripts (tools/mold-examples).
fn scripts_dir() -> String {
    format!("{}/../../tools/mold-examples", env!("CARGO_MANIFEST_DIR"))
}

/// The example part data (data/mold/examples).
fn data_dir() -> String {
    format!("{}/../../data/mold/examples", env!("CARGO_MANIFEST_DIR"))
}

/// The known answers: data/mold/examples/expected.json.
fn expected() -> serde_json::Value {
    let path = format!("{}/expected.json", data_dir());
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// The commands the example scripts may use: the SolidCraft modeling commands of the parts of
/// CamCraftLabs#970.
const COMMANDS: [&str; 12] = [
    "solid.box",
    "solid.cylinder",
    "solid.cone",
    "solid.extrude",
    "solid.fillet",
    "solid.pattern.circular",
    "solid.revolve",
    "sketch.circle.center",
    "sketch.create",
    "sketch.finish",
    "sketch.line",
    "sketch.spline.fit_point",
];

/// The volume tolerance in cm3: the known answers are rounded to two decimals, so a part matches
/// when its built volume is within this of the known one.
const VOL_TOL_CM3: f64 = 0.05;

fn solidcraft() -> String {
    std::env::var("SOLIDCRAFT").unwrap_or_else(|_| "solidcraft-cli".to_string())
}

/// The part names of expected.json, sorted.
fn part_names(exp: &serde_json::Value) -> Vec<String> {
    let mut n: Vec<String> = exp["parts"]
        .as_object()
        .expect("parts")
        .keys()
        .cloned()
        .collect();
    n.sort();
    n
}

/// The .json script names of tools/mold-examples, sorted.
fn script_names() -> Vec<String> {
    let mut n: Vec<String> = std::fs::read_dir(scripts_dir())
        .unwrap_or_else(|e| panic!("{}: {e}", scripts_dir()))
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().into_string().expect("utf8"))
        .filter(|f| f.ends_with(".json"))
        .map(|f| f.trim_end_matches(".json").to_string())
        .collect();
    n.sort();
    n
}

#[test]
fn every_example_script_is_well_formed() {
    let exp = expected();
    let mut fails = Vec::new();
    let scripts = scripts_dir();
    let (script_files, named) = (script_names(), part_names(&exp));
    if script_files != named {
        fails.push(format!(
            "scripts {script_files:?} do not match the parts of expected.json {named:?}"
        ));
    }
    for name in &named {
        let path = format!("{scripts}/{name}.json");
        let v: serde_json::Value = std::fs::read_to_string(&path)
            .map_err(|e| fails.push(format!("{path}: {e}")))
            .and_then(|t| serde_json::from_str(&t).map_err(|e| fails.push(format!("{path}: {e}"))))
            .unwrap_or(serde_json::Value::Null);
        match v["commands"].as_array() {
            None => fails.push(format!("{path}: no commands")),
            Some(cmds) => {
                if cmds.is_empty() {
                    fails.push(format!("{path}: no commands"));
                }
                for c in cmds {
                    let cmd = c["command"].as_str().unwrap_or("");
                    if !COMMANDS.contains(&cmd) {
                        fails.push(format!(
                            "{path}: command {cmd} is not a known SolidCraft command"
                        ));
                    }
                    if !c["params"].is_object() {
                        fails.push(format!("{path}: {cmd} has no params"));
                    }
                }
            }
        }
        if !v["note"]
            .as_str()
            .is_some_and(|n| n.contains("CamCraftLabs#970"))
        {
            fails.push(format!("{path}: the note does not name CamCraftLabs#970"));
        }
        match exp["parts"][name.as_str()]["volume_cm3"].as_f64() {
            Some(vol) if vol > 0.0 => {}
            _ => fails.push(format!("{name}: expected.json has no positive volume_cm3")),
        }
    }
    assert!(fails.is_empty(), "{}", fails.join("\n"));
}

#[test]
fn every_example_builds_and_matches_its_volume() {
    if !std::env::var("MOLD_SOLIDCRAFT_TESTS").is_ok_and(|v| v == "1") {
        eprintln!("skipped: MOLD_SOLIDCRAFT_TESTS is not 1");
        return;
    }
    let exp = expected();
    let mut fails = Vec::new();
    for name in part_names(&exp) {
        let script = format!("{}/{}.json", scripts_dir(), name);
        let out =
            std::env::temp_dir().join(format!("mold-example-{}-{name}.json", std::process::id()));
        let run = Command::new(solidcraft())
            .args([
                "run",
                &script,
                "--json-out",
                out.to_str().expect("utf8"),
                "--quiet",
            ])
            .output();
        let status = match run {
            Ok(s) => s,
            Err(e) => {
                fails.push(format!("{name}: could not run SolidCraft: {e}"));
                continue;
            }
        };
        if !status.status.success() {
            let err = String::from_utf8_lossy(&status.stderr);
            fails.push(format!("{name}: SolidCraft failed: {}", err.trim()));
            continue;
        }
        let text = std::fs::read_to_string(&out).expect("read the results");
        std::fs::remove_file(&out).ok();
        let v: serde_json::Value =
            serde_json::from_str(&text).unwrap_or_else(|e| panic!("{name}: results: {e}"));
        let mm3: f64 = v["bodies"]
            .as_array()
            .unwrap_or_else(|| panic!("{name}: no bodies in the results"))
            .iter()
            .map(|b| b["volume_mm3"].as_f64().expect("volume_mm3"))
            .sum();
        let cm3 = mm3 / 1000.0;
        let want = exp["parts"][name.as_str()]["volume_cm3"]
            .as_f64()
            .expect("volume_cm3");
        if (cm3 - want).abs() > VOL_TOL_CM3 {
            fails.push(format!(
                "{name}: built volume {cm3:.3} cm3, expected {want:.3} cm3"
            ));
        }
    }
    assert!(fails.is_empty(), "{}", fails.join("\n"));
}
