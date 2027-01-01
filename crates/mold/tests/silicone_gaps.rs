//! The narrowest slot, hole or pocket of the part, which the silicone must run into, beside the
//! gap that the silicone fills (CamCraftLabs#961), on the example parts of CamCraftLabs#970.
//! Provenance: our own tests on our own parts (data/mold/examples).

use machinability::brep::Brep;
use mold::silicone_ask::{SiliconeAsk, Typed};
use mold::silicone_check::PROCESS;
use mold::silicone_gaps::narrowest_gap;
use mold::{Check, Settings};
use std::path::PathBuf;

fn example(name: &str) -> Brep {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../data/mold/examples")
        .join(format!("{name}.brep.json"));
    Brep::from_json(&std::fs::read_to_string(path).expect("a part")).expect("a brep")
}

fn check(name: &str, ask: SiliconeAsk) -> Check {
    let s = Settings {
        process: PROCESS.into(),
        material: "smooth-cast-300".into(),
        pull: [0.0, 0.0, -1.0],
        silicone: ask,
        ..Settings::default()
    };
    mold::check(name, &example(name), &s).expect("a check")
}

fn text(c: &Check) -> String {
    c.silicone.as_ref().expect("facts").lines.join("\n")
}

/// The pocket of the block is 15 mm wide, the groove of the ring 8 mm, the side hole of the
/// housing 8 mm across and the bolt holes of the flange 5.5 mm. A round hole is measured across
/// its facets, so a little under its diameter.
#[test]
fn the_narrowest_space_is_the_pocket_the_groove_or_the_hole() {
    for (name, mm, faces) in [
        ("blind-pocket", 15.0, vec![7, 9]),
        ("grooved-ring", 8.0, vec![0, 3]),
        ("housing-side-hole", 8.0, vec![15]),
        ("flanged-pipe", 5.5, vec![8, 9, 10, 11, 12, 13]),
    ] {
        let gap = narrowest_gap(&example(name), 1.0).expect("a gap");
        assert!((gap.mm - mm).abs() < 0.05, "{name}: {}", gap.mm);
        assert_eq!(gap.faces, faces, "{name}");
    }
}

/// A shape whose faces look at no other face of it has no such space, and a spacing that is no
/// length gives none.
#[test]
fn a_part_without_a_slot_a_hole_or_a_pocket_has_none() {
    for name in ["bottle-shape", "float"] {
        assert!(narrowest_gap(&example(name), 1.0).is_none(), "{name}");
    }
    assert!(narrowest_gap(&example("blind-pocket"), 0.0).is_none());
    let c = check("bottle-shape", SiliconeAsk::default());
    assert!(c.silicone.as_ref().expect("facts").narrow_gap.is_none());
    assert!(!text(&c).contains("slot, hole or pocket"));
}

/// The line sets the space beside the gap that the silicone fills: wider for Mold Star 30 in a
/// 15 mm pocket; not known without the silicone's values or with filler in it; and narrower for a
/// silicone as thick as paste with a pot life of one minute.
#[test]
fn the_space_is_set_beside_the_gap_that_the_silicone_fills() {
    let known = SiliconeAsk {
        silicone: Some("mold-star-30".into()),
        ..SiliconeAsk::default()
    };
    let c = check("blind-pocket", known.clone());
    let facts = c.silicone.as_ref().expect("facts");
    let gap = facts.narrow_gap.as_ref().expect("a gap");
    assert!((gap.mm - 15.0).abs() < 0.05);
    let lines = text(&c);
    assert!(
        lines.contains("of the part is 15.00 mm wide, at F7, F9: wider than the 0.27 mm"),
        "{lines}"
    );
    for plain in [
        SiliconeAsk::default(),
        SiliconeAsk {
            silicone_filled: true,
            ..known.clone()
        },
    ] {
        let lines = text(&check("blind-pocket", plain));
        assert!(
            lines.contains("is 15.00 mm wide, at F7, F9. The silicone must run into it."),
            "{lines}"
        );
    }
    let paste = SiliconeAsk {
        typed: Typed {
            viscosity_cp: Some(5.0e9),
            pot_life_min: Some(1.0),
            density_g_cm3: Some(1.1),
            ..Typed::default()
        },
        ..SiliconeAsk::default()
    };
    let lines = text(&check("blind-pocket", paste));
    assert!(lines.contains("so this space may not fill"), "{lines}");
}
