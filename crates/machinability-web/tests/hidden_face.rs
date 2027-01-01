//! With an unread face the answer says nothing false about the good faces (CamCraftLabs#1630): one face
//! at a time is hidden in blocks with a slot and in the STEP files of the repository, and each finding
//! that stands is one of the good file too, word for word. What does not stand is said to be not judged.
//! Provenance: our own tests and test geometry.

#[allow(dead_code)] // the other test files use the rest
mod stepgen;

use machinability_web::analyze_json;
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use stepgen::damage::{Damage, damage, faces, one_line};
use stepgen::flats::{SLOT_FLOOR, SLOTTED, WALLS, slotted};

const RULE: &str = "MACH-FACE-UNREAD";
/// The rules about the size of the part, how it is held and how it is made: none stands without a face.
const OF_THE_PART: [&str; 12] = [
    "MACH-CLAMP",
    "MACH-FREEFORM-FINISH",
    "MACH-HOLD",
    "MACH-NEAR-TRAVEL",
    "MACH-SETUPS",
    "MACH-SHEET-BEND",
    "MACH-SHEET-HOLE",
    "MACH-SHEET-PART",
    "MACH-STOCK",
    "MACH-THIN-PART",
    "MACH-TRAVEL",
    "MACH-WASTE",
];
/// The parts whose good faces got something false in the reviews of #1647: each is always hidden through.
const REVIEWED: [&str; 6] = [
    "deep_groove.step",
    "deep_groove_edge.step",
    "deep_slot.step",
    "sheet_bracket.step",
    "small_features.step",
    "split_collar.step",
];
/// A number that no entity of the files has.
const NEW: usize = 9_000_001;

fn answer(text: &str) -> Value {
    serde_json::from_str(&analyze_json("part.step", text, "{}")).expect("json")
}

fn hidden(text: &str, face: usize) -> Value {
    answer(&damage(text, face, Damage::Offset, NEW))
}

/// The findings but those of [`RULE`], each with its faces.
fn findings(v: &Value) -> Vec<(&Value, &Value)> {
    let a = &v["analysis"];
    let all = a["report"]["findings"].as_array().expect("findings");
    let marks = a["marks"].as_array().expect("marks");
    let all = all.iter().zip(marks.iter().map(|m| &m["faces"]));
    all.filter(|(f, _)| f["rule_id"] != RULE).collect()
}

/// What the answer says about face `k`, which it could not read.
fn why(v: &Value) -> &str {
    let all = v["analysis"]["report"]["findings"].as_array();
    let own = all.expect("findings").iter().find(|f| f["rule_id"] == RULE);
    own.expect("own finding")["why"]["text"]
        .as_str()
        .expect("text")
}

#[derive(Default, Debug)]
struct Sum {
    rated: usize,
    refused: usize,
    /// Findings of the good files on other faces than the hidden one: those that stand, and the rest.
    stand: usize,
    held: usize,
}

/// Hides face `k` and compares: nothing false stands, and the count of what is held back.
fn compare(what: &str, text: &str, good: &Value, k: usize, sum: &mut Sum) {
    let v = hidden(text, k);
    let what = format!("{what}, face {k}");
    if v["error"].is_string() {
        sum.refused += 1;
        return;
    }
    sum.rated += 1;
    assert_eq!(v["analysis"]["unread"], serde_json::json!([k]), "{what}");
    let verdict = |v: &Value| {
        v["analysis"]["verdict"]
            .as_str()
            .expect("verdict")
            .to_string()
    };
    let said = verdict(&v);
    assert!(!said.contains("easy"), "{what}: {said}");
    let impossible = |v: &str| v.contains("impossible");
    assert!(!impossible(&said) || impossible(&verdict(good)), "{what}");
    let whole = findings(good);
    let stand = findings(&v);
    for f in &stand {
        let rule = f.0["rule_id"].as_str().expect("rule");
        assert!(!OF_THE_PART.contains(&rule), "{what}: {rule}");
        assert!(
            whole.contains(f),
            "{what}: {} {}",
            f.0["severity"],
            f.0["what"]
        );
    }
    let k = Value::from(k);
    let on_good = whole
        .iter()
        .filter(|f| !f.1.as_array().is_some_and(|x| x.contains(&k)));
    sum.stand += stand.len();
    sum.held += on_good.count() - stand.len();
}

/// Runs `work` for each item on all processors.
fn each<T: Sync>(items: &[T], work: impl Fn(&T) + Sync) {
    let next = AtomicUsize::new(0);
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
    std::thread::scope(|s| {
        for _ in 0..threads {
            s.spawn(|| {
                while let Some(x) = items.get(next.fetch_add(1, Ordering::Relaxed)) {
                    work(x);
                }
            });
        }
    });
}

#[test]
fn a_narrow_slot_with_an_unread_face_is_not_impossible() {
    let mut sum = Sum::default();
    for wide in [1.0, 3.0, 5.0, 12.0] {
        for deep in [2.0, 18.0] {
            let text = slotted(wide, deep);
            let good = answer(&text);
            assert_eq!(good["reader"]["faces"], SLOTTED);
            let size = good["analysis"]["volume"].as_f64().expect("volume");
            let want = 80.0 * 60.0 * 25.0 - wide * deep * 60.0;
            assert!((size - want).abs() < 1e-6 * want, "{size} {want}");
            for k in 0..SLOTTED {
                compare(&format!("slot {wide} x {deep}"), &text, &good, k, &mut sum);
            }
        }
    }
    assert_eq!((sum.rated, sum.refused), (8 * SLOTTED, 0));
}

/// The material is known without the face: what they say stands, as it is.
#[test]
fn what_the_settings_say_alone_still_stands() {
    let options = r#"{"material":"titanium-6al4v"}"#;
    let rated = |text: &str| -> Value {
        serde_json::from_str(&analyze_json("part.step", text, options)).expect("json")
    };
    let text = slotted(12.0, 2.0);
    let of_material = |v: &Value| -> Vec<Value> {
        let all = findings(v).into_iter().map(|(f, _)| f.clone());
        all.filter(|f| f["rule_id"] == "MACH-MATERIAL").collect()
    };
    let good = of_material(&rated(&text));
    assert_eq!(good.len(), 1, "{good:?}");
    for k in 0..SLOTTED {
        let v = rated(&damage(&text, k, Damage::Offset, NEW));
        assert_eq!(of_material(&v), good, "face {k}");
        assert_eq!(findings(&v).len(), 1, "face {k}");
    }
}

/// What is held back is not silent: the check and its faces are named, with the reason.
#[test]
fn what_is_not_judged_is_said_with_the_face_that_could_not_be_read() {
    for k in [WALLS[0], WALLS[1], SLOT_FLOOR] {
        let v = hidden(&slotted(3.0, 18.0), k);
        let said = why(&v);
        let reason = format!("because the program could not read these faces: {k}.");
        assert!(said.contains(&reason), "{k}: {said}");
        assert!(said.contains("could not be judged"), "{k}: {said}");
        assert!(said.contains("the tool cannot reach: "), "{k}: {said}");
    }
}

/// The parts below are held badly, wasteful, thin or sheet: the good files say so, and with a hidden face
/// it is only named as not judged.
#[test]
fn no_finding_about_the_whole_part_stands() {
    let mut seen = std::collections::BTreeSet::new();
    for part in [
        "l_bracket",
        "u_channel",
        "split_collar",
        "turned_pin",
        "thick_outline",
    ] {
        let dir = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/machinability/other-ways"
        );
        let text = std::fs::read_to_string(format!("{dir}/{part}.step")).expect(part);
        let good = answer(&text);
        let of_part = |v: &Value| -> Vec<String> {
            let all = findings(v).into_iter().map(|(f, _)| f["rule_id"].as_str());
            let all = all.map(|r| r.expect("rule").to_string());
            all.filter(|r| OF_THE_PART.contains(&r.as_str())).collect()
        };
        seen.extend(of_part(&good));
        for k in 0..faces(&text).len() {
            assert_eq!(of_part(&hidden(&text, k)), [""; 0], "{part}, face {k}");
        }
    }
    assert!(seen.len() >= 3, "{seen:?}");
}

/// The files of the repository, with their places in it.
fn files(dir: &Path, out: &mut Vec<PathBuf>) {
    let list = std::fs::read_dir(dir).expect("folder");
    for p in list.flatten().map(|e| e.path()) {
        let name = p.file_name().unwrap_or_default().to_string_lossy();
        if p.is_dir() && !name.starts_with('.') && name != "target" {
            files(&p, out);
        } else if name.ends_with(".step") {
            out.push(p);
        }
    }
}

/// Hides each face of each file under `folders` that has at most `most` faces, or is [`REVIEWED`].
fn sweep(folders: &[&str], most: usize) -> Sum {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut list = Vec::new();
    folders.iter().for_each(|f| files(&root.join(f), &mut list));
    let goods = Mutex::new(Vec::new());
    each(&list, |p| {
        let Ok(text) = std::fs::read_to_string(p) else {
            return;
        };
        let text = one_line(&text);
        let n = faces(&text).len();
        let name = p.file_name().unwrap_or_default().to_string_lossy();
        if n > most && !REVIEWED.contains(&name.as_ref()) {
            return;
        }
        let v = answer(&text);
        // A file whose faces are not all read is no good part (CamCraftLabs#1656).
        if v["error"].is_null() && v["reader"]["faces"] == n {
            goods
                .lock()
                .expect("list")
                .push((name.to_string(), text, v, n));
        }
    });
    let goods = goods.into_inner().expect("list");
    let jobs = goods.iter().flat_map(|g| (0..g.3).map(move |k| (g, k)));
    let jobs: Vec<_> = jobs.collect();
    let total = Mutex::new(Sum::default());
    each(&jobs, |((name, text, good, _), k)| {
        let mut one = Sum::default();
        compare(name, text, good, *k, &mut one);
        let mut all = total.lock().expect("sum");
        all.rated += one.rated;
        all.refused += one.refused;
        all.stand += one.stand;
        all.held += one.held;
    });
    let sum = total.into_inner().expect("sum");
    println!("{} files, {sum:?}", goods.len());
    sum
}

/// The parts of the reviews of #1647, and the small ones beside them.
#[test]
fn a_hidden_face_in_our_own_parts_makes_nothing_false() {
    let sum = sweep(&["data/machinability"], 12);
    assert!(sum.rated > 500 && sum.stand > 0, "{sum:?}");
}

/// All files of the repository: `cargo test --release -p machinability-web --test hidden_face -- --ignored`.
#[test]
#[ignore = "takes minutes; the test above has the small parts"]
fn a_hidden_face_in_any_file_of_the_repository_makes_nothing_false() {
    let sum = sweep(&["crates", "data", "harness"], usize::MAX);
    assert!(sum.rated > 5000, "{sum:?}");
}
