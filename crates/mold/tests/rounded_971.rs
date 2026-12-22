//! CamCraftLabs#971: the default parting plane of a rounded lower edge, and the parting-plane
//! undercut fixes, on the test parts of data/mold/test-parts.
//!
//! The parts are our own: `rounded_box`, `rounded_box_hole`, `cup966` and `tray971_low` are built
//! by the SolidCraft command scripts of the same name in tools/mold-parts (`solidcraft-cli run
//! tools/mold-parts/<name>.json --out <name>.step`, then the STEP reader into `<name>.brep.json`);
//! `cup966` is the synthetic fluted cup of CamCraftLabs#966. The `keychain` part is the public
//! model of the issue's second case, "Vanagon Keychain2 v2"
//! (https://raw.githubusercontent.com/mkinney/solidcraft-mold/ec544824290ffd13d04383f96916237e9fee2709/examples/keychain/keychain-mold.step),
//! read as its brep.json; its STEP is not stored here (it is too large). The flat-bottom part of
//! the last test is the existing `clean` part of data/mold/parts.
//!
//! Provenance: our own geometry and our own reader; no CAM output.

mod common;

use common::data;
use findings::{Finding, Severity};
use std::process::Command;

fn check_with(name: &str, pull: [f64; 3], parting: Option<f64>) -> mold::Check {
    let path = data(&format!("test-parts/{name}.brep.json"));
    let s = mold::Settings {
        pull,
        parting,
        material: "pp".to_string(),
        ..mold::Settings::default()
    };
    mold::check_file(&path, &s).expect("check")
}

fn of<'a>(c: &'a mold::Check, rule: &str) -> Vec<&'a Finding> {
    c.report
        .findings
        .iter()
        .filter(|f| f.rule_id == rule)
        .collect()
}

/// The issue's second case: a flat keychain with raised letters, really molded on a hand press.
/// At the parting plane the owner named (0, along +Y, the top of the plate) the letters narrow the
/// right way and nothing holds the part: no undercut, strippable or otherwise, and no score-killing
/// "will fail".
#[test]
fn the_keychain_has_no_undercut_at_the_parting_plane() {
    let c = check_with("keychain", [0.0, 1.0, 0.0], Some(0.0));
    assert!(
        of(&c, "MOLD-UNDERCUT").is_empty(),
        "the keychain has an undercut at parting 0"
    );
    assert!(of(&c, "MOLD-STRIP").is_empty());
    assert!(of(&c, "MOLD-SIDE-ACTION").is_empty());
    // Faces F7 and F23 lie flush with the plane and face the upper half: no draft to add.
    for f in of(&c, "MOLD-DRAFT") {
        let text = serde_json::to_string(f).expect("json");
        assert!(
            !text.contains("-90.00"),
            "a flush face has no draft: {text}"
        );
    }
}

/// A box whose four lower edges are rounded R2: the only thing under the first vertical wall is
/// the rounding, so the default parting plane goes to the top of the rounding (z = 2) and the box
/// molds normally above it — no undercut.
#[test]
fn a_rounded_lower_edge_raises_the_default_parting_to_its_top() {
    let c = check_with("rounded_box", [0.0, 0.0, 1.0], None);
    let r = c
        .parting_raised
        .clone()
        .expect("the default parting was raised");
    assert!((r.from).abs() < 1e-6, "raised from the part's lowest point");
    assert!(
        (r.to - 2.0).abs() < 1e-6,
        "the plane goes to the top of the R2 rounding"
    );
    assert_eq!(r.faces.len(), 4, "the four rounding faces");
    assert!(of(&c, "MOLD-UNDERCUT").is_empty());
}

/// The same box with a D8 hole along Y through its side walls: the raise still happens (the hole
/// is above the first vertical wall), and the hole — a real undercut — is still found.
#[test]
fn the_side_hole_is_still_found_under_the_raised_parting() {
    let c = check_with("rounded_box_hole", [0.0, 0.0, 1.0], None);
    assert!(c.parting_raised.is_some());
    assert!(
        !of(&c, "MOLD-UNDERCUT").is_empty(),
        "the side hole is still an undercut"
    );
}

/// `mold check` of a test part at its default parting plane, in one output format.
fn cli(name: &str, format: &str) -> String {
    let path = data(&format!("test-parts/{name}.brep.json"));
    let o = Command::new(env!("CARGO_BIN_EXE_mold"))
        .args(["check", &path, "--material", "pp", "--format", format])
        .output()
        .expect("run mold");
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    String::from_utf8(o.stdout).expect("utf-8")
}

/// The note says where the plane went and why. It does not promise a part that molds normally:
/// here the side hole above the rounding will fail.
#[test]
fn the_note_promises_nothing_above_the_rounding() {
    for format in ["text", "markdown", "report"] {
        let text = cli("rounded_box_hole", format);
        assert!(text.contains("MOLD-UNDERCUT"), "{format}: {text}");
        assert!(!text.contains("normally"), "{format}: {text}");
    }
}

/// The shop report shows the raised height, so it says why the plane is not at the lowest point.
#[test]
fn the_shop_report_says_why_the_plane_was_raised() {
    let text = cli("rounded_box", "report");
    assert!(text.contains("| Parting plane | 2.00 mm |"), "{text}");
    let why = text
        .lines()
        .find(|l| l.starts_with("| Why this parting plane |"))
        .unwrap_or_else(|| panic!("no reason: {text}"));
    assert!(
        why.contains("raised from the part's lowest point at 0.00 mm")
            && why.contains("edge rounding or chamfer"),
        "{why}"
    );
    // A plane that was not raised needs no reason.
    let text = cli("tray971_low", "report");
    assert!(!text.contains("Why this parting plane"), "{text}");
}

/// The synthetic fluted cup of CamCraftLabs#966: its lower edge is rounded R1, so the default
/// parting plane goes to the top of that rounding (z = 1) and the cup gets no false undercut.
#[test]
fn the_cup_of_966_raises_to_the_top_of_its_rounding() {
    let c = check_with("cup966", [0.0, 0.0, 1.0], None);
    let r = c
        .parting_raised
        .clone()
        .expect("the default parting was raised");
    assert!(
        (r.to - 1.0).abs() < 1e-6,
        "the plane goes to the top of the R1 rounding"
    );
    assert!(of(&c, "MOLD-UNDERCUT").is_empty());
}

/// A flat-bottomed part with a sharp edge keeps today's default: the plane stands at the part's
/// lowest point, and no raise is reported.
#[test]
fn a_flat_bottom_with_a_sharp_edge_keeps_the_default_parting() {
    let path = data("parts/clean.brep.json");
    let s = mold::Settings {
        material: "pp".to_string(),
        ..mold::Settings::default()
    };
    let c = mold::check_file(&path, &s).expect("check");
    assert!(c.parting_raised.is_none());
    let text = std::fs::read_to_string(&path).expect("read");
    let brep = machinability::brep::Brep::from_json(&text).expect("brep");
    let low = brep
        .faces
        .iter()
        .flat_map(|f| f.vertices.iter())
        .map(|v| machinability::geom::dot(*v, [0.0, 0.0, 1.0]))
        .fold(f64::MAX, f64::min);
    assert!(
        (c.parting - low).abs() < 1e-6,
        "the plane stands at the part's lowest point"
    );
}

/// The 0.00 mm wall of the issue's "check at the same time": a tray whose D8 side hole is low
/// enough to cut into the R2 bottom rounding, so the wall between the hole and the rounding tapers
/// to zero. The check reports that wall as a will-fail thin wall — a real knife edge, not a measure
/// taken at an edge (a clean rim, or one merely tangent to the rounding, measures the wall true).
#[test]
fn a_hole_broken_into_the_rounding_reads_a_real_knife_edge() {
    let c = check_with("tray971_low", [0.0, 0.0, 1.0], None);
    assert!(
        c.parting_raised.is_none(),
        "the hole breaks the bottom, so the default parting stands"
    );
    assert!(
        of(&c, "MOLD-WALL")
            .iter()
            .any(|f| f.severity == Severity::WillFail),
        "the knife edge is reported as a will-fail thin wall"
    );
}
