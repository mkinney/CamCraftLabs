//! Loads a part: a `.json` B-rep file as is, a STEP file through the reader container.
//! Provenance: the reader is OpenCascade (LGPL) in its own container, run as a separate program.

use crate::brep::Brep;
use std::io::Write;
use std::process::{Command, Stdio};

/// Image name of the reader container (tools/step-reader/Dockerfile).
pub const DEFAULT_IMAGE: &str = "camcraftlabs-step-reader";
/// Mesh deflection for the STEP reader, in mm.
pub const DEFLECTION: &str = "0.1";

pub fn load(path: &str) -> Result<Brep, String> {
    let lower = path.to_ascii_lowercase();
    if lower.ends_with(".json") {
        let text = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
        Brep::from_json(&text)
    } else if lower.ends_with(".step") || lower.ends_with(".stp") {
        let step = std::fs::read(path).map_err(|e| format!("{path}: {e}"))?;
        Brep::from_json(&run_reader(&step)?)
    } else if lower.ends_with(".solidcraft") {
        Err(format!(
            "{path}: .solidcraft files are not read yet; export the design to STEP from SolidCraft and analyze that file"
        ))
    } else {
        Err(format!(
            "{path}: unknown file type (use .step, .stp or a reader .json)"
        ))
    }
}

/// Loads a part from bytes in memory (nothing is written to disk). `name` only selects the
/// kind, by its extension, like [`load`]; the reader JSON is not accepted here, because
/// this is the path for files that a user uploads.
pub fn load_upload(name: &str, bytes: &[u8]) -> Result<Brep, String> {
    let lower = name.to_ascii_lowercase();
    if lower.ends_with(".step") || lower.ends_with(".stp") {
        Brep::from_json(&run_reader(bytes)?)
    } else if lower.ends_with(".solidcraft") {
        Err(format!(
            "{name}: .solidcraft files are not read yet; export the design to STEP from SolidCraft and analyze that file"
        ))
    } else {
        Err(format!("{name}: unknown file type (use .step or .stp)"))
    }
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
            c.args(["run", "--rm", "-i", &image]);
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
