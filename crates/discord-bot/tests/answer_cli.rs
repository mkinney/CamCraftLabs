//! The `answer` mode on its command line (CamCraftLabs#167), as CamCraft Bot runs it: the
//! reply on stdout with exit 0, a plain error on stderr with exit 2 for a bad or oversized
//! input, and `/machinability` through the whole program and the reader stand-in of
//! `tests/fake_reader.sh`. Nothing is deployed.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde_json::{Value, json};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn opts(pairs: &[(&str, Value)]) -> Value {
    Value::Array(
        pairs
            .iter()
            .map(|(k, v)| json!({ "name": k, "value": v }))
            .collect(),
    )
}

/// The input of the `answer` mode for one command, with a local file on a file option.
fn input(name: &str, options: Value, file: Option<&Path>) -> Value {
    let mut opts = options;
    if let Some(path) = file {
        let mut list = opts.as_array().cloned().unwrap_or_default();
        list.insert(0, json!({ "name": "file", "path": path.to_string_lossy() }));
        opts = Value::Array(list);
    }
    json!({ "type": 2, "member": { "user": { "id": "u1" } },
            "data": { "name": name, "options": opts } })
}

/// Runs the program with `stdin` and gives its exit code, stdout and stderr.
fn run(stdin: &str, extra_env: &[(&str, String)]) -> (Option<i32>, String, String) {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_discord-bot"));
    cmd.args(["answer", "--root"]).arg(root());
    for (k, v) in extra_env {
        cmd.env(k, v);
    }
    let mut child = cmd
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn");
    child
        .stdin
        .as_mut()
        .expect("stdin")
        .write_all(stdin.as_bytes())
        .expect("write");
    let out = child.wait_with_output().expect("output");
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

#[test]
fn the_program_answers_on_its_command_line() {
    let good = input(
        "ncfact",
        opts(&[("control", json!("haas-ngc-mill")), ("code", json!("G01"))]),
        None,
    )
    .to_string();
    let (code, out, err) = run(&good, &[]);
    assert_eq!((code, err.as_str()), (Some(0), ""), "{out}{err}");
    let reply: Value = serde_json::from_str(out.trim()).expect("the reply is JSON");
    assert_eq!(reply["type"], 4);
    assert!(
        reply["data"]["content"]
            .as_str()
            .is_some_and(|t| t.contains("G01")),
        "{reply}"
    );

    let (code, out, err) = run("not json", &[]);
    assert_eq!(code, Some(2), "{out}");
    assert!(err.starts_with("discord-bot: "), "{err}");

    let (code, _, err) = run(
        &"x".repeat((discord_bot::answer::MAX_INPUT + 16) as usize),
        &[],
    );
    assert_eq!(code, Some(2));
    assert!(err.contains("too large"), "{err}");
}

#[test]
#[cfg_attr(windows, ignore = "needs sh: the bot runs on Linux only")]
fn the_real_reader_answers_a_part() {
    let dir =
        Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("answer-cli-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("scratch");
    let part_file = root().join("data/machinability/parts/thin_wall.step");
    let stdin = input("machinability", json!([]), Some(&part_file)).to_string();
    let reader = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fake_reader.sh");
    let tmp = dir.join("tmp");
    std::fs::create_dir_all(&tmp).expect("tmp");
    let (code, out, err) = run(
        &stdin,
        &[
            ("MACHINABILITY_READER", format!("sh {}", reader.display())),
            ("TMPDIR", tmp.to_string_lossy().into_owned()),
        ],
    );
    assert_eq!(code, Some(0), "{err}");
    let reply: Value = serde_json::from_str(out.trim()).expect("the reply is JSON");
    let said = reply["data"]["content"].as_str().expect("content");
    assert!(
        said.contains("score") && said.contains("thin_wall.step"),
        "{said}"
    );
    assert!(said.contains("not kept"), "{said}");
    let left: Vec<_> = std::fs::read_dir(&tmp).expect("tmp").flatten().collect();
    assert!(left.is_empty(), "files left behind: {left:?}");
    let _ = std::fs::remove_dir_all(&dir);
}
