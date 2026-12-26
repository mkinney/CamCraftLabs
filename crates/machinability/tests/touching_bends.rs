//! Bends that run straight into each other (CamCraftLabs#1335): the strip has a flat size, a ring of
//! them has none, and a short strip with no flat leg is bent, not rolled.
//! Provenance: our own tests; each length is the sum of the legs and of angle x (R + k x t).

#[path = "common/shapes.rs"]
mod shapes;
#[path = "common/strips.rs"]
mod strips;
#[path = "common/turned.rs"]
mod turned;

use machinability::brep::Brep;
use machinability::other_ways::OtherWay;
use machinability::{Settings, analyze};
use strips::{Bend, Flat, Part, strip};

fn ways(b: &Brep, material: &str) -> Vec<OtherWay> {
    let s = Settings {
        material: material.into(),
        ..Settings::default()
    };
    analyze("strip", b, &s).expect("analyze").other_ways
}

/// The bend advice, straight and turned in space, in two materials: the flat piece is this long.
fn is_bent_from(name: &str, parts: &[Part], [t, wide, long]: [f64; 3]) {
    let straight = strip(parts, t, wide, false);
    for b in [turned::turn(&straight, 31.0), straight] {
        for material in ["aluminum-6061", "steel-sheet"] {
            let w = ways(&b, material);
            let bend = w.first().filter(|w| w.id == "bend");
            let bend = bend.unwrap_or_else(|| panic!("{name}, {material}: {w:?}"));
            assert!(bend.what.starts_with("This is a bent strip"), "{bend:?}");
            let size = bend.size.expect("a size");
            let near = size.iter().zip([t, wide.min(long), wide.max(long)]);
            assert!(
                near.into_iter().all(|(a, b)| (a - b).abs() < 0.01),
                "{name}, {material}: {size:?}, by hand {long}"
            );
        }
    }
}

/// The six strips of the issue, with the lengths worked out there.
#[test]
fn bends_that_touch_have_a_flat_size() {
    let eye = [Flat(50.0), Bend(60.0, 3.0), Bend(-300.0, 4.0)];
    is_bent_from("hinge eye", &eye, [2.0, 40.0, 79.678]);
    let back = [eye[2], eye[1], eye[0]];
    is_bent_from("hinge eye from its end", &back, [2.0, 40.0, 79.678]);
    let two =
        |angle: f64, r: f64, leg: f64| [Flat(leg), Bend(angle, r), Bend(-angle, r), Flat(leg)];
    is_bent_from("joggle", &two(45.0, 3.0, 30.0), [2.0, 40.0, 66.110]);
    is_bent_from("Z", &two(90.0, 3.0, 30.0), [2.0, 40.0, 72.221]);
    is_bent_from("thin joggle", &two(30.0, 2.0, 40.0), [1.5, 25.0, 82.793]);
    let foot = Bend(-90.0, 3.0);
    let strap = [Flat(20.0), foot, Bend(180.0, 12.0), foot, Flat(20.0)];
    is_bent_from("pipe strap", &strap, [2.0, 40.0, 92.716]);
    let j = [Flat(30.0), Bend(90.0, 3.0), Bend(90.0, 12.0), Flat(30.0)];
    is_bent_from("J", &j, [2.0, 40.0, 86.358]);
}

/// Bending alone does not close a ring, also when its bends touch.
#[test]
fn a_ring_is_still_no_bent_strip() {
    let (q, s, half) = (Bend(90.0, 6.0), Bend(90.0, 10.0), Bend(180.0, 15.0));
    let (left, right) = (Bend(45.0, 6.0), Bend(-45.0, 6.0));
    // The other long side goes in and out again: 28 mm x the sine of 45 degrees along it.
    let waist = Flat(28.0 * 0.5_f64.sqrt());
    let wide = Bend(90.0, 20.0);
    for (name, parts) in [
        (
            "frame",
            &[Flat(40.0), q, Flat(30.0), q, Flat(40.0), q, Flat(30.0), q][..],
        ),
        ("square tube", &[Flat(30.0), q].repeat(4)),
        ("flat oval", &[Flat(40.0), half, Flat(40.0), half]),
        ("round oval", &[s, wide, s, wide]),
        ("two radii", &[Flat(40.0), s, q, Flat(40.0), s, q]),
        ("waist", &[waist, half, right, left, left, right, half]),
    ] {
        let w = ways(&strip(parts, 2.0, 40.0, true), "aluminum-6061");
        assert!(w.iter().all(|w| w.id == "waste"), "{name}: {w:?}");
    }
}

/// A plate is rolled only when it is curved wide: at 20 thicknesses or more.
#[test]
fn a_small_s_is_bent_and_a_wide_curve_is_rolled() {
    let s = [Bend(90.0, 12.0), Bend(-90.0, 12.0)];
    is_bent_from("small S", &s, [2.0, 40.0, 40.495]);
    let short = [Bend(150.0, 3.0), Bend(-60.0, 12.0)];
    is_bent_from("short strip", &short, [2.0, 40.0, 23.683]);
    is_bent_from("C", &[Bend(300.0, 12.0)], [2.0, 40.0, 67.492]);
    is_bent_from("under the limit", &[Bend(90.0, 39.0)], [2.0, 40.0, 62.659]);
    for parts in [
        &[Bend(90.0, 40.0)][..],
        &[Bend(60.0, 100.0), Bend(-60.0, 100.0)],
    ] {
        let w = ways(&strip(parts, 2.0, 40.0, false), "aluminum-6061");
        assert!(w[0].what.contains("have it rolled"), "{w:?}");
        assert_eq!(w[0].size, None);
    }
}
