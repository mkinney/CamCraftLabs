//! "Costly, but possible" and the travel of the machine (CamCraftLabs#1644): each way that the verdict can name is
//! asked whether the part, as it stands when it is cut that way, is within the travel. The sizes were worked out by
//! hand, in mm and, as a part of its own, in inches. Provenance: our own geometry.

#[path = "common/cells.rs"]
mod cells;
#[path = "common/shapes.rs"]
mod shapes;
#[path = "common/slanted.rs"]
mod slanted;

use cells::Box3;
use machinability::brep::Brep;
use machinability::geom::V;
use machinability::outlook::{Kind, Way};
use machinability::rotate::rate;
use machinability::settings::parse_directions;
use machinability::{Analysis, Settings};
use slanted::{slanted, slanted_beside};

/// More than any part here needs.
const FREE: f64 = 500.0;

fn rated(b: &Brep, directions: &str, travel: Option<V>) -> Analysis {
    let s = Settings {
        directions: parse_directions(directions).expect("directions"),
        material: "aluminum-6061".into(),
        travel,
        ..Settings::default()
    };
    rate("part", b, &s).expect("rate")
}

/// "Possible" with the ways `want`, without a travel and with each of `large`; "not known", with no way named and
/// the old cap, on each of `small`, which takes the part as it lies in the file.
fn held((name, b, directions): (&str, &Brep, &str), want: &[Way], large: &[V], small: &[V]) {
    let free = rated(b, directions, None);
    for travel in large {
        let a = rated(b, directions, Some(*travel));
        let o = a.outlook.as_ref().expect("outlook");
        assert_eq!(
            (o.kind, &o.ways[..]),
            (Kind::Possible, want),
            "{name} {travel:?}"
        );
        assert_eq!(a.verdict, free.verdict, "{name} {travel:?}");
    }
    for travel in small {
        let a = rated(b, directions, Some(*travel));
        let kind = a.outlook.as_ref().map(|o| o.kind);
        assert_eq!(
            kind,
            Some(Kind::NotKnown),
            "{name} {travel:?}: {}",
            a.verdict
        );
        let open = "not known whether it can be made; still open: Face that the tool cannot reach";
        assert!(
            a.verdict.starts_with(open),
            "{name} {travel:?}: {}",
            a.verdict
        );
        assert!(a.score <= 39.0, "{name} {travel:?}");
    }
}

/// A Z travel with room, one that the part just fits, and one that it just does not fit.
fn heights(high: f64) -> ([V; 2], [V; 1]) {
    let z = |z: f64| [FREE, FREE, z];
    ([z(high + 10.0), z(high)], [z(high - 0.01)])
}

/// A block of 90 x 70 x 40, `k` times as large, without the boxes `cut`.
fn without(k: f64, cut: &[Box3]) -> Brep {
    let cut: Vec<Box3> = cut.iter().map(|b| b.map(|v| v.map(|x| x * k))).collect();
    cells::without([90.0 * k, 70.0 * k, 40.0 * k], &cut)
}

/// The sizes of the parts: in mm, and 1.27 times as large, which makes each of them whole halves of an inch.
const SIZES: [f64; 2] = [1.0, 1.27];

/// Another side up, alone and with each EDM. The pocket and the window are in the right side: the block of
/// 90 x 70 x 40 stands 90 high. The T-slot is cut from its end, with the block 70 high, and a wire cuts its corners.
#[test]
fn a_side_up_is_possible_only_within_the_travel() {
    for k in SIZES {
        let pocket = without(k, &[[[80.0, 20.0, 10.0], [90.0, 50.0, 30.0]]]);
        let window = without(k, &[[[0.0, 20.0, 10.0], [90.0, 50.0, 30.0]]]);
        let slot = [[38.0, 0.0, 20.0], [52.0, 70.0, 40.0]];
        let t_slot = without(k, &[slot, [[30.0, 0.0, 10.0], [60.0, 70.0, 20.0]]]);
        for (name, b, high, way) in [
            ("sinker", &pocket, 90.0, Way::SinkerEdm),
            ("wire", &window, 90.0, Way::WireEdm),
            ("T-slot", &t_slot, 70.0, Way::WireEdm),
        ] {
            let (large, small) = heights(high * k);
            held((name, b, "top"), &[way], &large, &small);
        }
    }
}

/// The part tilted by 45 degrees about X, a block of 90 x 60 x 50: (60 + 50) / 1.41421 = 77.782 high, and on the
/// table 90 along X by the same 77.782 across it, either way round. In inches, 4.5 x 3 x 2.5: 3.889 high.
#[test]
fn a_tilted_part_is_possible_only_within_the_travel() {
    for (k, tilted) in SIZES.into_iter().zip([77.7818, 98.7829]) {
        let b = slanted([90.0 * k, 60.0 * k, 50.0 * k], 10.0 * k);
        let (large, small) = heights(tilted);
        held(("high", &b, "top"), &[Way::Tilt], &large, &small);
        let (x, less) = (90.0 * k, tilted - 0.01);
        let large = [[x, tilted, FREE], [tilted, x, FREE]];
        let small = [[x, less, FREE], [less, x, FREE]];
        held(("across", &b, "top"), &[Way::Tilt], &large, &small);
    }
}

/// The same hole in a block of 90 x 100 x 50 with an upright window, whose corners need a wire. The part tilted is
/// (100 + 50) / 1.41421 = 106.066 high, also when the machine tilts it (4 axes, 3+2): the wire alone is no way then.
#[test]
fn a_part_that_the_machine_tilts_is_possible_only_within_the_travel() {
    for (k, tilted) in SIZES.into_iter().zip([106.0661, 134.7039]) {
        let b = slanted_beside([90.0 * k, 60.0 * k, 50.0 * k], 10.0 * k, 40.0 * k);
        let (large, small) = heights(tilted);
        let both = [Way::Tilt, Way::WireEdm];
        held(("top", &b, "top"), &both, &large, &small);
        for machine in ["4axis", "3+2"] {
            held((machine, &b, machine), &both[1..], &large, &small);
        }
    }
}

/// The travel of a machine from the list counts like one that is typed: 355.6 x 190.5 x 336.55 mm (14 x 7.5 x
/// 13.25 inches). A block of 2.449 times 90 x 60 x 50, tilted, is 190.49 across, and one of 2.45 times is 190.57.
#[test]
fn the_travel_of_a_picked_machine_counts() {
    for (k, want) in [(2.449, Kind::Possible), (2.45, Kind::NotKnown)] {
        let s = Settings {
            material: "aluminum-6061".into(),
            machine: Some("tormach-770mx".into()),
            ..Settings::default()
        };
        let b = slanted([90.0 * k, 60.0 * k, 50.0 * k], 10.0 * k);
        let a = rate("part", &b, &s).expect("rate");
        let kind = a.outlook.as_ref().map(|o| o.kind);
        assert_eq!(kind, Some(want), "{k}: {}", a.verdict);
    }
}
