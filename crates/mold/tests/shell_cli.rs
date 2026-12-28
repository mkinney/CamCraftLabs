//! The command `mold shell` (CamCraftLabs#961): what it prints and what it refuses.
//! Provenance: our own parts and sums.

#[path = "support/cut_box.rs"]
mod cut_box;

use cut_box::{P, cut_box};
use machinability::brep::Brep;

/// Silicone of 40 x 30 x 20 mm in a tray with walls and a floor of 10 mm, open at the top.
const TRAY: P = [60.0, 50.0, 30.0];
const ROOM: (P, P) = ([10.0, 10.0, 10.0], [50.0, 40.0, 31.0]);

fn moved_silicone() -> Brep {
    let mut b = cut_box([40.0, 30.0, 20.0], &[]);
    for p in b.faces.iter_mut().flat_map(|f| f.vertices.iter_mut()) {
        *p = p.map(|x| x + 10.0);
    }
    b
}

#[test]
fn the_command_prints_what_it_measured() {
    let dir = std::env::temp_dir().join(format!("mold-shell-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("a folder");
    let save = |name: &str, b: &Brep| {
        let one = |f: &machinability::brep::Face| {
            serde_json::json!({
                "id": f.id, "kind": f.kind, "area": f.area, "normal": f.normal,
                "vertices": f.vertices, "triangles": f.triangles,
            })
        };
        let faces: Vec<_> = b.faces.iter().map(one).collect();
        let text = serde_json::json!({"volume": 0.0, "faces": faces, "edges": []}).to_string();
        let path = dir.join(name);
        std::fs::write(&path, text).expect("a file");
        path.to_string_lossy().into_owned()
    };
    let skin = save("skin.json", &moved_silicone());
    let tray = save("tray.json", &cut_box(TRAY, &[ROOM]));
    let run = |args: &[&str]| {
        let args: Vec<String> = args.iter().map(|a| a.to_string()).collect();
        mold::shell_cli::run(&args)
    };
    let both = ["--silicone", &skin, "--shell", &tray];
    let text = run(&both).expect("text");
    for want in [
        "tray.json: comes off along -Z (no --pull was given",
        "70 % of its surface on the silicone has less than 1 degree of draft: F",
    ] {
        assert!(text.contains(want), "{want}: {text}");
    }
    let up = [&both[..], &["--pull", "+z"]].concat();
    let text = run(&up).expect("text");
    assert!(text.contains("something is in its way along +Z"), "{text}");
    assert!(
        text.contains("[RESIN-SHELL]") && !text.contains('{'),
        "{text}"
    );
    // The square of the length is infinite, but the direction is plain: +Z, not the free -Z.
    let long = [&both[..], &["--pull", "0,0,1e308"]].concat();
    assert_eq!(run(&long).expect("text"), text);
    let json = run(&[&up[..], &["--format", "json"]].concat()).expect("json");
    let v: serde_json::Value = serde_json::from_str(&json).expect("JSON");
    assert_eq!(v["halves"][0]["pull"][2], 1.0);
    assert!(v["halves"][0]["in_way"][0]["depth_mm"].is_f64(), "{v}");
    for (args, want) in [
        (&["--nope"][..], "unknown argument --nope"),
        (&["--silicone", &skin], "mold shell --silicone"),
        (&["--shell", &tray], "mold shell --silicone"),
        (&["--pull", "+z", "--shell", &tray], "--pull belongs after"),
        (
            &["--shell", &tray, "--pull", "x", "--pull", "y"],
            "--pull belongs after",
        ),
        (
            &["--silicone", &skin, "--shell", &tray, "--format", "xml"],
            "xml",
        ),
        (&["--shell"], "--shell needs a value"),
        (
            &["--silicone", &skin, "--shell", &tray, "--pull", "0,0,0"],
            "0,0,0",
        ),
    ] {
        let e = run(args).expect_err("refused");
        assert!(e.contains(want), "{args:?}: {e}");
    }
    std::fs::remove_dir_all(&dir).expect("the folder goes");
}
