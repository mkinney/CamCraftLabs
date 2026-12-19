//! `mold make --process` (CamCraftLabs#236): epoxy tooling and the silicone molds from the
//! command line, and the refusals (exit 2).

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

fn read(f: &std::path::Path) -> Value {
    serde_json::from_str(&std::fs::read_to_string(f).expect("script")).expect("json")
}

#[test]
fn resin_silicone_writes_the_silicone_mold_and_the_master() {
    let dir = std::env::temp_dir().join(format!("mold-silicone-cli-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("dir");
    let (m, p) = (dir.join("m.json"), dir.join("p.json"));
    let boss = part("boss");
    let args = [
        "make",
        &boss,
        "--process",
        "resin-silicone",
        "--part-body",
        "boss",
        "--out",
        m.to_str().expect("path"),
        "--part-out",
        p.to_str().expect("path"),
    ];
    let (code, out, err) = mold(&args);
    assert_eq!(code, 0, "{err}");
    assert!(
        out.contains("resin-silicone mold for smooth-cast-300 in mold-star")
            && out.contains("3 keys"),
        "{out}"
    );
    assert!(out.contains("RESIN-BOX"), "{out}");
    let (mold_s, part_s) = (read(&m), read(&p));
    let names: Vec<&str> = mold_s["commands"]
        .as_array()
        .expect("commands")
        .iter()
        .filter_map(|c| c["command"].as_str())
        .collect();
    assert_eq!(names[..3], ["solid.scale", "solid.box", "solid.combine"]);
    assert!(names.contains(&"solid.split_body"));
    assert_eq!(names.iter().filter(|n| **n == "solid.sphere").count(), 6);
    assert_eq!(part_s["commands"][0]["command"], "solid.scale");
    let mut json_args = args.to_vec();
    json_args.extend(["--format", "json", "--mold-material", "smooth-sil"]);
    let (code, out, err) = mold(&json_args);
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(code, 0, "{err}");
    let v: Value = serde_json::from_str(&out).expect("json");
    assert_eq!(v["plan"]["mold_material"], "smooth-sil");
    assert_eq!(v["plan"]["keys"].as_array().map(Vec::len), Some(3));
}

#[test]
fn epoxy_tooling_writes_the_injection_mold_with_the_epoxy_findings() {
    let dir = std::env::temp_dir().join(format!("mold-epoxy-cli-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("dir");
    let m = dir.join("m.json");
    let clean = part("clean");
    let (code, out, err) = mold(&[
        "make",
        &clean,
        "--machine",
        "morgan-g100t",
        "--process",
        "epoxy-tooling",
        "--mold-material",
        "sika-ec433",
        "--part-body",
        "clean",
        "--out",
        m.to_str().expect("path"),
    ]);
    let script = read(&m);
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(code, 0, "{err}");
    assert!(
        out.contains("cast in sika-ec433") && out.contains("EPOXY-LIMITS"),
        "{out}"
    );
    assert!(
        script["note"]
            .as_str()
            .unwrap_or("")
            .contains("epoxy tooling")
    );
}

#[test]
fn the_process_options_are_refused_where_they_do_not_belong() {
    let clean = part("clean");
    let run = |more: &[&str]| {
        let mut a = vec![
            "make",
            clean.as_str(),
            "--part-body",
            "clean",
            "--out",
            "x.json",
        ];
        a.extend_from_slice(more);
        mold(&a)
    };
    for (more, want) in [
        (vec!["--process", "sand"], "use injection"),
        (
            vec!["--process", "resin-silicone", "--machine", "tormach"],
            "not a silicone mold",
        ),
        (vec!["--process", "epoxy-tooling"], "no default machine"),
        (
            vec!["--process", "pewter-silicone", "--material", "zamak-3"],
            "OPEN-ZAMAK-GRAVITY",
        ),
        (
            vec!["--machine", "tormach", "--mold-material", "sika-ec415"],
            "--mold-material",
        ),
        (
            vec![
                "--process",
                "epoxy-tooling",
                "--machine",
                "tormach",
                "--material",
                "smooth-cast-300",
            ],
            "material",
        ),
        // Gravity casting (CamCraftLabs#235) next to the processes of CamCraftLabs#236.
        (
            vec![
                "--process",
                "gravity-permanent",
                "--material",
                "aluminium-a356",
                "--machine",
                "tormach",
            ],
            "not a gravity mold",
        ),
        (
            vec![
                "--process",
                "gravity-permanent",
                "--material",
                "aluminium-a356",
                "--mold-material",
                "sika-ec415",
            ],
            "--mold-material",
        ),
        (
            vec![
                "--process",
                "epoxy-tooling",
                "--machine",
                "tormach",
                "--crucible",
                "no-20",
            ],
            "gravity mold",
        ),
        (
            vec!["--process", "resin-silicone", "--crucible-cm3", "500"],
            "gravity mold",
        ),
        // Rotational molding (CamCraftLabs#618) has no mold of `mold make`.
        (
            vec!["--process", "rotational", "--material", "hdpe"],
            "does not make a rotational mold",
        ),
    ] {
        let (code, _, err) = run(&more);
        assert_eq!((code, err.contains(want)), (2, true), "{more:?}: {err}");
    }
    assert!(!std::path::Path::new("x.json").exists());
}
