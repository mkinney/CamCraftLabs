//! The `mold` command: formats, the draft script file, and errors (exit 2).

mod common;

use common::data;
use serde_json::Value;
use std::process::Command;

fn mold(args: &[&str]) -> (i32, String, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_mold"))
        .args(args)
        .output()
        .expect("run mold");
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).into_owned(),
        String::from_utf8_lossy(&o.stderr).into_owned(),
    )
}

fn part(name: &str) -> String {
    data(&format!("parts/{name}.brep.json"))
}

#[test]
fn check_prints_text_json_and_markdown() {
    let p = part("undercut");
    let (code, out, _) = mold(&["check", &p]);
    assert_eq!(code, 0);
    assert!(
        out.contains("pull +Z") && out.contains("MOLD-UNDERCUT"),
        "{out}"
    );
    let (code, out, _) = mold(&["check", &p, "--format", "json", "--material", "ABS"]);
    assert_eq!(code, 0);
    let v: Value = serde_json::from_str(&out).expect("json");
    assert_eq!(v["material"], "abs");
    let (code, out, _) = mold(&["check", &p, "--format", "markdown"]);
    assert_eq!(code, 0);
    assert!(out.contains("MOLD-UNDERCUT"), "{out}");
}

#[test]
fn draft_script_writes_the_solid_draft_steps() {
    let file = std::env::temp_dir().join(format!("mold-draft-{}.json", std::process::id()));
    let f = file.to_str().expect("path");
    let (code, _, err) = mold(&["check", &part("draft"), "--draft-script", f]);
    assert_eq!(code, 0, "{err}");
    let v: Value =
        serde_json::from_str(&std::fs::read_to_string(&file).expect("script")).expect("json");
    let _ = std::fs::remove_file(&file);
    let steps = v["commands"].as_array().expect("commands");
    assert_eq!(steps.len(), 2);
    assert!(steps.iter().all(|s| s["command"] == "solid.draft"));
    // no draft finding, no script
    let (code, _, err) = mold(&["check", &part("clean"), "--draft-script", f]);
    assert_eq!(code, 2);
    assert!(err.contains("no draft finding"), "{err}");
}

#[test]
fn make_writes_the_mold_and_part_scripts() {
    let dir = std::env::temp_dir().join(format!("mold-make-cli-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("dir");
    let (m, p) = (dir.join("m.json"), dir.join("p.json"));
    let (ms, ps) = (m.to_str().expect("path"), p.to_str().expect("path"));
    let clean = part("clean");
    let args = [
        "make",
        &clean,
        "--machine",
        "morgan-g100t",
        "--part-body",
        "clean",
        "--out",
        ms,
        "--part-out",
        ps,
    ];
    let (code, out, err) = mold(&args);
    assert_eq!(code, 0, "{err}");
    assert!(
        out.contains("morgan-g100t") && out.contains("solidcraft-cli run"),
        "{out}"
    );
    let read = |f: &std::path::Path| -> Value {
        serde_json::from_str(&std::fs::read_to_string(f).expect("script")).expect("json")
    };
    let (mold_s, part_s) = (read(&m), read(&p));
    let last = mold_s["commands"]
        .as_array()
        .and_then(|c| c.last())
        .cloned();
    assert_eq!(last.expect("commands")["command"], "solid.split_body");
    assert_eq!(part_s["commands"][0]["command"], "solid.scale");
    let mut json_args = args.to_vec();
    json_args.extend(["--format", "json"]);
    let (code, out, err) = mold(&json_args);
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(code, 0, "{err}");
    let v: Value = serde_json::from_str(&out).expect("json");
    assert_eq!(v["plan"]["machine"], "morgan-g100t");
    assert!(v["report"]["findings"].is_array(), "{out}");
}

#[test]
fn make_refuses_missing_or_unknown_settings() {
    let clean = part("clean");
    let base = ["make", clean.as_str(), "--part-body", "clean"];
    let with = |more: &[&'static str]| {
        let mut a = base.to_vec();
        a.extend_from_slice(more);
        mold(&a)
    };
    let (code, _, err) = with(&["--out", "x.json"]);
    assert_eq!(
        (code, err.contains("no default machine")),
        (2, true),
        "{err}"
    );
    let (code, _, err) = with(&["--machine", "tormach"]);
    assert_eq!((code, err.contains("--out")), (2, true), "{err}");
    let (code, _, err) = with(&["--machine", "lathe", "--out", "x.json"]);
    assert_eq!((code, err.contains("use one of")), (2, true), "{err}");
    let (code, _, err) = with(&["--machine", "tormach", "--out", "x.json", "--format", "xml"]);
    assert_eq!((code, err.contains("unknown format")), (2, true), "{err}");
    let (code, _, err) = with(&["--machine", "tormach", "--out", "x.json", "--add-draft"]);
    assert_eq!((code, err.contains("offers no draft")), (2, true), "{err}");
    let (code, _, err) = mold(&["make", &clean, "--machine", "tormach", "--out", "x.json"]);
    assert_eq!((code, err.contains("--part-body")), (2, true), "{err}");
    assert!(!std::path::Path::new("x.json").exists());
}

#[test]
fn make_takes_two_or_four_cavities() {
    let dir = std::env::temp_dir().join(format!("mold-make-cav-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("dir");
    let m = dir.join("m.json");
    let clean = part("clean");
    let args = |n: &'static str, machine: &'static str| {
        let ms = m.to_str().expect("path").to_string();
        let a = ["make", &clean, "--part-body", "clean", "--machine", machine];
        let mut v: Vec<String> = a.iter().map(|s| s.to_string()).collect();
        v.extend(["--out".into(), ms, "--cavities".into(), n.into()]);
        v
    };
    let run = |v: Vec<String>| mold(&v.iter().map(String::as_str).collect::<Vec<_>>());
    let (code, out, err) = run(args("4", "tormach"));
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("cavities: 4 (H)"), "{out}");
    let s: Value =
        serde_json::from_str(&std::fs::read_to_string(&m).expect("script")).expect("json");
    let moves = s["commands"].as_array().map_or(0, |c| {
        c.iter().filter(|x| x["command"] == "solid.move").count()
    });
    assert_eq!(moves, 4);
    // Two clean parts in PP need more clamp than the Morgan press gives: refused, no script.
    let _ = std::fs::remove_file(&m);
    let (code, _, err) = run(args("2", "morgan-g100t"));
    assert_eq!((code, err.contains("MOLD-CLAMP")), (2, true), "{err}");
    assert!(!m.exists());
    let (code, _, err) = run(args("3", "tormach"));
    assert_eq!((code, err.contains("1, 2 or 4")), (2, true), "{err}");
    let (code, _, err) = mold(&[
        "make",
        &clean,
        "--part-body",
        "clean",
        "--process",
        "resin-silicone",
        "--out",
        "x.json",
        "--cavities",
        "2",
    ]);
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!((code, err.contains("injection mold")), (2, true), "{err}");
}

#[test]
fn check_and_make_take_a_gravity_casting_process() {
    let thick = part("thick");
    let (code, out, err) = mold(&[
        "check",
        &thick,
        "--process",
        "zamak-gravity",
        "--material",
        "Zamak-3",
        "--format",
        "json",
    ]);
    assert_eq!(code, 0, "{err}");
    let v: Value = serde_json::from_str(&out).expect("json");
    assert_eq!(v["material"], "zamak-3");
    assert_eq!(v["cast"]["process"], "zamak-gravity");
    let dir = std::env::temp_dir().join(format!("mold-cast-cli-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("dir");
    let m = dir.join("m.json");
    let ms = m.to_str().expect("path");
    let base = [
        "make",
        thick.as_str(),
        "--part-body",
        "thick",
        "--out",
        ms,
        "--process",
        "gravity-permanent",
    ];
    let with = |more: &[&str]| {
        let mut a = base.to_vec();
        a.extend_from_slice(more);
        mold(&a)
    };
    let (code, out, err) = with(&["--material", "aluminium-a356", "--crucible", "no-20"]);
    assert_eq!(code, 0, "{err}");
    assert!(
        out.contains("gravity-permanent casting") && out.contains("CAST-MELT"),
        "{out}"
    );
    let script: Value =
        serde_json::from_str(&std::fs::read_to_string(&m).expect("script")).expect("json");
    let names: Vec<&str> = script["commands"]
        .as_array()
        .expect("commands")
        .iter()
        .filter_map(|c| c["params"]["name"].as_str())
        .collect();
    for piece in [
        "Pouring basin",
        "Sprue",
        "Sprue well",
        "Runner",
        "Ingate",
        "Riser",
    ] {
        assert!(names.contains(&piece), "{piece}: {names:?}");
    }
    // The refusal names the material and the process as the dialogs show them, and the metals
    // that do go with it (CamCraftLabs#1503).
    let (code, _, err) = with(&["--material", "pp"]);
    assert_eq!(
        (
            code,
            err.contains("Polypropylene (PP)")
                && err.contains("does not take it")
                && err.contains("Aluminium casting alloy (A356 and similar)")
        ),
        (2, true),
        "{err}"
    );
    let (code, _, err) = with(&[]);
    assert_eq!((code, err.contains("give the metal")), (2, true), "{err}");
    let (code, _, err) = with(&["--material", "bronze", "--machine", "tormach"]);
    assert_eq!((code, err.contains("--machine is for")), (2, true), "{err}");
    let (code, _, err) = with(&["--material", "bronze", "--crucible-cm3", "lots"]);
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!((code, err.contains("a number")), (2, true), "{err}");
}

/// The rule ids of `mold check <undercut part> <more> --format json`.
fn undercut_rules(more: &[&str]) -> Vec<String> {
    let p = part("undercut");
    let mut args = vec!["check", p.as_str(), "--format", "json"];
    args.extend_from_slice(more);
    let (code, out, err) = mold(&args);
    assert_eq!(code, 0, "{more:?}: {err}");
    let v: Value = serde_json::from_str(&out).expect("json");
    v["report"]["findings"]
        .as_array()
        .expect("findings")
        .iter()
        .map(|f| f["rule_id"].as_str().expect("rule").to_string())
        .collect()
}

#[test]
fn a_side_action_across_the_window_makes_the_undercut_a_costed_finding() {
    // CamCraftLabs#569: the window through the +Y wall of the `undercut` box.
    let has = |rules: &[String], id: &str| rules.iter().any(|r| r == id);
    let plain = undercut_rules(&[]);
    assert!(has(&plain, "MOLD-UNDERCUT") && !has(&plain, "MOLD-SIDE-ACTION"));
    let slide = undercut_rules(&["--side-action", "+y"]);
    assert!(
        has(&slide, "MOLD-SIDE-ACTION") && !has(&slide, "MOLD-UNDERCUT"),
        "{slide:?}"
    );
    // Repeated, or as one list: the one that frees the window counts.
    for more in [
        &["--side-action", "+x", "--side-action", "+y"][..],
        &["--side-action", "+x;0,1,0"][..],
    ] {
        assert!(has(&undercut_rules(more), "MOLD-SIDE-ACTION"), "{more:?}");
    }
    let wrong = undercut_rules(&["--side-action", "-y"]);
    assert!(has(&wrong, "MOLD-UNDERCUT") && !has(&wrong, "MOLD-SIDE-ACTION"));
    let (code, out, _) = mold(&["check", &part("undercut"), "--side-action", "+y"]);
    assert_eq!(code, 0);
    assert!(
        out.contains("costly [MOLD-SIDE-ACTION]") && out.contains("leaves along +Y"),
        "{out}"
    );
    // Along the pull it is no side action; a slide is not drawn by mold make.
    let (code, _, err) = mold(&["check", &part("undercut"), "--side-action", "-z"]);
    assert_eq!(
        (code, err.contains("runs along the pull")),
        (2, true),
        "{err}"
    );
    let (code, _, err) = mold(&["check", &part("undercut"), "--side-action", ";"]);
    assert_eq!((code, err.contains("give a direction")), (2, true), "{err}");
    let (code, _, err) = mold(&[
        "render",
        &part("undercut"),
        "--page",
        "--machine",
        "tormach",
        "--side-action",
        "+y",
    ]);
    assert_eq!((code, err.contains("draws no slide")), (2, true), "{err}");
}

#[test]
fn bad_arguments_exit_2() {
    for args in [
        vec!["check"],
        vec!["check", "x.step", "--pull", "sideways"],
        vec!["check", "x.step", "--parting", "low"],
        vec!["check", "x.step", "--material", "wood"],
        vec!["check", "x.step", "--texture", "0"],
        vec!["check", "x.step", "--side-action", "sideways"],
        vec!["check", "x.step", "--side-action"],
        vec!["check", "x.step", "--nope"],
        vec!["check", "/no/such/part.step"],
        vec!["frobnicate"],
    ] {
        let (code, _, err) = mold(&args);
        assert_eq!(code, 2, "{args:?}");
        assert!(err.starts_with("mold: "), "{err}");
    }
    let (code, _, err) = mold(&["check", &part("clean"), "--format", "xml"]);
    assert_eq!((code, err.contains("unknown format")), (2, true));
}
