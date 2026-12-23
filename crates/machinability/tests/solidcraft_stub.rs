//! Pins the SolidCraft path of the reader with stand-in commands, so every CI sees the
//! success path, the upload path (`load_upload`), the argument contract
//! (`run <input> --out <path>`), the temp-file cleanup, the "SolidCraft wrote no STEP file"
//! branch and the failure error, without SolidCraft or Docker. The stand-ins are
//! `solidcraft_stub.sh` and `reader_stub.sh` in this folder; the real programs run in the
//! gated lane of tests/solidcraft.rs.

mod common;

use common::{data, sh};
use machinability::reader;
use std::sync::Mutex;

/// The tests below set MACHINABILITY_SOLIDCRAFT and MACHINABILITY_READER; keep them apart.
static ENV: Mutex<()> = Mutex::new(());

/// The command MACHINABILITY_SOLIDCRAFT is set to: the stand-in, given the stored STEP to copy.
fn stub_cmd(stored: &str) -> String {
    let stub = format!("{}/tests/solidcraft_stub.sh", env!("CARGO_MANIFEST_DIR"));
    format!("{} \"{stub}\" \"{stored}\"", sh())
}

fn stub_log(tag: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!(
        "machinability-stub-{}-{tag}.log",
        std::process::id()
    ))
}

/// Points the reader at the stand-in and sets or removes the stand-in's own switches.
fn use_stub(stored: &str, log: &std::path::Path, empty: bool, fail: Option<&str>) {
    let _ = std::fs::remove_file(log);
    unsafe {
        std::env::set_var("MACHINABILITY_SOLIDCRAFT", stub_cmd(stored));
        std::env::set_var("STUB_LOG", log);
        if empty {
            std::env::set_var("STUB_EMPTY", "1");
        } else {
            std::env::remove_var("STUB_EMPTY");
        }
        match fail {
            Some(code) => std::env::set_var("STUB_FAIL", code),
            None => std::env::remove_var("STUB_FAIL"),
        }
    }
}

fn drop_stub_env() {
    unsafe {
        for name in [
            "MACHINABILITY_SOLIDCRAFT",
            "STUB_LOG",
            "STUB_EMPTY",
            "STUB_FAIL",
            "MACHINABILITY_READER",
            "READER_BREP",
        ] {
            std::env::remove_var(name);
        }
    }
}

/// Reads the one call the stand-in logged: ("run", input, "--out", output), and removes the log.
fn logged_call(log: &std::path::Path) -> (String, String, String, String) {
    let text = std::fs::read_to_string(log).unwrap_or_else(|e| panic!("stub log: {e}"));
    let _ = std::fs::remove_file(log);
    let mut fields = text.trim().split('|');
    (
        fields.next().expect("run").to_string(),
        fields.next().expect("input").to_string(),
        fields.next().expect("--out").to_string(),
        fields.next().expect("output").to_string(),
    )
}

#[test]
fn solidcraft_to_step_runs_the_documented_command_and_removes_both_temp_files() {
    let _guard = ENV.lock().unwrap_or_else(|e| e.into_inner());
    let stored = data("solidcraft/clean.step");
    let log = stub_log("contract");
    use_stub(&stored, &log, false, None);
    let out = reader::solidcraft_to_step("part.json", b"{ \"commands\": [] }")
        .expect("the stand-in succeeds");
    drop_stub_env();
    let want = std::fs::read(&stored).expect("stored STEP");
    assert_eq!(
        out, want,
        "the answer is the stored STEP the stand-in copied"
    );
    let (run, input, out_flag, output) = logged_call(&log);
    assert_eq!(
        (run.as_str(), out_flag.as_str()),
        ("run", "--out"),
        "the argument contract"
    );
    assert!(
        input.ends_with(".json"),
        "the temp input keeps the upload extension: {input}"
    );
    assert!(
        output.ends_with(".step"),
        "the output is a STEP file: {output}"
    );
    assert!(
        !std::path::Path::new(&input).exists(),
        "the input temp file is gone"
    );
    assert!(
        !std::path::Path::new(&output).exists(),
        "the output temp file is gone"
    );
}

/// CamCraftLabs#1132: on Windows the program is often under `C:\Program Files`, and a user name
/// can have a space. Quotes keep such a path in one piece.
#[test]
fn a_command_in_a_folder_with_a_space_runs() {
    let _guard = ENV.lock().unwrap_or_else(|e| e.into_inner());
    let stored = data("solidcraft/clean.step");
    let log = stub_log("space");
    let dir = std::env::temp_dir().join(format!("machinability stub {}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("folder");
    let stub = dir.join("solidcraft_stub.sh");
    std::fs::copy(
        format!("{}/tests/solidcraft_stub.sh", env!("CARGO_MANIFEST_DIR")),
        &stub,
    )
    .expect("copy the stand-in");
    use_stub(&stored, &log, false, None);
    unsafe {
        std::env::set_var(
            "MACHINABILITY_SOLIDCRAFT",
            format!("{} \"{}\" \"{stored}\"", sh(), stub.display()),
        );
    }
    let out = reader::solidcraft_to_step("part.json", b"x");
    drop_stub_env();
    std::fs::remove_dir_all(&dir).ok();
    std::fs::remove_file(&log).ok();
    assert_eq!(out, Ok(std::fs::read(&stored).expect("stored STEP")));
}

#[test]
fn the_temp_input_keeps_the_design_extension() {
    // A `.sc` and a `.solidcraft` upload: `solidcraft-cli run` opens a design by its
    // extension, so the temp input keeps the upload's.
    let _guard = ENV.lock().unwrap_or_else(|e| e.into_inner());
    let stored = data("solidcraft/clean.step");
    for (name, want) in [("part.sc", ".sc"), ("part.solidcraft", ".solidcraft")] {
        let log = stub_log(&format!("ext-{name}"));
        use_stub(&stored, &log, false, None);
        reader::solidcraft_to_step(name, b"x").unwrap_or_else(|e| panic!("{name}: {e}"));
        drop_stub_env();
        let (_, input, _, output) = logged_call(&log);
        assert!(input.ends_with(want), "{name}: temp input {input}");
        assert!(
            !std::path::Path::new(&input).exists() && !std::path::Path::new(&output).exists(),
            "{name}: both temp files are gone"
        );
    }
}

#[test]
fn a_solidcraft_that_writes_no_step_file_fails_and_the_input_is_gone() {
    let _guard = ENV.lock().unwrap_or_else(|e| e.into_inner());
    let stored = data("solidcraft/clean.step");
    let log = stub_log("empty");
    use_stub(&stored, &log, true, None);
    let e = reader::solidcraft_to_step("part.json", b"x")
        .expect_err("a stand-in that exits 0 without writing must fail");
    drop_stub_env();
    assert!(e.contains("SolidCraft wrote no STEP file"), "{e}");
    let (_, input, _, _) = logged_call(&log);
    assert!(
        !std::path::Path::new(&input).exists(),
        "the input temp file is gone"
    );
}

#[test]
fn a_solidcraft_failure_names_the_variable_and_keeps_the_temp_path_out() {
    // The stand-in fails and echoes the input path, as SolidCraft does; the error must name
    // MACHINABILITY_SOLIDCRAFT and carry no temp folder path, because the Discord answer of
    // the bot would otherwise show the host's temp folder.
    let _guard = ENV.lock().unwrap_or_else(|e| e.into_inner());
    let stored = data("solidcraft/clean.step");
    let log = stub_log("fail");
    use_stub(&stored, &log, false, Some("1"));
    let e =
        reader::solidcraft_to_step("part.json", b"x").expect_err("a stand-in that fails must fail");
    drop_stub_env();
    assert!(e.contains("SolidCraft failed"), "{e}");
    assert!(e.contains("MACHINABILITY_SOLIDCRAFT"), "{e}");
    let temp = std::env::temp_dir();
    assert!(
        !e.contains(&temp.display().to_string()),
        "no temp folder in the error: {e}"
    );
    let (_, input, _, output) = logged_call(&log);
    assert!(!e.contains(&input), "no input path in the error: {e}");
    assert!(!e.contains(&output), "no output path in the error: {e}");
    assert!(
        !std::path::Path::new(&input).exists(),
        "the input temp file is gone"
    );
    assert!(
        !std::path::Path::new(&output).exists(),
        "the output temp file is gone"
    );
}

#[test]
fn a_design_loads_through_solidcraft_and_the_reader() {
    // `reader::load` on a `.sc` design: the design path itself goes to `run` (not a temp
    // copy), and the STEP it writes goes to the reader. Both are stand-ins here, so the test
    // runs in every CI; the real programs run in the gated lane of tests/solidcraft.rs.
    let _guard = ENV.lock().unwrap_or_else(|e| e.into_inner());
    let stored = data("solidcraft/clean.step");
    let log = stub_log("design");
    use_stub(&stored, &log, false, None);
    let reader = format!("{}/tests/reader_stub.sh", env!("CARGO_MANIFEST_DIR"));
    unsafe {
        std::env::set_var("MACHINABILITY_READER", format!("{} \"{reader}\"", sh()));
        std::env::set_var("READER_BREP", data("solidcraft/clean.brep.json"));
    }
    let design = std::env::temp_dir().join(format!(
        "machinability-stub-{}-design.sc",
        std::process::id()
    ));
    std::fs::write(&design, b"stub design").expect("write the design stand-in");
    let design_str = design.to_str().expect("utf8").to_string();
    let b = reader::load(&design_str).unwrap_or_else(|e| panic!("{e}"));
    drop_stub_env();
    let stored_brep = reader::load(&data("solidcraft/clean.brep.json")).expect("stored");
    assert_eq!(b.faces.len(), stored_brep.faces.len(), "faces");
    assert_eq!(b.edges.len(), stored_brep.edges.len(), "edges");
    assert!(
        (b.volume - stored_brep.volume).abs() < 1e-3 * stored_brep.volume.max(1.0),
        "volume {} vs {}",
        b.volume,
        stored_brep.volume
    );
    let exp = common::expected();
    let fails = common::check_brep("clean", &b, &exp["parts"]["clean"]);
    assert!(fails.is_empty(), "{}", fails.join("\n"));
    let (run, input, out_flag, output) = logged_call(&log);
    assert_eq!((run.as_str(), out_flag.as_str()), ("run", "--out"));
    assert_eq!(
        input, design_str,
        "the design path itself goes to run, not a temp copy"
    );
    assert!(output.ends_with(".step"), "{output}");
    assert!(
        !std::path::Path::new(&output).exists(),
        "the output temp file is gone"
    );
    std::fs::remove_file(&design).ok();
}

#[test]
fn a_design_upload_loads_through_solidcraft_and_the_reader() {
    // `reader::load_upload` on a `.sc` upload: the bytes go to a temp file that keeps the
    // `.sc` extension, SolidCraft runs on that path, and the STEP it writes goes to the
    // reader. The bot refuses designs before `load_upload` (decision 33-solidcraft-input,
    // item 2), so this test is what covers the design branch of the upload path.
    let _guard = ENV.lock().unwrap_or_else(|e| e.into_inner());
    let stored = data("solidcraft/clean.step");
    let log = stub_log("upload");
    use_stub(&stored, &log, false, None);
    let reader = format!("{}/tests/reader_stub.sh", env!("CARGO_MANIFEST_DIR"));
    unsafe {
        std::env::set_var("MACHINABILITY_READER", format!("{} \"{reader}\"", sh()));
        std::env::set_var("READER_BREP", data("solidcraft/clean.brep.json"));
    }
    let b = reader::load_upload("part.sc", b"stub design").unwrap_or_else(|e| panic!("{e}"));
    drop_stub_env();
    let stored_brep = reader::load(&data("solidcraft/clean.brep.json")).expect("stored");
    assert_eq!(b.faces.len(), stored_brep.faces.len(), "faces");
    assert_eq!(b.edges.len(), stored_brep.edges.len(), "edges");
    assert!(
        (b.volume - stored_brep.volume).abs() < 1e-3 * stored_brep.volume.max(1.0),
        "volume {} vs {}",
        b.volume,
        stored_brep.volume
    );
    let exp = common::expected();
    let fails = common::check_brep("clean", &b, &exp["parts"]["clean"]);
    assert!(fails.is_empty(), "{}", fails.join("\n"));
    let (run, input, out_flag, output) = logged_call(&log);
    assert_eq!((run.as_str(), out_flag.as_str()), ("run", "--out"));
    assert!(
        input.ends_with(".sc"),
        "the temp input keeps the upload extension: {input}"
    );
    assert!(output.ends_with(".step"), "{output}");
    assert!(
        !std::path::Path::new(&input).exists() && !std::path::Path::new(&output).exists(),
        "both temp files are gone"
    );
}
