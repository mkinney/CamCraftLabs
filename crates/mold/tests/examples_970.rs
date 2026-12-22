//! The mold example parts of CamCraftLabs#970: one part per kind of mold, each with its known
//! volume. The command scripts are tools/mold-examples/<name>.json; make.sh turns them into the
//! STEP, the reader output and the design in data/mold/examples/. This test checks the scripts are
//! well formed, the stored reader output gives each part's expected findings and its known volume
//! (every CI), the stored reader output matches a fresh read of the STEP (the docker lane), and,
//! with SolidCraft headless, builds each one and checks its volume against the known answer. The
//! build lane runs only when MOLD_SOLIDCRAFT_TESTS=1 and the reader lane only when
//! MOLD_DOCKER_TESTS=1 (SolidCraft is a desktop program CI does not have; see docs/mold.md).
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

/// The relative tolerance of the reader volume against the known answer: the reader tessellates
/// the part (0.1 mm deflection), so its volume differs from the kernel's by a fraction of a per
/// cent (docs/mold-examples.md).
const READER_VOL_TOL: f64 = 0.005;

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

/// The checks of one part of expected.json: its own settings and rules, then each entry of `also`.
fn checks(want: &serde_json::Value) -> Vec<&serde_json::Value> {
    let also = want.get("also").and_then(serde_json::Value::as_array);
    std::iter::once(want)
        .chain(also.into_iter().flatten())
        .collect()
}

/// The rules that report an undercut: held, stripped off, or freed by a side action.
const UNDERCUTS: [&str; 3] = ["MOLD-UNDERCUT", "MOLD-STRIP", "MOLD-SIDE-ACTION"];

/// What is wrong with the place of the undercuts: `held` of the check names their faces and the
/// range of Z (mm) that the middle of each one lies in. A count alone would pass on the wrong
/// undercut, so a check that lists one must have `held`.
fn place_fails(label: &str, want: &serde_json::Value, c: &mold::Check) -> Vec<String> {
    let Some(held) = want.get("held") else {
        return UNDERCUTS
            .iter()
            .filter(|r| want["rules"].get(**r).is_some())
            .map(|r| format!("{label}: {r} without held"))
            .collect();
    };
    let faces: Vec<usize> = serde_json::from_value(held["faces"].clone()).expect("held faces");
    let [lo, hi]: [f64; 2] = serde_json::from_value(held["z"].clone()).expect("held z");
    c.marks
        .iter()
        .filter(|m| UNDERCUTS.contains(&m.rule_id.as_str()))
        .filter(|m| m.faces != faces || !(lo..=hi).contains(&m.at[2]))
        .map(|m| {
            let (rule, got, z) = (&m.rule_id, &m.faces, m.at[2]);
            format!("{label}: {rule} on faces {got:?} at Z {z:.1}, not {held}")
        })
        .collect()
}

/// What is wrong with one check of a part: `want` holds its settings, rules and nominal_wall. A
/// rule that `want` does not list must not fire. The rules under `known_wrong` are faults of the
/// check with an issue of their own: they may fire up to the stored count, or not at all, so the
/// fix of the fault does not fail here.
fn check_fails(name: &str, path: &str, want: &serde_json::Value) -> Vec<String> {
    let mut fails = Vec::new();
    let mut args = serde_json::Map::new();
    if let Some(s) = want.get("settings").and_then(serde_json::Value::as_object) {
        args.extend(s.clone());
    }
    let label = format!("{name} {}", serde_json::Value::Object(args.clone()));
    let Some(rules) = want.get("rules").and_then(serde_json::Value::as_object) else {
        return vec![format!("{label}: no rules")];
    };
    args.insert("path".into(), serde_json::Value::String(path.to_string()));
    let b = machinability::reader::load(path).expect("reader output");
    let s = mold::mcp::settings_from(&serde_json::Value::Object(args)).expect("settings");
    let c = mold::check(name, &b, &s).expect("check");
    let mut got: std::collections::BTreeMap<String, u64> = std::collections::BTreeMap::new();
    for f in &c.report.findings {
        *got.entry(f.rule_id.clone()).or_insert(0) += 1;
        if let Err(e) = f.validate() {
            fails.push(format!("{label}: {e}"));
        }
        if f.tool != "mold" {
            fails.push(format!("{label}: tool {}", f.tool));
        }
    }
    for (rule, n) in rules {
        let want_n = n.as_u64().expect("count");
        let got_n = got.get(rule).copied().unwrap_or(0);
        if got_n != want_n {
            fails.push(format!("{label}: {rule} expected {want_n}, got {got_n}"));
        }
    }
    let wrong = want.get("known_wrong");
    if wrong.is_some_and(|w| w["issue"].as_str().is_none_or(str::is_empty)) {
        fails.push(format!("{label}: known_wrong names no issue"));
    }
    for (rule, n) in &got {
        let excused = wrong.and_then(|w| w["rules"][rule.as_str()].as_u64());
        if !rules.contains_key(rule) && excused.is_none_or(|most| *n > most) {
            fails.push(format!("{label}: unexpected {rule} x{n}"));
        }
    }
    if let Some(r) = want.get("nominal_wall") {
        let (lo, hi) = (r[0].as_f64().expect("lo"), r[1].as_f64().expect("hi"));
        if !c.nominal_wall.is_some_and(|t| (lo..=hi).contains(&t)) {
            let wall = c.nominal_wall;
            fails.push(format!("{label}: nominal wall {wall:?} not in {lo}..{hi}"));
        }
    }
    fails.extend(place_fails(&label, want, &c));
    let (marks, findings) = (c.marks.len(), c.report.findings.len());
    if marks != findings {
        fails.push(format!("{label}: {marks} marks for {findings} findings"));
    }
    fails
}

/// The mold checks of every example part that has rules in expected.json: the stored reader output
/// (data/mold/examples/<name>.brep.json) gives the part's expected findings under each of its
/// settings, in every CI. The silicone, trapped air and stretch parts (check: CamCraftLabs#961) have
/// no rules yet; every part carries either rules or check. The stored reader output of every part,
/// those three too, has the part's known volume.
#[test]
fn every_example_check_gives_its_expected_findings() {
    let exp = expected();
    let mut fails = Vec::new();
    let mut checked = 0;
    for name in part_names(&exp) {
        let want = &exp["parts"][name.as_str()];
        let path = format!("{}/{}.brep.json", data_dir(), name);
        let b = match machinability::reader::load(&path) {
            Ok(b) => b,
            Err(e) => {
                fails.push(format!("{name}: {e}"));
                continue;
            }
        };
        let vol = b.volume / 1000.0;
        let want_vol = want["volume_cm3"].as_f64().expect("volume_cm3");
        if (vol - want_vol).abs() > READER_VOL_TOL * want_vol {
            fails.push(format!(
                "{name}: reader volume {vol:.3} cm3, known answer {want_vol:.3} cm3"
            ));
        }
        if want.get("rules").is_none() {
            if want.get("check").is_none() {
                fails.push(format!("{name}: expected.json has neither rules nor check"));
            }
            continue;
        }
        checked += 1;
        for check in checks(want) {
            fails.extend(check_fails(&name, &path, check));
        }
    }
    if checked == 0 {
        fails.push("no part of expected.json carries rules".to_string());
    }
    assert!(fails.is_empty(), "{}", fails.join("\n"));
}

/// The known undercuts of CamCraftLabs#970. The bottle: along Z at the neck, none when split
/// through the axis along X or Y. The housing: the 8 mm side hole (face 15) alone, which a side
/// action forms. This holds the stored expectations to them, so a new count in expected.json
/// cannot drop a check or let another undercut in.
#[test]
fn the_stored_undercuts_are_the_known_ones() {
    let exp = expected();
    let got = |part: &str| -> Vec<String> {
        let one = |c: &serde_json::Value| {
            let rule = UNDERCUTS.iter().find(|r| c["rules"].get(**r).is_some());
            let (pull, rule) = (c["settings"]["pull"].as_str(), rule.unwrap_or(&"none"));
            format!("{} {rule} {}", pull.expect("pull"), c["held"]["faces"])
        };
        checks(&exp["parts"][part]).into_iter().map(one).collect()
    };
    let bottle = ["+z MOLD-UNDERCUT [0]", "+x none null", "+y none null"];
    assert_eq!(got("bottle-shape"), bottle);
    let housing = ["-z MOLD-UNDERCUT [15]", "-z MOLD-SIDE-ACTION [15]"];
    assert_eq!(got("housing-side-hole"), housing);
}

/// The stored reader output matches a fresh read of each part's STEP (faces, edges, volume). The
/// reader lane runs by hand where a reader is available (docker with tools/step-reader built, or
/// MACHINABILITY_READER naming a host reader, as for tools/mold-examples/make.sh). CI does not run it:
/// its machinability-step job runs only the step_reader test, so CI checks the stored output alone.
#[test]
fn stored_reader_output_matches_the_step() {
    if !std::env::var("MOLD_DOCKER_TESTS").is_ok_and(|v| v == "1") {
        eprintln!("skipped: MOLD_DOCKER_TESTS is not 1");
        return;
    }
    let exp = expected();
    let mut fails = Vec::new();
    for name in part_names(&exp) {
        let step = format!("{}/{}.step", data_dir(), name);
        let stored = format!("{}/{}.brep.json", data_dir(), name);
        let (fresh, old) = match (
            machinability::reader::load(&step),
            machinability::reader::load(&stored),
        ) {
            (Ok(f), Ok(o)) => (f, o),
            (f, o) => {
                let e = f.err().or_else(|| o.err()).expect("one side failed");
                fails.push(format!("{name}: {e}"));
                continue;
            }
        };
        if fresh.faces.len() != old.faces.len() {
            fails.push(format!(
                "{name}: {} faces from the STEP, {} stored",
                fresh.faces.len(),
                old.faces.len()
            ));
        }
        if fresh.edges.len() != old.edges.len() {
            fails.push(format!(
                "{name}: {} edges from the STEP, {} stored",
                fresh.edges.len(),
                old.edges.len()
            ));
        }
        if (fresh.volume - old.volume).abs() >= 1e-3 * old.volume.max(1.0) {
            fails.push(format!(
                "{name}: volume {} from the STEP, {} stored",
                fresh.volume, old.volume
            ));
        }
    }
    assert!(fails.is_empty(), "{}", fails.join("\n"));
}
