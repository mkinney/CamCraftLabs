//! The examples of the Machinability repository (CamCraftLabs#1643) stay true: each part is rated,
//! and the score, the verdict, the setups and the findings are the ones that the page tells
//! (`release/solidcraft-machinability/repo/examples/README.md`). The part is SolidCraft's STEP file in
//! `release/solidcraft-machinability/repo/examples/`. A part on AWAITING_OUTPUT has none yet: the
//! shape of its command script stands in (`script_shape`).
//! Provenance: our own tests on our own parts; the volumes are worked out by hand.

#[allow(dead_code)]
mod script_shape;
#[allow(dead_code)]
mod stepgen;

use machinability::holefix::{self, Action};
use machinability::settings::{six_axes, top_only};
use machinability::{Analysis, Settings, analyze, slotfix};
use script_shape::Shape;
use std::collections::BTreeMap;
use std::f64::consts::PI;
use std::path::PathBuf;

/// The scripts whose SolidCraft files are not in the examples folder: the page does not show the part
/// yet, and the release check refuses a file that the page does not link. A part leaves this list in
/// the change that adds its files.
const AWAITING_OUTPUT: [&str; 1] = ["8-on-its-side"];

/// Designs that the page does not show yet: rotating a part waits for CamCraftLabs#1642.
const NOT_ON_THE_PAGE: [&str; 1] = ["8-on-its-side"];

/// Parts that the page rates with the tool from six sides, as its text says.
const SIX_SIDES: [&str; 2] = ["6-two-setups", "6-two-setups-after"];

fn root(rel: &str) -> PathBuf {
    PathBuf::from(format!("{}/../../{rel}", env!("CARGO_MANIFEST_DIR")))
}

fn read(path: PathBuf) -> String {
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn script(name: &str) -> String {
    read(root(&format!(
        "tools/solidcraft-parts/plugin-examples/{name}.json"
    )))
}

fn page() -> String {
    read(root(
        "release/solidcraft-machinability/repo/examples/README.md",
    ))
}

fn made(name: &str, ext: &str) -> PathBuf {
    root(&format!(
        "release/solidcraft-machinability/repo/examples/{name}.{ext}"
    ))
}

/// The names of the command scripts, sorted.
fn names() -> Vec<String> {
    let dir = root("tools/solidcraft-parts/plugin-examples");
    let mut out: Vec<String> = std::fs::read_dir(dir)
        .expect("the examples")
        .map(|e| {
            e.expect("an entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .filter_map(|n| n.strip_suffix(".json").map(str::to_string))
        .collect();
    out.sort();
    out
}

/// SolidCraft's STEP file, or the stand-in of a part that has none yet.
fn step(name: &str) -> String {
    if AWAITING_OUTPUT.contains(&name) {
        let shape = Shape::from_script(&script(name)).unwrap_or_else(|e| panic!("{name}: {e}"));
        return shape.step();
    }
    read(made(name, "step"))
}

fn rate(name: &str, six: bool) -> Analysis {
    let brep = machinability_web::step::read(&step(name)).unwrap_or_else(|e| panic!("{name}: {e}"));
    let s = Settings {
        directions: if six { six_axes() } else { top_only() },
        ..Settings::default()
    };
    analyze(name, &brep, &s).unwrap_or_else(|e| panic!("{name}: {e}"))
}

/// The line of the page for a rating.
fn line(name: &str, a: &Analysis) -> String {
    let mut by: BTreeMap<&str, usize> = BTreeMap::new();
    for f in &a.report.findings {
        *by.entry(&f.rule_id).or_default() += 1;
    }
    let found: Vec<String> = by.iter().map(|(rule, n)| format!("{n} x {rule}")).collect();
    let (when, found) = (
        if name.ends_with("-after") {
            "After the change"
        } else {
            "As drawn"
        },
        if found.is_empty() {
            "nothing".into()
        } else {
            found.join(", ")
        },
    );
    let score = (a.score * 10.0).round() / 10.0;
    format!(
        "- {when}: score {score}, {}, {}. Found: {found}.",
        a.verdict, a.setups_text
    )
}

#[test]
fn the_page_tells_the_rating_of_each_part() {
    let page = page();
    let mut fails = Vec::new();
    for name in names() {
        if NOT_ON_THE_PAGE.contains(&name.as_str()) {
            continue;
        }
        let first = name.strip_suffix("-after").unwrap_or(&name);
        let section = page
            .split("\n## ")
            .find(|s| s.contains(&format!("({first}.step)")))
            .unwrap_or_else(|| panic!("{name}: no section on the page"));
        for ext in ["sc", "step", "png"] {
            if !section.contains(&format!("({name}.{ext})")) {
                fails.push(format!("{name}: the page does not link {name}.{ext}"));
            }
        }
        let want = line(&name, &rate(&name, SIX_SIDES.contains(&name.as_str())));
        if !section.lines().any(|l| l == want) {
            fails.push(format!("{name}: the rating is now\n  {want}"));
        }
    }
    assert!(fails.is_empty(), "{}", fails.join("\n"));
}

/// The sizes that **Fix this** gives are the ones that the texts name: the radius of the corners and the
/// width of the slot.
#[test]
fn the_fixes_give_the_sizes_that_the_page_says() {
    let page = page();
    let s = Settings::default();
    let radius = format!("with R{:.1},", machinability::fix::default_radius(&s));
    assert!(page.contains(&radius), "the page does not say {radius:?}");

    let name = "3-deep-slot";
    let a = rate(name, false);
    let brep = machinability_web::step::read(&step(name)).expect("read above");
    let row = a
        .report
        .findings
        .iter()
        .position(|f| f.rule_id == "MACH-DEEP-NARROW")
        .expect("the finding of the slot");
    let mesh = machinability::geom::Mesh::from_brep(&brep);
    let edit = holefix::plan(&brep, &a, &mesh, row + 1, Action::Widen, &s).expect("a wider slot");
    let back = edit.commands[0]["params"]["distance"].as_f64().expect("mm");
    let width = 6.0 - 2.0 * back;
    let cutter = slotfix::cutters()
        .into_iter()
        .find(|c| (c.d - width).abs() < 0.001)
        .expect("a common end mill");
    let inch = cutter.name.trim_end_matches(" in");
    let says = format!("makes it {width:.2} wide, for a {inch} inch end mill");
    assert!(page.contains(&says), "the page does not say {says:?}");
}

/// The sizes that the texts name are the ones that the rating measures.
#[test]
fn the_findings_measure_what_the_page_says() {
    let measured = |name: &str, rule: &str| {
        let a = rate(name, false);
        let f = a.report.findings.iter().find(|f| f.rule_id == rule);
        f.and_then(|f| f.why.measured.clone()).unwrap_or_default()
    };
    for (name, rule, want) in [
        ("3-deep-slot", "MACH-DEEP-NARROW", "depth 5.0 x width"),
        ("4-thin-wall", "MACH-HOLE-EDGE", "web 0.80 mm"),
        ("5-holes", "MACH-HOLE-DEEP", "depth 5.0 x diameter"),
        ("5-holes", "MACH-HOLE-SIZE", "D13.20 mm"),
        ("7-turned-bushing", "MACH-HOLE-DEEP", "depth 4.5 x diameter"),
    ] {
        assert_eq!(measured(name, rule), want, "{name}");
    }
    let threads = serde_json::to_string(&rate("5-holes", false)).expect("json");
    assert!(threads.contains("looks like a tap drill for M8 x 1.25 (1 hole)"));
    for name in ["7-turned-bushing", "7-turned-bushing-after"] {
        let ways = rate(name, false).other_ways;
        let ways = serde_json::to_string(&ways).expect("json");
        let bar = "Turn it on a lathe from a round bar at least 50.0 mm thick and 45.0 mm long.";
        assert!(ways.contains(bar), "{name}: {ways}");
    }
}

/// The page's answer for the other sides has the score and the verdict with them (CamCraftLabs#1644). By hand: a
/// pocket in the top and one in the bottom are two setups; the two faces of the lower pocket out of reach cost
/// 25 and 5 % of it or more, so the score is under 75 and at most the cap of 69.
#[test]
fn the_other_sides_give_the_score_and_the_verdict() {
    let text = step("6-two-setups");
    let said = machinability_web::report::rotate_json("plate", &text, "{}");
    let said: serde_json::Value = serde_json::from_str(&said).expect("json");
    let want = "costly, but possible; 2 setups: top, bottom; 1 or 2 with 4 or 5 axes";
    assert_eq!(said["part"]["verdict"], want);
    let score = said["part"]["score"].as_f64().expect("score");
    assert!(score > 39.0 && score <= 69.0, "{score}");
}

/// The plate on its side cannot be made from the top and has no problem with a side up.
#[test]
fn the_part_on_its_side_only_needs_to_be_rotated() {
    let top = rate("8-on-its-side", false);
    assert_eq!(
        (top.score, top.verdict.as_str()),
        (
            39.0,
            "not known whether it can be made; still open: Face that the tool cannot reach"
        )
    );
    let six = rate("8-on-its-side", true);
    assert_eq!(
        (six.score, six.setups_text.as_str()),
        (100.0, "1 setup: back")
    );
}

/// The volumes by hand, in mm3: a rounded corner takes (1 - PI / 4) r^2 of the area.
#[test]
fn the_shapes_have_the_volumes_worked_out_by_hand() {
    let plate = |x: f64, y: f64, r: f64| x * y - (4.0 - PI) * r * r;
    let disc = |d: f64| PI * d * d / 4.0;
    let tray = plate(80.0, 60.0, 6.0) * 16.0 - 4.0 * disc(5.5) * 16.0;
    let guide = plate(80.0, 40.0, 5.0) * 40.0;
    let slot = |w: f64| plate(50.0, w, w / 2.0) * 30.0;
    let bar = (plate(70.0, 30.0, 5.0) - 2.0 * disc(8.0)) * 15.0;
    let four = |d: [f64; 4]| (plate(100.0, 40.0, 6.0) - d.map(disc).iter().sum::<f64>()) * 20.0;
    let housing = plate(80.0, 50.0, 6.0) * 24.0 - 2.0 * plate(26.0, 28.0, 5.0) * 8.0;
    let bush = |d: f64| disc(50.0) * 8.0 + disc(30.0) * 37.0 - disc(d) * 45.0;
    for (name, hand) in [
        (
            "1-good-bracket",
            (plate(90.0, 60.0, 8.0) - plate(40.0, 24.0, 6.0) - 4.0 * disc(6.5)) * 12.0,
        ),
        ("2-sharp-pocket", tray - 44.0 * 28.0 * 8.0),
        ("2-sharp-pocket-after", tray - plate(44.0, 28.0, 3.9) * 8.0),
        ("3-deep-slot", guide - slot(6.0)),
        ("3-deep-slot-after", guide - slot(8.0)),
        ("4-thin-wall", bar),
        ("4-thin-wall-after", bar),
        ("5-holes", four([8.0, 13.2, 4.0, 6.8])),
        ("5-holes-after", four([8.0, 13.0, 8.0, 6.8])),
        ("6-two-setups", housing),
        ("6-two-setups-after", housing),
        (
            "8-on-its-side",
            (plate(80.0, 50.0, 6.0) - 4.0 * disc(6.5)) * 14.0 - plate(40.0, 22.0, 5.0) * 6.0,
        ),
        ("7-turned-bushing", bush(10.0)),
        ("7-turned-bushing-after", bush(16.0)),
    ] {
        // Measured on a mesh within 0.001 mm of the round faces.
        let v = machinability_web::step::read_within(&step(name), 0.001);
        let v = v.unwrap_or_else(|e| panic!("{name}: {e}")).volume;
        assert!((v / hand - 1.0).abs() < 0.0005, "{name}: {v} for {hand}");
    }
}

#[test]
fn a_part_has_its_files_or_waits_for_them() {
    let names = names();
    for name in AWAITING_OUTPUT {
        assert!(names.iter().any(|n| n == name), "{name} is no script");
    }
    for name in &names {
        let waits = AWAITING_OUTPUT.contains(&name.as_str());
        for ext in ["sc", "step"] {
            let there = made(name, ext).is_file();
            assert!(
                there || waits,
                "{name}.{ext} is missing: run make.sh {name}"
            );
            assert!(
                !there || !waits,
                "{name}.{ext} exists: take it off AWAITING_OUTPUT"
            );
        }
    }
}

/// The stand-in never guesses: a command it does not know is an error.
#[test]
fn a_script_with_another_command_is_refused() {
    let script = r#"{"commands": [{"command": "solid.loft", "params": {}}]}"#;
    let error = Shape::from_script(script).err().unwrap_or_default();
    assert!(error.contains("solid.loft"), "{error}");
}

/// Writes the rater's own drawings of the examples to `target/plugin-examples/`, for a look at the
/// shapes without SolidCraft: `cargo test -p machinability-web --test plugin_examples -- --ignored`.
#[test]
#[ignore = "writes files, only on request"]
fn draw_the_examples() {
    use machinability::render::{View, svg};
    let out = root("target/plugin-examples");
    std::fs::create_dir_all(&out).expect("the folder");
    for name in names() {
        let a = rate(&name, SIX_SIDES.contains(&name.as_str()));
        let brep = machinability_web::step::read(&step(&name)).expect("read above");
        let view = View::parse("iso").expect("a view");
        std::fs::write(out.join(format!("{name}.svg")), svg(&brep, &a, view)).expect("written");
    }
}
