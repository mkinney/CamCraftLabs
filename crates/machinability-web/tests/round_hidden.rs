//! A round that something covers is out of reach (CamCraftLabs#1638): a ray never runs on through
//! solid material, wherever it came into it. What a tool sees of each part is worked out by hand,
//! from straight above or straight from the side.

#[allow(dead_code)] // the sweep uses the rest
mod round_parts;
#[allow(dead_code)] // the sweep uses the rest
mod round_truth;
#[allow(dead_code)] // the other test files use the rest
mod stepgen;
#[allow(dead_code)] // the part of one solid is for the other test files
#[path = "../../moldability-web/tests/turned/mod.rs"]
mod turned;

use machinability::{analyze, brep::Brep};
use round_parts::{Part, capped_post, lipped_bore, ring_dovetail, ring_slot, settings, text};

const MESHES: [f64; 2] = [0.1, 0.01];

fn read(part: &Part, mesh: f64) -> Brep {
    machinability_web::step::read_within(&text(part), mesh).expect("read")
}

/// The words of the findings of `rule`.
fn found(b: &Brep, directions: &str, rule: &str) -> Vec<String> {
    let a = analyze("part", b, &settings(directions)).expect("analyze");
    let of = a.report.findings.iter().filter(|f| f.rule_id == rule);
    of.map(|f| f.what.clone()).collect()
}

/// How many torus faces are out of reach from the top by 98 % or more, and the words.
fn hidden(b: &Brep) -> (usize, Vec<String>) {
    let mut under = found(b, "top", "MACH-UNDERCUT");
    under.retain(|w| w.contains("torus"));
    let share = |w: &&String| {
        let word = w.split_whitespace().find_map(|w| w.strip_suffix('%'));
        let share: f64 = word.expect("a percentage").parse().expect("a number");
        share >= 98.0
    };
    (under.iter().filter(share).count(), under)
}

/// `faces` torus faces of each part are wholly out of reach.
fn all_hidden(parts: &[Part], faces: usize) {
    for part in parts {
        for mesh in MESHES {
            let (count, words) = hidden(&read(part, mesh));
            assert_eq!(count, faces, "{}, mesh {mesh}: {words:?}", part.name);
        }
    }
}

#[test]
fn a_foot_round_under_the_lips_of_a_ring_slot_is_hidden() {
    // The lips stand 1 or 3 mm over a round of 0.3 mm: none of it is seen. Two rounds, each in two
    // halves. The thin lip is no thicker than the chords of the coarse mesh are deep.
    all_hidden(
        &[
            ring_slot(12.0, 2.0, 1.0, 0.3, 0.0),
            ring_slot(25.0, 2.0, 3.0, 0.3, 0.0),
            ring_slot(25.0, 0.05, 3.0, 0.3, 0.0),
        ],
        4,
    );
}

#[test]
fn a_foot_round_under_a_lip_with_a_rounded_edge_is_hidden() {
    // A ray in the lip comes out through a round. The rounds of the mouth themselves are open.
    all_hidden(&[ring_slot(25.0, 3.5, 3.0, 0.3, 3.3)], 4);
    all_hidden(&[lipped_bore(16.0, 2.0, 1.0, 0.1, 1.5)], 2);
}

#[test]
fn a_foot_round_under_the_lip_of_a_bore_is_hidden() {
    all_hidden(
        &[
            lipped_bore(15.0, 2.0, 1.0, 0.1, 0.0),
            lipped_bore(16.0, 1.0, 1.0, 0.1, 0.0),
            lipped_bore(16.0, 0.05, 1.0, 0.3, 0.0),
        ],
        2,
    );
}

#[test]
fn a_round_post_in_a_cap_is_hidden_and_its_edge_is_not_told() {
    // Two solids that touch, so that the ray starts in the cap; in the last part they do not. The
    // ray comes out of the cap through its flat top or through its rounded edge.
    for part in [
        capped_post(30.0, 3.175, 0.0, 5.0, 0.0),
        capped_post(30.0, 3.175, 0.0, 0.05, 0.0),
        capped_post(30.0, 3.175, 0.0, 5.0, 4.0),
        capped_post(30.0, 3.175, 0.5, 5.0, 4.0),
    ] {
        // The round of the post, and the inside round of the cap, which faces down.
        let told = usize::from(part.name.ends_with("edge R4"));
        for mesh in MESHES {
            let rounds = found(&read(&part, mesh), "top", "MACH-EDGE-ROUND");
            assert_eq!(rounds.len(), told, "{}: {rounds:?}", part.name);
        }
        all_hidden(&[part], 4);
    }
}

/// The part has no setups finding with the six sides: one setup does.
fn one_setup(parts: &[Part]) {
    for part in parts {
        for mesh in MESHES {
            let setups = found(&read(part, mesh), "6", "MACH-SETUPS");
            assert!(setups.is_empty(), "{}, mesh {mesh}: {setups:?}", part.name);
        }
    }
}

#[test]
fn a_ring_slot_in_the_top_needs_no_side() {
    // From the side and from below the groove lies wholly in the plate: no such setup reaches it.
    one_setup(&[
        ring_slot(20.0, 2.0, 3.0, 0.3, 0.0),
        ring_slot(20.0, 2.0, 1.0, 0.3, 1.5),
    ]);
}

#[test]
fn a_ring_dovetail_in_the_top_needs_no_side_and_no_bottom() {
    one_setup(&[ring_dovetail(2.0, 0.5, 0.0), ring_dovetail(4.0, 0.5, 1.0)]);
}

#[test]
fn a_round_under_an_open_skin_or_beside_loose_faces_stays_hidden() {
    let part = ring_slot(25.0, 2.0, 3.0, 0.3, 0.0);
    // The flat undersides of the lips are missing: a ray goes into the lip through no face at all.
    let mut open = read(&part, 0.1);
    let under = |f: &machinability::brep::Face| {
        f.kind == "plane" && f.vertices.iter().all(|v| (v[2] - 10.0).abs() < 1e-9)
    };
    let gone: Vec<usize> = (0..open.faces.len())
        .filter(|f| under(&open.faces[*f]))
        .collect();
    assert_eq!(gone.len(), 4);
    for f in gone {
        open.faces[f].triangles.clear();
    }
    // No edge joins two faces, as when each face of the file has edges of its own.
    let mut loose = read(&part, 0.1);
    loose.edges.clear();
    for (what, b) in [("open", open), ("loose", loose)] {
        let (count, words) = hidden(&b);
        assert_eq!(count, 4, "{what}: {words:?}");
    }
}
