//! The cast iron pipe spool of CamCraftLabs#970 (the US Navy *Patternmaker 3 & 2* course,
//! NAVTRA 10578-C figure 14-2): its three generated SolidCraft scripts stay well formed and match
//! their generator in every CI, and with SolidCraft headless every one builds and the casting
//! builds to its published volume. Provenance: our own scripts and the course's published answer,
//! tools/mold-examples/pipe-spool.

use std::process::Command;

/// The pipe-spool folder (tools/mold-examples/pipe-spool).
fn spool_dir() -> String {
    format!(
        "{}/../../tools/mold-examples/pipe-spool",
        env!("CARGO_MANIFEST_DIR")
    )
}

/// The three generated scripts and the generator that writes them.
const SCRIPTS: [&str; 3] = ["casting.json", "mold.json", "corebox.json"];

/// The volume of the casting in cm3: the published answer of CamCraftLabs#970, "the same as by
/// hand" (tools/mold-examples/pipe-spool/README.md).
const CASTING_CM3: f64 = 983.6;

/// The volume tolerance in cm3, the same as the eight example parts of CamCraftLabs#970: the
/// published answer is rounded, and the built casting is within this of it.
const VOL_TOL_CM3: f64 = 0.05;

/// The SolidCraft commands the spool scripts use.
const COMMANDS: [&str; 9] = [
    "sketch.create",
    "sketch.line",
    "sketch.finish",
    "solid.box",
    "solid.cylinder",
    "solid.revolve",
    "solid.fillet",
    "solid.combine",
    "solid.split_body",
];

fn solidcraft() -> String {
    std::env::var("SOLIDCRAFT").unwrap_or_else(|_| "solidcraft-cli".to_string())
}

/// The Python of this system: Python for Windows is `python`, and its `python3` can be a link to a
/// shop that only fails (CamCraftLabs#1132). `None` only on a Windows without Python.
fn python() -> Option<&'static str> {
    if !cfg!(windows) {
        return Some("python3");
    }
    ["python3", "python"].into_iter().find(|p| {
        let run = Command::new(p).arg("--version").output();
        run.is_ok_and(|o| o.status.success())
    })
}

/// The three scripts are lists of known SolidCraft commands with params, so a hand edit or a
/// broken generator is caught in every CI, without SolidCraft.
#[test]
fn the_pipe_spool_scripts_are_well_formed() {
    let mut fails = Vec::new();
    for name in SCRIPTS {
        let path = format!("{}/{}", spool_dir(), name);
        let text = match std::fs::read_to_string(&path) {
            Ok(t) => t,
            Err(e) => {
                fails.push(format!("{path}: {e}"));
                continue;
            }
        };
        let v: serde_json::Value = match serde_json::from_str(&text) {
            Ok(v) => v,
            Err(e) => {
                fails.push(format!("{path}: {e}"));
                continue;
            }
        };
        match v.as_array() {
            None => fails.push(format!("{path}: the script is not a list of commands")),
            Some(cmds) => {
                if cmds.is_empty() {
                    fails.push(format!("{path}: no commands"));
                }
                for c in cmds {
                    let cmd = c["command"].as_str().unwrap_or("");
                    if !COMMANDS.contains(&cmd) {
                        fails.push(format!(
                            "{path}: command {cmd} is not a known SolidCraft command of the spool"
                        ));
                    }
                    if !c["params"].is_object() {
                        fails.push(format!("{path}: {cmd} has no params"));
                    }
                }
            }
        }
    }
    assert!(fails.is_empty(), "{}", fails.join("\n"));
}

/// The three scripts are what `make_pipe_spool.py` writes today: the scripts are generated from
/// the cited dimensions (NAVTRA 10578-C figure 14-2, NAVSHIPS 250-0334 tables 3 and 4), and a
/// hand edit or a drifted generator would change the worked example without noticing. The
/// generator runs in a folder of its own, so it cannot touch the repository.
#[test]
fn the_pipe_spool_scripts_match_their_generator() {
    let Some(python) = python() else {
        eprintln!("skipped: this Windows has no Python to run make_pipe_spool.py");
        return;
    };
    let dir = std::env::temp_dir().join(format!(
        "mold-pipe-spool-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("the clock is set")
            .as_nanos()
    ));
    std::fs::create_dir(&dir).expect("the temp folder is new");
    let generator = format!("{}/make_pipe_spool.py", spool_dir());
    std::fs::copy(&generator, dir.join("make_pipe_spool.py")).expect("the generator copies");
    let out = Command::new(python)
        .arg("make_pipe_spool.py")
        .current_dir(&dir)
        .output();
    let out = match out {
        Ok(o) => o,
        Err(e) => {
            let _ = std::fs::remove_dir_all(&dir);
            panic!("{python} could not run make_pipe_spool.py: {e}");
        }
    };
    if !out.status.success() {
        let _ = std::fs::remove_dir_all(&dir);
        panic!(
            "make_pipe_spool.py failed: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
    let mut fails = Vec::new();
    for name in SCRIPTS {
        let fresh = std::fs::read(dir.join(name)).unwrap_or_else(|e| panic!("{name}: {e}"));
        let stored = std::fs::read(format!("{}/{}", spool_dir(), name))
            .unwrap_or_else(|e| panic!("{name}: {e}"));
        if fresh != stored {
            fails.push(format!(
                "{name}: the script does not match what make_pipe_spool.py writes"
            ));
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
    assert!(fails.is_empty(), "{}", fails.join("\n"));
}

/// With SolidCraft headless (MOLD_SOLIDCRAFT_TESTS=1, the lane of the eight example parts of
/// CamCraftLabs#970), all three scripts build, and the casting's built volume is the published
/// answer 983.6 cm3. CI has no SolidCraft of the parts' version (the mold_make job installs
/// 0.58.0 with a checked digest; the parts were built with 0.68.0), so this lane runs where
/// SolidCraft is.
#[test]
fn the_pipe_spool_casting_builds_to_its_published_volume() {
    if !std::env::var("MOLD_SOLIDCRAFT_TESTS").is_ok_and(|v| v == "1") {
        eprintln!("skipped: MOLD_SOLIDCRAFT_TESTS is not 1");
        return;
    }
    let mut fails = Vec::new();
    for name in SCRIPTS {
        let script = format!("{}/{}", spool_dir(), name);
        let out = std::env::temp_dir().join(format!(
            "mold-pipe-spool-build-{}-{name}",
            std::process::id()
        ));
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
        if name != "casting.json" {
            continue;
        }
        let mm3: f64 = v["bodies"]
            .as_array()
            .unwrap_or_else(|| panic!("{name}: no bodies in the results"))
            .iter()
            .map(|b| b["volume_mm3"].as_f64().expect("volume_mm3"))
            .sum();
        let cm3 = mm3 / 1000.0;
        if (cm3 - CASTING_CM3).abs() > VOL_TOL_CM3 {
            fails.push(format!(
                "{name}: built volume {cm3:.3} cm3, published answer {CASTING_CM3:.3} cm3"
            ));
        }
    }
    assert!(fails.is_empty(), "{}", fails.join("\n"));
}
