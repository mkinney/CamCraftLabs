//! Shared by the part tests: the expected findings of each test part (data/machinability/expected.json).
#![allow(dead_code)]

use machinability::{Analysis, Settings};
use serde_json::Value;
use std::collections::BTreeMap;

/// The `sh` that runs the stand-ins, as a word of a command variable. An ordinary Windows has none
/// on its PATH (CamCraftLabs#1132), but Git for Windows brings one: `<Git>\bin\sh.exe`.
pub fn sh() -> String {
    if !cfg!(windows) {
        return "sh".to_string();
    }
    let out = std::process::Command::new("git")
        .arg("--exec-path")
        .output()
        .expect("git");
    let git = String::from_utf8(out.stdout).expect("utf8");
    let sh = std::path::Path::new(git.trim())
        .ancestors()
        .map(|dir| dir.join("bin").join("sh.exe"))
        .find(|sh| sh.is_file())
        .expect("the sh of Git for Windows");
    format!("\"{}\"", sh.display())
}

pub fn data(name: &str) -> String {
    format!(
        "{}/../../data/machinability/{name}",
        env!("CARGO_MANIFEST_DIR")
    )
}

pub fn expected() -> Value {
    let text = std::fs::read_to_string(data("expected.json")).expect("expected.json");
    serde_json::from_str(&text).expect("expected.json parses")
}

pub fn counts(a: &Analysis) -> BTreeMap<String, u64> {
    let mut m = BTreeMap::new();
    for f in &a.report.findings {
        *m.entry(f.rule_id.clone()).or_insert(0) += 1;
    }
    m
}

/// Analyzes every part as `parts/<name>.<ext>` and compares it with its expected findings.
/// Returns the list of differences (empty when all match).
pub fn check_parts(ext: &str) -> Vec<String> {
    let exp = expected();
    let parts = exp["parts"].as_object().expect("parts");
    assert!(
        parts.len() >= 8,
        "the set has a clean part and seven problem parts"
    );
    let mut fails: Vec<String> = Vec::new();
    for (name, want) in parts {
        let path = data(&format!("parts/{name}.{ext}"));
        fails.extend(check_one(name, &path, want));
    }
    fails
}

/// Analyzes every `<name>.<ext>` stored in `dir` (for example the parts made again in
/// SolidCraft, `solidcraft/`) that `expected.json` knows, and compares it with its expected
/// findings. Returns the list of differences (empty when all match).
pub fn check_dir(ext: &str, dir: &str) -> Vec<String> {
    let exp = expected();
    let root = data(dir);
    let mut names: Vec<String> = std::fs::read_dir(&root)
        .unwrap_or_else(|e| panic!("{root}: {e}"))
        .filter_map(|e| e.ok())
        .filter_map(|e| e.file_name().into_string().ok())
        .filter_map(|f| f.strip_suffix(&format!(".{ext}")).map(String::from))
        .collect();
    names.sort();
    assert!(
        names.len() >= 8,
        "{dir}: the set has a clean part and seven problem parts"
    );
    let mut fails: Vec<String> = Vec::new();
    for name in names {
        let Some(want) = exp["parts"].get(&name) else {
            fails.push(format!("{dir}/{name}: expected.json has no such part"));
            continue;
        };
        fails.extend(check_one(
            &name,
            &data(&format!("{dir}/{name}.{ext}")),
            want,
        ));
    }
    fails
}

/// Compares the analysis of one part file with its entry in `expected.json`.
pub fn check_one(name: &str, path: &str, want: &Value) -> Vec<String> {
    let b = machinability::reader::load(path).expect("load");
    check_brep(name, &b, want)
}

/// The settings that `expected.json` was written for: the six sides (`--directions 6`), so that
/// the side features of the parts are checked too. The default is top only (CamCraftLabs#261).
pub fn six_sides() -> Settings {
    Settings {
        directions: machinability::settings::six_axes(),
        ..Settings::default()
    }
}

/// Each point, normal and axis of the part through `f` (a rotation or a mirror); a mirror also
/// turns the triangles, so that their normals still point out.
pub fn transform(
    b: &machinability::brep::Brep,
    f: impl Fn(machinability::geom::V) -> machinability::geom::V,
    mirror: bool,
) -> machinability::brep::Brep {
    let mut out = b.clone();
    let o = f([0.0; 3]);
    let dir = |v: machinability::geom::V| {
        let p = f(v);
        [p[0] - o[0], p[1] - o[1], p[2] - o[2]]
    };
    for face in &mut out.faces {
        face.vertices = face.vertices.iter().map(|v| f(*v)).collect();
        face.normal = dir(face.normal);
        face.origin = face.origin.map(&f);
        face.axis = face.axis.map(dir);
        if mirror {
            for t in &mut face.triangles {
                t.swap(1, 2);
            }
        }
    }
    for e in &mut out.edges {
        (e.a, e.b, e.mid) = (f(e.a), f(e.b), f(e.mid));
        e.normals = e.normals.map(|n| n.map(dir));
    }
    out
}

/// Compares the analysis of an in-memory B-rep with its entry in `expected.json`.
pub fn check_brep(name: &str, b: &machinability::brep::Brep, want: &Value) -> Vec<String> {
    let a = machinability::analyze(name, b, &six_sides()).expect("analyze");
    let got = counts(&a);
    let rules = want["rules"].as_object().expect("rules");
    let mut ok = got.keys().all(|k| rules.contains_key(k));
    for (rule, n) in rules {
        ok &= got.get(rule).copied().unwrap_or(0) == n.as_u64().expect("count");
    }
    let mut fails: Vec<String> = Vec::new();
    if !ok {
        let seen: Vec<String> = a
            .report
            .findings
            .iter()
            .map(|f| format!("{} {} @ {:?}", f.rule_id, f.what, f.location.detail))
            .collect();
        fails.push(format!(
            "{name}: expected {rules:?}, got {got:?}\n{}",
            seen.join("\n")
        ));
    }
    if a.setups as u64 != want["setups"].as_u64().expect("setups") {
        fails.push(format!(
            "{name}: setups {} {:?}",
            a.setups, a.setup_directions
        ));
    }
    let (lo, hi) = (
        want["score"][0].as_f64().expect("lo"),
        want["score"][1].as_f64().expect("hi"),
    );
    if !(lo..=hi).contains(&a.score) {
        fails.push(format!("{name}: score {} not in {lo}..{hi}", a.score));
    }
    if let Some(groups) = want.get("groups").and_then(Value::as_object) {
        let mut got: BTreeMap<String, Vec<u64>> = BTreeMap::new();
        for g in &a.groups {
            got.entry(g.rule_id.clone())
                .or_default()
                .push(g.count as u64);
        }
        let want: BTreeMap<String, Vec<u64>> = groups
            .iter()
            .map(|(k, v)| {
                let n = v.as_array().expect("group counts");
                (k.clone(), n.iter().filter_map(Value::as_u64).collect())
            })
            .collect();
        if got != want {
            fails.push(format!("{name}: groups {got:?}, expected {want:?}"));
        }
    }
    for f in &a.report.findings {
        if let Err(e) = f.validate() {
            fails.push(format!("{name}: {e}"));
        }
    }
    if let Some(fixes) = want.get("fixes").and_then(Value::as_object) {
        for (rule, n) in fixes {
            let n = n.as_u64().expect("fix count") as usize;
            for f in a.report.findings.iter().filter(|f| &f.rule_id == rule) {
                if f.suggestions.len() != n {
                    let got: Vec<&str> = f.suggestions.iter().map(|g| g.fix.as_str()).collect();
                    fails.push(format!("{name}: {rule} offers {got:?}, expected {n} fixes"));
                }
            }
        }
    }
    if let Some(face) = want.get("undercut_face_normal") {
        let n: Vec<f64> = (0..3).map(|k| face[k].as_f64().unwrap_or(9.0)).collect();
        let found = a
            .marks
            .iter()
            .filter(|m| m.rule_id == "MACH-UNDERCUT")
            .flat_map(|m| m.faces.iter())
            .any(|id| {
                b.faces[*id]
                    .normal
                    .iter()
                    .zip(&n)
                    .all(|(x, y)| (x - y).abs() < 1e-6)
            });
        if !found {
            fails.push(format!(
                "{name}: no undercut finding on a face with normal {n:?}"
            ));
        }
    }
    fails
}
