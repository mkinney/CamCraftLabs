//! Rounds along curved edges, read from STEP (CamCraftLabs#1638): the finding tells the radius of
//! the file, whatever the mesh, and a round that the tool reaches is no undercut. A real undercut of
//! a round stays one, also a small one. Each part is worked out by hand in its test.

#[allow(dead_code)] // the other test files use the rest
mod stepgen;
#[path = "../../moldability-web/tests/turned/mod.rs"]
mod turned;

use machinability::settings::parse_directions;
use machinability::{Settings, analyze};
use machinability_web::step;
use stepgen::post::post;
use turned::turned;

/// The mesh of the web page and the plugin, and finer ones.
const MESHES: [f64; 3] = [0.1, 0.03, 0.01];

/// The findings of `rule`: the severity, the words and the measure.
fn found(text: &str, mesh: f64, s: &Settings, rule: &str) -> Vec<(String, String)> {
    let b = step::read_within(text, mesh).expect("read");
    let a = analyze("part", &b, s).expect("analyze");
    let of = a.report.findings.iter().filter(|f| f.rule_id == rule);
    of.map(|f| (format!("{:?}", f.severity), f.what.clone()))
        .collect()
}

/// The share of a face that is unreachable, in the words of an undercut.
fn percent(what: &str) -> f64 {
    let word = what.split_whitespace().find_map(|w| w.strip_suffix('%'));
    word.expect("a percentage").parse().expect("a number")
}

/// A post of diameter `d`, 20 mm high, its top edge rounded by `r`, in two halves.
fn halves(d: f64, r: f64) -> String {
    turned(&[
        ([0.0, 0.0], 0.0),
        ([d / 2.0, 0.0], 0.0),
        ([d / 2.0, 20.0], r),
        ([0.0, 20.0], 0.0),
    ])
}

#[test]
fn a_post_is_told_the_radius_of_the_file_and_is_no_undercut() {
    let s = Settings::default();
    // 3.175 mm is 1/8 in, a stock size. The others lie beside a stock size (6.35 and 0.794 mm) by
    // 1 to 2 %, which an estimate cannot tell from it, or on one, or on none.
    for (r, told, stock) in [
        (3.175, "R3.18 mm (1/8 in)", true),
        (3.2, "R3.20 mm round", false),
        (3.15, "R3.15 mm round", false),
        (2.54, "R2.54 mm round", false),
        (1.5875, "R1.59 mm (1/16 in)", true),
        (0.79375, "R0.79 mm (1/32 in)", true),
        (0.5, "R0.50 mm round", false),
    ] {
        for d in [14.0, 20.0, 30.0, 40.0, 90.0] {
            for (text, faces) in [(post(d, 20.0, r), "one"), (halves(d, r), "two")] {
                for mesh in MESHES {
                    let what = format!("D{d} R{r} in {faces}, mesh {mesh}");
                    let got = found(&text, mesh, &s, "MACH-EDGE-ROUND");
                    assert_eq!(got.len(), 1, "{what}: {got:?}");
                    assert!(got[0].1.contains(told), "{what}: {got:?}");
                    let grade = if stock { "Note" } else { "Costly" };
                    assert_eq!(got[0].0, grade, "{what}: {got:?}");
                    let under = found(&text, mesh, &s, "MACH-UNDERCUT");
                    assert!(under.is_empty(), "{what}: {under:?}");
                }
            }
        }
    }
}

/// A plate of radius 30, 10 mm high, with a bore of radius `bore` whose top edge is rounded by `r`
/// and whose foot, a floor 2 mm up, by `foot`.
fn cup(bore: f64, r: f64, foot: f64) -> String {
    turned(&[
        ([0.0, 0.0], 0.0),
        ([30.0, 0.0], 0.0),
        ([30.0, 10.0], 0.0),
        ([bore, 10.0], r),
        ([bore, 2.0], foot),
        ([0.0, 2.0], 0.0),
    ])
}

#[test]
fn the_rounded_edge_of_a_bore_is_told_and_its_foot_is_no_outside_round() {
    let s = Settings::default();
    // The edge of a bore bends out across the round and in along it, more so in a small bore.
    for bore in [4.0, 10.0, 20.0] {
        for mesh in MESHES {
            let text = cup(bore, 3.175, 1.0);
            let what = format!("bore R{bore}, mesh {mesh}");
            let got = found(&text, mesh, &s, "MACH-EDGE-ROUND");
            assert_eq!(got.len(), 1, "{what}: {got:?}");
            assert!(got[0].1.contains("R3.18 mm (1/8 in)"), "{what}: {got:?}");
            let under = found(&text, mesh, &s, "MACH-UNDERCUT");
            assert!(under.is_empty(), "{what}: {under:?}");
        }
    }
}

#[test]
fn a_round_that_turns_under_itself_stays_an_undercut() {
    // A disc of radius 20 on a foot of radius 12, the top and the bottom edge of the disc rounded
    // by 3. From the top the tool reaches the upper round and none of the lower one.
    let disc = turned(&[
        ([0.0, 0.0], 0.0),
        ([12.0, 0.0], 0.0),
        ([12.0, 6.0], 0.0),
        ([20.0, 6.0], 3.0),
        ([20.0, 16.0], 3.0),
        ([0.0, 16.0], 0.0),
    ]);
    let s = Settings::default();
    for mesh in MESHES {
        let under = found(&disc, mesh, &s, "MACH-UNDERCUT");
        let tori: Vec<f64> = under
            .iter()
            .filter(|u| u.1.contains("torus"))
            .map(|u| percent(&u.1))
            .collect();
        assert_eq!(tori.len(), 2, "mesh {mesh}: {under:?}");
        assert!(tori.iter().all(|p| *p >= 95.0), "mesh {mesh}: {under:?}");
        // The upper round is told, and only that one.
        let round = found(&disc, mesh, &s, "MACH-EDGE-ROUND");
        assert_eq!(round.len(), 1, "mesh {mesh}: {round:?}");
        assert!(round[0].1.contains("R3.00 mm"), "mesh {mesh}: {round:?}");
        // With a second setup from the bottom nothing is left over.
        let both = Settings {
            directions: parse_directions("+z,-z").expect("directions"),
            ..Settings::default()
        };
        let under = found(&disc, mesh, &both, "MACH-UNDERCUT");
        assert!(under.is_empty(), "mesh {mesh}: {under:?}");
    }
}

#[test]
fn a_round_under_a_small_lip_stays_an_undercut() {
    // A plate of radius 20 with a groove round it: over the round at the lower edge of the groove
    // (R1 from radius 20 to 19) stands the upper wall of the groove, `lip` mm further out. So a lip
    // of 0 hides all of the round, one of 0.5 mm set back shows the outer part of it: the share of
    // the arc that lies further in than the lip, which is acos(0.5) of 90 degrees, 60 of 90.
    let plate = |back: f64| {
        turned(&[
            ([0.0, 0.0], 0.0),
            ([20.0, 0.0], 0.0),
            ([20.0, 6.0], 1.0),
            ([10.0, 6.0], 0.0),
            ([10.0, 10.0], 0.0),
            ([20.0 - back, 10.0], 0.0),
            ([20.0 - back, 16.0], 0.0),
            ([0.0, 16.0], 0.0),
        ])
    };
    let s = Settings::default();
    for (back, least, most) in [(0.0, 98.0, 100.0), (0.1, 60.0, 80.0), (0.5, 28.0, 40.0)] {
        for mesh in MESHES {
            let under = found(&plate(back), mesh, &s, "MACH-UNDERCUT");
            let tori: Vec<f64> = under
                .iter()
                .filter(|u| u.1.contains("torus"))
                .map(|u| percent(&u.1))
                .collect();
            let what = format!("{back} mm back, mesh {mesh}: {under:?}");
            assert_eq!(tori.len(), 2, "{what}");
            assert!(tori.iter().all(|p| (least..=most).contains(p)), "{what}");
        }
    }
}
