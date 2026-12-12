//! Loads a part: a `.json` B-rep file as is, a STEP file through the reader container, and a
//! SolidCraft design (`.solidcraft`, `.sc`) through SolidCraft headless, which exports STEP.
//! Provenance: the STEP reader is OpenCascade (LGPL) in its own container and SolidCraft is a
//! separate program; both are run as external programs, never linked in.

use crate::brep::Brep;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

/// Image name of the reader container (tools/step-reader/Dockerfile).
pub const DEFAULT_IMAGE: &str = "camcraftlabs-step-reader";
/// Mesh deflection for the STEP reader, in mm.
pub const DEFLECTION: &str = "0.1";
/// Program that runs SolidCraft headless; `MACHINABILITY_SOLIDCRAFT` replaces it.
pub const DEFAULT_SOLIDCRAFT: &str = "solidcraft-cli";
/// Names the reader's container, so that a caller that stops this process can remove it
/// (CamCraftLabs#378: the Discord bot's time limit). Not set: Docker picks a name.
pub const CONTAINER_ENV: &str = "MACHINABILITY_CONTAINER";

/// True when the STEP reader runs in a container, false when `MACHINABILITY_READER` names a
/// program of this host.
pub fn uses_container() -> bool {
    std::env::var("MACHINABILITY_READER").map_or(true, |line| line.trim().is_empty())
}

pub fn load(path: &str) -> Result<Brep, String> {
    let lower = path.to_ascii_lowercase();
    if lower.ends_with(".json") {
        let text = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
        Brep::from_json(&text)
    } else if lower.ends_with(".step") || lower.ends_with(".stp") {
        let step = std::fs::read(path).map_err(|e| format!("{path}: {e}"))?;
        Brep::from_json(&run_reader(&step)?)
    } else if is_design(&lower) {
        Brep::from_json(&run_reader(&design_to_step(path)?)?)
    } else {
        Err(format!(
            "{path}: unknown file type (use .step, .stp, .solidcraft, .sc or a reader .json)"
        ))
    }
}

/// Loads a part from bytes in memory (nothing is kept; a SolidCraft design goes to a temp file
/// only while SolidCraft runs). `name` only selects the kind, by its extension, like [`load`];
/// the reader JSON is not accepted here, because this is the path for files that a user uploads.
/// The Discord bot refuses designs before this call (decision 33-solidcraft-input, item 2), so
/// no production caller sends a design here yet; the design branch is pinned by a stand-in test.
pub fn load_upload(name: &str, bytes: &[u8]) -> Result<Brep, String> {
    let lower = name.to_ascii_lowercase();
    if lower.ends_with(".step") || lower.ends_with(".stp") {
        Brep::from_json(&run_reader(bytes)?)
    } else if is_design(&lower) {
        Brep::from_json(&run_reader(&solidcraft_to_step(name, bytes)?)?)
    } else {
        Err(format!(
            "{name}: unknown file type (use .step, .stp, .solidcraft or .sc)"
        ))
    }
}

fn is_design(lower: &str) -> bool {
    lower.ends_with(".solidcraft") || lower.ends_with(".sc")
}

/// Exports the SolidCraft design (or command script) held in `script` to STEP bytes by running
/// SolidCraft headless. The bytes go to a temp file, because SolidCraft reads designs from a
/// path; the temp files are removed before this returns.
pub fn solidcraft_to_step(name: &str, script: &[u8]) -> Result<Vec<u8>, String> {
    // `solidcraft-cli run` opens a command script (.json), a design (.sc, .solidcraft) or a
    // STEP file by the file's extension, so the temp input keeps the upload's extension
    // (checked on SolidCraft 0.57.0).
    let lower = name.to_ascii_lowercase();
    let ext = if lower.ends_with(".sc") {
        "sc"
    } else if lower.ends_with(".json") {
        "json"
    } else {
        "solidcraft"
    };
    let input = temp_file(ext);
    // create_new: the write fails rather than follow a file or a symlink that already sits
    // at the temp name (the name carries the process id, the time and a counter).
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&input)
        .map_err(|e| format!("{name}: {e}"))?;
    // A write that fails partway (a full disk, for example) must not leave the partial upload
    // in the temp folder either.
    file.write_all(script).map_err(|e| {
        let _ = std::fs::remove_file(&input);
        format!("{name}: {e}")
    })?;
    drop(file);
    let result = run_solidcraft(&input).and_then(|out| {
        let step = std::fs::read(&out).map_err(|e| format!("SolidCraft wrote no STEP file: {e}"));
        let _ = std::fs::remove_file(&out);
        step
    });
    let _ = std::fs::remove_file(&input);
    result
}

/// Exports the SolidCraft design at `path` to STEP bytes, the same way as [`solidcraft_to_step`].
fn design_to_step(path: &str) -> Result<Vec<u8>, String> {
    run_solidcraft(Path::new(path)).and_then(|out| {
        let step = std::fs::read(&out).map_err(|e| format!("SolidCraft wrote no STEP file: {e}"));
        let _ = std::fs::remove_file(&out);
        step
    })
}

/// Runs the SolidCraft command `script` (a command script, JSON) on the design or STEP file at
/// `base` (`solidcraft-cli run <script> --in <base> --out <temp>.step [--save <temp>.sc]`), and
/// gives the STEP of the changed part and, with `design`, the changed design. For "Apply fix"
/// (CamCraftLabs#264). The files go in a new temp folder, removed before this returns; the STEP
/// is written there under the base's own name, because SolidCraft names the part in the STEP
/// after the output file.
pub fn solidcraft_apply(
    base: &Path,
    script: &[u8],
    design: bool,
) -> Result<(Vec<u8>, Option<Vec<u8>>), String> {
    // create_dir fails rather than use a folder that already sits at the temp name.
    let dir = temp_file("fix");
    std::fs::create_dir(&dir).map_err(|e| format!("fix temp folder: {e}"))?;
    let result = apply_in(&dir, base, script, design);
    let _ = std::fs::remove_dir_all(&dir);
    result
}

fn apply_in(
    dir: &Path,
    base: &Path,
    script: &[u8],
    design: bool,
) -> Result<(Vec<u8>, Option<Vec<u8>>), String> {
    let input = dir.join("fix.json");
    std::fs::write(&input, script).map_err(|e| format!("fix script: {e}"))?;
    let stem: String = base
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
        .collect();
    let stem = if stem.is_empty() {
        "part".to_string()
    } else {
        stem
    };
    let saved = design.then(|| dir.join(format!("{stem}.sc")));
    let mut extra: Vec<std::ffi::OsString> = vec!["--in".into(), base.as_os_str().to_owned()];
    if let Some(s) = &saved {
        extra.push("--save".into());
        extra.push(s.as_os_str().to_owned());
    }
    let out = run_solidcraft_into(&input, &extra, dir.join(format!("{stem}.step")))?;
    let step = std::fs::read(&out).map_err(|e| format!("SolidCraft wrote no STEP file: {e}"))?;
    let sc = match &saved {
        Some(s) => Some(std::fs::read(s).map_err(|e| format!("SolidCraft saved no design: {e}"))?),
        None => None,
    };
    Ok((step, sc))
}

/// Reads STEP bytes through the reader (the reader checks the file as it reads it).
pub fn read_step(step: &[u8]) -> Result<Brep, String> {
    Brep::from_json(&run_reader(step)?)
}

/// Runs `solidcraft-cli run <input> --out <temp>.step` and gives the output path.
/// `MACHINABILITY_SOLIDCRAFT` replaces the command (words split on spaces), as
/// `MACHINABILITY_READER` does for the STEP reader.
fn run_solidcraft(input: &Path) -> Result<std::path::PathBuf, String> {
    run_solidcraft_with(input, &[])
}

/// `run_solidcraft` with more arguments after the input (`--in`, `--save`).
fn run_solidcraft_with(
    input: &Path,
    extra: &[std::ffi::OsString],
) -> Result<std::path::PathBuf, String> {
    run_solidcraft_into(input, extra, temp_file("step"))
}

/// `run_solidcraft_with`, writing the STEP to `output`.
fn run_solidcraft_into(
    input: &Path,
    extra: &[std::ffi::OsString],
    output: std::path::PathBuf,
) -> Result<std::path::PathBuf, String> {
    let mut cmd = match std::env::var("MACHINABILITY_SOLIDCRAFT") {
        Ok(line) if !line.trim().is_empty() => {
            let mut words = line.split_whitespace();
            let mut c = Command::new(words.next().unwrap_or(DEFAULT_SOLIDCRAFT));
            c.args(words);
            c
        }
        _ => Command::new(DEFAULT_SOLIDCRAFT),
    };
    cmd.arg("run")
        .arg(input)
        .args(extra)
        .arg("--out")
        .arg(&output)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let out = cmd.output().map_err(|e| {
        format!(
            "cannot start SolidCraft ({e}); install SolidCraft so that solidcraft-cli is on PATH, \
             or set MACHINABILITY_SOLIDCRAFT to its command"
        )
    })?;
    if out.status.success() {
        Ok(output)
    } else {
        let _ = std::fs::remove_file(&output);
        // SolidCraft echoes the input path in its errors, and this text can reach a Discord
        // answer: the temp paths are taken out, and the variable is named as the
        // cannot-start branch names it (decision 33-solidcraft-input).
        let tail = String::from_utf8_lossy(&out.stderr)
            .lines()
            .last()
            .unwrap_or("no message")
            .to_string();
        let tail = tail
            .replace(&input.display().to_string(), "[input]")
            .replace(&output.display().to_string(), "[output]")
            .replace(&std::env::temp_dir().display().to_string(), "[temp]");
        let code = out
            .status
            .code()
            .map(|c| c.to_string())
            .unwrap_or_else(|| "a signal".to_string());
        Err(format!(
            "SolidCraft failed (exit {code}); if the command is wrong, set \
             MACHINABILITY_SOLIDCRAFT to its command. Last line: {tail}"
        ))
    }
}

/// A fresh file name in the system temp dir: process id, time and a counter, so that two
/// parts analyzed at once do not clash.
fn temp_file(ext: &str) -> std::path::PathBuf {
    static SEQ: AtomicU64 = AtomicU64::new(0);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let n = SEQ.fetch_add(1, Ordering::Relaxed);
    std::env::temp_dir().join(format!(
        "machinability-{}-{nanos}-{n}.{ext}",
        std::process::id()
    ))
}

/// Runs the reader with the STEP text on stdin. `MACHINABILITY_READER` replaces the
/// command (words split on spaces; it gets `- <deflection>` as arguments), for a host
/// that has OCP installed. Otherwise `docker run` starts the container image.
fn run_reader(step: &[u8]) -> Result<String, String> {
    let mut cmd = match std::env::var("MACHINABILITY_READER") {
        Ok(line) if !line.trim().is_empty() => {
            let mut words = line.split_whitespace();
            let mut c = Command::new(words.next().unwrap_or("python3"));
            c.args(words);
            c
        }
        _ => {
            let image =
                std::env::var("MACHINABILITY_IMAGE").unwrap_or_else(|_| DEFAULT_IMAGE.into());
            let mut c = Command::new("docker");
            c.args(["run", "--rm", "-i"]);
            if let Ok(name) = std::env::var(CONTAINER_ENV)
                && !name.is_empty()
            {
                c.args(["--name", &name]);
            }
            c.arg(&image);
            c
        }
    };
    cmd.args(["-", DEFLECTION])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = cmd
        .spawn()
        .map_err(|e| format!("cannot start the STEP reader ({e}); build it with `docker build -t {DEFAULT_IMAGE} tools/step-reader`"))?;
    let mut stdin = child.stdin.take().ok_or("STEP reader: no stdin")?;
    let data = step.to_vec();
    let writer = std::thread::spawn(move || stdin.write_all(&data));
    let out = child
        .wait_with_output()
        .map_err(|e| format!("STEP reader: {e}"))?;
    let _ = writer.join();
    if !out.status.success() && out.stdout.is_empty() {
        return Err(format!(
            "STEP reader failed: {}",
            String::from_utf8_lossy(&out.stderr)
                .lines()
                .last()
                .unwrap_or("no message")
        ));
    }
    String::from_utf8(out.stdout).map_err(|e| format!("STEP reader output: {e}"))
}
